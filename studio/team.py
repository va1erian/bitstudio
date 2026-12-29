"""Gives turns to workers, checks what they did, and joins it into one game."""

import concurrent.futures
import pathlib
import shutil
import sys
import threading
import time
import traceback
from collections.abc import Callable

from . import plan, prompts, repo, store, worker
from .rivet import Report, Rivet
from .settings import Settings

# What each task may change beside its own files, and what only those of TESTERS may. The checks
# play play/smoke.keys, and whoever changes it answers for the speed of the code that it reaches.
ALWAYS = ["play/try_*.keys"]
SHARED = ["play/smoke.keys", "tests/*.rv"]
TESTERS = ("code", "level")
MOST_SHOTS = 150
# What px drew for a task that passed. A palette or a sheet of tiles reaches into the pictures
# and maps of others, and those belong to the change.
DRAWN = ["gfx/*", "maps/*"]


class Blocked(Exception):
    """Work that cannot go on without the person."""


class Team:
    """The workers of one game."""

    def __init__(self, game: store.Game, chosen: Settings, workers, rivet: Rivet):
        self.game = game
        self.limits = chosen.limits
        self.workers = workers
        self.rivet = rivet
        self._landing = threading.Lock()

    def turn(self, role: str, home: str, prompt: str, folder: pathlib.Path,
             edits: list[str], kind: str = "work") -> worker.Turn:
        """One turn of a worker, who remembers those before in the same home."""
        if self.game.stop.is_set():
            raise Blocked("Stopped.")
        cost = self.game.get("cost")
        if cost >= self.limits.budget_dollars:
            raise Blocked(f"It has cost {cost:.2f} dollars, which is all that studio.toml allows.")
        place = self.game.folder / "homes" / home
        place.mkdir(parents=True, exist_ok=True)
        job = worker.Job(role, prompt, folder, place, edits, self.game.stop,
                         self.game.get("sessions").get(home, ""), kind)

        def told(text: str) -> None:
            self.game.tell(home, text)
            if folder != self.game.repo:
                self._glimpse(home, folder)

        turn = self.workers.work(job, told)
        self.game.spend(turn.cost, turn.tokens)
        with self.game.change() as state:
            state["sessions"][home] = "" if turn.full else turn.session
        if self.game.stop.is_set():
            raise Blocked("Stopped.")
        return turn

    def _glimpse(self, name: str, folder: pathlib.Path) -> None:
        """Shows the person the last picture that a worker took of its own copy of the game.
        The worker may take the next one meanwhile; then that will be shown."""
        try:
            self._copy_glimpse(name, folder)
        except OSError:
            pass

    def _copy_glimpse(self, name: str, folder: pathlib.Path) -> None:
        taken = [(path.stat().st_mtime, path) for path in (folder / "shots").glob("*.png")]
        if not taken:
            return
        when, path = max(taken)
        file = f"try-{name}/{int(when * 1000)}.png"
        if (to := self.game.folder / "shots" / file).exists():
            return
        shutil.rmtree(to.parent, ignore_errors=True)
        to.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, to)
        self._note(name, glimpse=file)

    def dismiss(self, home: str) -> None:
        """Takes away the home of a worker who has finished. OpenCode puts nearly 200 MB into
        each. What a virus scanner still holds stays there, and hurts nobody."""
        shutil.rmtree(self.game.folder / "homes" / home, ignore_errors=True)
        with self.game.change() as state:
            state["sessions"].pop(home, None)

    def settle(self, role: str, home: str, prompt: str, edits: list[str],
               wrong: Callable[[], list[str]]) -> str:
        """Lets somebody write in the game's own folder until `wrong` finds nothing.
        Gives what they said first: that is about the work, and what comes after is about what
        was missing in it."""
        folder, said, first = self.game.repo, "", prompt
        for _ in range(self.limits.rounds + 1):
            turn = self.turn(role, home, prompt, folder, edits)
            said = said or turn.text
            found = ([turn.problem] if turn.problem else []) + wrong()
            if not found:
                return said
            self.game.tell("studio", f"{home} has to go on: {found[0]}")
            prompt = prompts.FORM.format(problems="\n".join(f"- {line}" for line in found))
            if turn.full:
                prompt = f"{first}{prompts.TAKE_OVER}\n\n{prompt}"
        raise Blocked(f"{home} did not come to an end: {found[0]}")

    def build(self) -> None:
        """Does all tasks, side by side where their order allows it."""
        most = self.limits.workers
        with concurrent.futures.ThreadPoolExecutor(max_workers=most) as pool:
            running: dict[concurrent.futures.Future, str] = {}
            while True:
                for task in self._ready()[:most - len(running)]:
                    self._note(task["id"], status="working", problem="")
                    running[pool.submit(self._task, task)] = task["id"]
                if not running:
                    break
                ended, _ = concurrent.futures.wait(
                    running, return_when=concurrent.futures.FIRST_COMPLETED)
                for future in ended:
                    self._ended(running.pop(future), future)
        left = [task for task in self.game.get("tasks") if task["status"] != "done"]
        if self.game.stop.is_set():
            raise Blocked("Stopped.")
        if left:
            failed = [task for task in left if task["status"] == "blocked"] or left
            raise Blocked("; ".join(f"{task['title']}: {task['problem']}" for task in failed))

    def _ready(self) -> list[dict]:
        if self.game.stop.is_set():
            return []
        tasks = self.game.get("tasks")
        done = {task["id"] for task in tasks if task["status"] == "done"}
        return [task for task in tasks
                if task["status"] == "waiting" and done.issuperset(task["after"])]

    def _ended(self, name: str, future: concurrent.futures.Future) -> None:
        """One task that fails stops only those that wait for it."""
        try:
            future.result()
            self._note(name, status="done", problem="", glimpse="")
            self.dismiss(name)
            self.game.tell("studio", f"{name} is done")
        except (Blocked, repo.GitError, OSError) as error:
            self._stands(name, str(error))
        except Exception as error:  # or the task would count as being worked on for ever
            traceback.print_exc(file=sys.stderr)
            self._stands(name, f"A mistake in the studio itself: {type(error).__name__}: {error}")

    def _stands(self, name: str, why: str) -> None:
        waits = self.game.stop.is_set()
        self._note(name, status="waiting" if waits else "blocked", problem=why[:1500])
        self.game.tell("studio", f"{name} stands still: {why}")

    def _note(self, name: str, **values) -> None:
        with self.game.change() as state:
            for task in state["tasks"]:
                if task["id"] == name:
                    task.update(values)

    def _task(self, task: dict) -> None:
        name = task["id"]
        folder = self.game.folder / "work" / name
        repo.branch(self.game.repo, folder, name)
        tests = task["role"] in TESTERS
        files = task["files"] + ALWAYS + (SHARED if tests else [])
        prompt = prompts.TASK.format(
            **{key: task[key] for key in ("id", "title", "goal")},
            done="\n".join(f"- {line}" for line in task["done"]),
            files=", ".join(task["files"]), tests=prompts.TESTS if tests else "")
        cost, first = task["cost"], prompt
        for number in range(self.limits.rounds + 1):
            turn = self.turn(task["role"], name, prompt, folder, files, kind="make")
            cost += turn.cost
            repo.keep(folder, files, f"{task['title']} ({name})")
            ahead = repo.git(folder, "rev-list", "--count", "main..HEAD") != "0"
            found = [] if ahead else [prompts.NOTHING]
            if turn.problem:
                found.append(turn.problem)
            if not found:
                found = self._land(task, folder)
            self._note(name, rounds=number + 1, said=turn.text[:1500], cost=cost)
            if not found:
                return
            self._note(name, problem=found[0][:600])
            self.game.tell("studio", f"{name} has to mend: {found[0]}")
            prompt = prompts.MEND.format(problems="\n".join(f"- {line}" for line in found))
            if turn.full:
                prompt = f"{first}{prompts.TAKE_OVER}\n\n{prompt}"
        raise Blocked(found[0])

    def _land(self, task: dict, folder: pathlib.Path) -> list[str]:
        """Checks a task together with all that is finished. If nothing is wrong, it becomes
        part of the game. One at a time, so that what was checked is what there is then."""
        with self._landing:
            repo.catch_up(folder)
            report = self.check(folder, task["title"])
            if report.problems:
                return report.problems
            repo.keep(folder, task["files"] + DRAWN, f"Pictures ({task['id']})")
            # Before it lands: afterwards there would be nothing left to try again.
            try:
                self.publish(folder)
            except ValueError as error:
                return [f"rivet build: {error}"]
            repo.land(self.game.repo, folder, task["id"])
        return []

    def check(self, folder: pathlib.Path, what: str) -> Report:
        """Runs all checks, and shows the person the pictures that they took."""
        with self.game.change() as state:
            state["checks"] = number = state.get("checks", 0) + 1
        place = self.game.folder / "shots" / f"{number:04}"
        report = self.rivet.check(folder, place)
        good = not report.problems
        shots = [{"file": f"{number:04}/{path.name}", "caption": caption, "what": what,
                  "good": good, "at": time.time()} for path, caption in report.shots]
        with self.game.change() as state:
            state["shots"] += shots
            state["notes"] = report.notes
            old = state["shots"][:-MOST_SHOTS]
            del state["shots"][:-MOST_SHOTS]
        kept = {shot["file"].split("/")[0] for shot in self.game.get("shots")}
        for place in {shot["file"].split("/")[0] for shot in old} - kept:
            shutil.rmtree(self.game.folder / "shots" / place, ignore_errors=True)
        return report

    def publish(self, folder: pathlib.Path) -> None:
        """Builds what the person can play right now. A `ValueError` says that it does not
        build."""
        try:
            names, sizes = self.rivet.release(folder, self.game.folder / "release")
        except OSError as error:
            raise Blocked(f"a file to play cannot be written; is it open somewhere? {error}") from error
        with self.game.change() as state:
            state["release"], state["sizes"] = names, sizes

    def playtest(self, number: int) -> list[dict]:
        """Somebody plays, and gives the tasks that mend what they have found."""
        files = ["play/try_*.keys", "design/playtest.md", "plan/fixes.json"]
        fixes = self.game.repo / "plan" / "fixes.json"
        fixes.unlink(missing_ok=True)  # or those of the last playtest would count again
        found: list[dict] = []

        def wrong() -> list[str]:
            found.clear()
            try:
                found.extend(plan.read(fixes, self.limits.tasks, first=None))
            except plan.PlanError as error:
                return [str(error)]
            return []

        prompt = prompts.PLAYTEST.format(number=number, most=self.limits.playtests)
        home = f"playtest-{number}"
        self.settle("playtester", home, prompt, files, wrong)
        self.dismiss(home)
        repo.keep(self.game.repo, files, f"Playtest {number}")
        for task in found:
            task["id"] = f"mend{number}-{task['id']}"
            task["after"] = [f"mend{number}-{other}" for other in task["after"]]
        return found
