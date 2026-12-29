"""The one place that knows OpenCode: gives a worker a turn, and tells what came of it."""

import dataclasses
import json
import os
import pathlib
import queue
import shutil
import subprocess
import sys
import threading
import time
from collections.abc import Callable

from . import processes, roles, settings

SKILLS = settings.HERE / "skills"
GO_ON = "The connection broke. Look at what is already done, and go on from there to the end."
SMALL_STEPS = ("Your last answer was cut off: you thought for longer than you can. Stop working "
               "things out in your head. Do the simplest next step with a tool now, look at what "
               "comes of it, and go on like that in small steps to the end.")
# What providers say when a conversation is too long, or has more pictures than Fireworks takes: 120.
FULL = ("Too many images", "ContextOverflow", "context length", "prompt is too long")
# A turn that stays silent or is cut off is taken up again so many times.
RESUMES = 3


@dataclasses.dataclass
class Job:
    """What a worker is to do in one turn."""

    role: str
    prompt: str
    folder: pathlib.Path
    home: pathlib.Path
    edits: list[str]
    stop: threading.Event
    session: str = ""
    kind: str = "work"  # or "talk", "make": which of the efforts in studio.toml


@dataclasses.dataclass
class Turn:
    """What came of it. `problem` is empty if the worker came to an end by itself."""

    text: str = ""
    session: str = ""
    cost: float = 0.0
    tokens: int = 0
    problem: str = ""
    cut: bool = False  # the last answer reached the limit of the model
    seconds: float = 0.0  # at work, without the wait for a free place
    full: bool = False  # the session can take no more, and somebody new has to go on


class Silent(Exception):
    """Nothing was heard for too long."""


class OpenCode:
    """Workers that are OpenCode agents."""

    def __init__(self, chosen: settings.Settings):
        self.settings = chosen
        self.program = settings.opencode_program()
        self.rivet = settings.rivet_program()
        self._starting = threading.Lock()

    def work(self, job: Job, told: Callable[[str], None]) -> Turn:
        """Does a job. `told` gets a line for each thing that the worker does."""
        def heard(text: str) -> None:
            told(text.replace(f"{job.folder}{os.sep}", ""))

        self._furnish(job)
        turn = Turn(session=job.session)
        prompt = job.prompt
        for _ in range(RESUMES + 1):
            turn.problem, turn.cut = "", False
            try:
                self._run(job, prompt, turn, heard)
                if not turn.cut:
                    return turn
                turn.problem = "the model thought beyond its limit"
                heard("thought beyond its limit, and is asked to go on in small steps")
                prompt = SMALL_STEPS
            except Silent:
                turn.problem = "the model fell silent"
                heard("fell silent, and is asked to go on")
                # Without a session there is nothing to go on from.
                prompt = GO_ON if turn.session else job.prompt
        return turn

    def _furnish(self, job: Job) -> None:
        """Writes the settings and skills of the worker into a home that it cannot change."""
        role = roles.ROLES[job.role]
        folder = job.home / "config" / "opencode"
        shutil.rmtree(folder / "skills", ignore_errors=True)
        for skill in role.skills:
            shutil.copytree(SKILLS / skill, folder / "skills" / skill)
        server = [sys.executable, "-P", str(settings.HERE / "tools.py"), str(self.rivet),
                  str(job.folder)]
        config = json.dumps(roles.config(role, job.edits, server, self.settings.unlisted), indent=1)
        (folder / "opencode.json").write_text(config, "utf-8")

    def _command(self, job: Job, session: str) -> list[str]:
        command = [self.program, "run", "--format", "json", "--agent", "worker",
                   "--model", self.settings.model(job.role), "--title", job.role]
        if effort := self.settings.efforts.get(job.kind):
            command += ["--variant", effort]
        if session:
            command += ["--session", session]
        return command

    def _start(self, job: Job, session: str, errors):
        env = processes.environment(job.home)
        while True:
            with self._starting:  # or two would take the same free place
                if processes.agents() < self.settings.limits.all_agents:
                    return processes.start(self._command(job, session), job.folder, env, errors)
            # Without the lock, so that whoever is stopped hears it.
            if job.stop.wait(5):
                return None

    def _run(self, job: Job, prompt: str, turn: Turn, heard) -> None:
        with open(job.home / "errors.txt", "wb") as errors:
            process = self._start(job, turn.session, errors)
            if process is None:
                turn.problem = "stopped"
                return
            began = time.monotonic()
            until = began + self.settings.limits.turn_minutes * 60 - turn.seconds
            try:
                # The prompt goes in by the back door: as an argument, a wish that begins
                # with -- would be an option, and a long one too long for Windows.
                process.stdin.write(prompt.encode("utf-8"))
                process.stdin.close()
                self._listen(job, process, turn, until, heard)
                code = process.wait(timeout=30)
            except (OSError, subprocess.TimeoutExpired) as error:
                turn.problem = f"OpenCode did not end well: {error}"
                return
            finally:
                turn.seconds += time.monotonic() - began
                processes.end(process)
                process.stdout.close()
        if code != 0 and not turn.problem:
            told = (job.home / "errors.txt").read_text("utf-8", "replace").strip()
            turn.problem = f"OpenCode ended with {code}: {told[-400:]}"

    def _listen(self, job: Job, process, turn: Turn, until: float, heard) -> None:
        lines: queue.Queue = queue.Queue()

        def read():
            for line in process.stdout:
                lines.put(line)
            lines.put(None)

        threading.Thread(target=read, daemon=True).start()
        last = time.monotonic()
        while True:
            try:
                line = lines.get(timeout=0.5)
            except queue.Empty:
                now = time.monotonic()
                if job.stop.is_set() or now > until:
                    turn.problem = "stopped" if job.stop.is_set() else "it took too long"
                    processes.end(process)
                    return
                if now - last > self.settings.limits.silent_seconds:
                    raise Silent from None
                continue
            if line is None:
                return
            last = time.monotonic()
            understand(line, turn, heard)


def understand(line: bytes, turn: Turn, heard: Callable[[str], None]) -> None:
    """Takes in one event of `opencode run --format json`."""
    try:
        event = json.loads(line)
        kind, part = event["type"], event.get("part") or {}
        turn.session = event.get("sessionID") or part.get("sessionID") or turn.session
        if kind == "step_finish":
            turn.cut = part.get("reason") == "length"
            turn.cost += float(part.get("cost") or 0)
            turn.tokens += int((part.get("tokens") or {}).get("total") or 0)
        elif kind == "text":
            turn.text = part["text"]
            heard(turn.text)
        elif kind == "tool_use":
            heard(_deed(part))
        elif kind == "error":
            turn.problem = f"OpenCode: {json.dumps(event.get('error'))[:400]}"
            turn.full = any(sign in turn.problem for sign in FULL)
    except (ValueError, KeyError, TypeError, AttributeError):
        heard("said something that the studio does not understand")


def _deed(part: dict) -> str:
    state = part["state"]
    given = state.get("input") or {}
    keys = ("filePath", "name", "pattern")
    what = next((given[key] for key in keys if given.get(key)), json.dumps(given))
    failed = " (did not work)" if state.get("status") == "error" else ""
    return f"{part['tool'].removeprefix('studio_')} {str(what)[:200]}{failed}"
