"""Workers that write what a test tells them, and the smallest game that passes the checks."""

import json
import pathlib
import re

from studio import design, repo, settings, worker

SKILLS = settings.HERE / "skills"
LIMITS = settings.Limits(workers=2, all_agents=4, rounds=2, playtests=2, tasks=6, turn_minutes=1,
                         silent_seconds=30, budget_dollars=1.0)
KEYS = """# shot 300 title
320 1 start
326 1 none
400 1 a
406 1 none
# shot 500 playing
"""


def example(skill: str, kind: str) -> str:
    """The first example of a kind in a skill."""
    text = (SKILLS / skill / "SKILL.md").read_text("utf-8")
    return re.search(rf"^```{kind}\n(.*?)^```", text, re.S | re.M)[1]


def game() -> dict[str, str]:
    """The files of a whole small game: the examples of the skills, on a ground that is not
    empty. What a new project begins with goes away."""
    begun = [path for path in repo.START.rglob("*") if path.is_file()]
    return {path.relative_to(repo.START).as_posix(): "" for path in begun} | {
        "rivet.toml": 'title = "Fake"\n',
        "src/main.rv": example("rivet-code", "rust program"),
        "src/ground.rv": 'let LAND = tiles("gfx/land.png");\n'
                         "on start { back.fill(0, 20, 64, 12, LAND.at(0)); }\n",
        "tests/main.rv": example("rivet-test", "rust test"),
        "art/land.px": "size 8 8\ncolours\ng #40a040\nframe grass\n> fill g\n",
        "play/smoke.keys": KEYS,
    }


def write(folder: pathlib.Path, files: dict[str, str]) -> None:
    """Writes files, with the folders that they need. An empty one is deleted, as the studio
    does it."""
    for name, text in files.items():
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if text:
            path.write_text(text, "utf-8", newline="\n")
        else:
            path.unlink(missing_ok=True)


def pages(reviewed: bool) -> dict[str, str]:
    """A design that has all its parts, and nothing in them."""
    wanted = design.PAGES | (design.REVIEWS if reviewed else {})
    files = {f"design/{name}": f"# Page {name}\n" + "".join(f"## {part}\n" for part in parts)
             for name, parts in wanted.items()}
    files["design/README.md"] = files["design/README.md"].replace(
        "# Page README.md", "# Beam: the design of the whole game")
    return files


def task(name: str, files: list[str], after: list[str], role: str = "code") -> dict:
    """A task as a planner writes it."""
    return {"id": name, "role": role, "title": name.title(), "goal": "Do it.",
            "files": files, "after": after, "done": ["it is done"]}


def tasks(*listed: dict) -> str:
    """The text of a plan."""
    return json.dumps({"tasks": list(listed)})


class Workers:
    """Answers each turn of a home with the next of the answers for it. An answer is a dict of
    files, or a function of the job that gives a `Turn` or None."""

    def __init__(self, answers: dict[str, list]):
        self.answers = answers
        self.jobs: list[tuple[str, worker.Job]] = []
        self.cost = 0.01

    def prompts(self, home: str) -> list[str]:
        """What that worker was told, in order."""
        return [job.prompt for name, job in self.jobs if name == home]

    def work(self, job: worker.Job, heard) -> worker.Turn:
        home = job.home.name
        self.jobs.append((home, job))
        heard("works")
        answer = self.answers[home].pop(0)
        turn = answer(job) if callable(answer) else write(job.folder, answer)
        heard("has worked")
        return turn or worker.Turn(text=f"{home} is done", session=f"ses-{home}",
                                   cost=self.cost, tokens=100)
