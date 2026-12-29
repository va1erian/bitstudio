"""Reads the plan of a game, `plan/tasks.json`, and says what is wrong with it."""

import fnmatch
import json
import pathlib
import re

ID = re.compile(r"[a-z][a-z0-9_-]{1,30}")
ROLES = ("code", "art", "sound", "level")
# What a task may own. The folders gfx and maps are drawn from art, by px.
FILES = re.compile(r"(rivet\.toml|(src|tests|art|play)/[a-z0-9_*]+\.(rv|snd|px|pal|lay|keys))")
FIRST = "core"
# A task is a branch beside `main`, and has its home beside those of the others who work here.
TAKEN = re.compile(r"main|designer|planner|(rules|play)-reviewer|playtest-\d+")


class PlanError(Exception):
    """A plan that cannot be followed, with all that is wrong."""


def read(path: pathlib.Path, most: int, first: str | None = FIRST) -> list[dict]:
    """The tasks of a plan. If `first` is given, there is one of that name, and all others
    come after it."""
    try:
        tasks = json.loads(path.read_text("utf-8-sig"))["tasks"]
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise PlanError(f"{path.name} is no JSON object with a list `tasks`: {error}") from error
    if not isinstance(tasks, list) or len(tasks) > most:
        raise PlanError(f"`tasks` is a list of at most {most}")
    wrong = [text for number, task in enumerate(tasks) for text in _shape(number, task)]
    if wrong:
        raise PlanError("\n".join(wrong))
    wrong = _order(tasks, first)
    if wrong:
        raise PlanError("\n".join(wrong))
    return [_new(task) for task in tasks]


def _new(task: dict) -> dict:
    kept = {key: task[key] for key in ("id", "role", "title", "goal", "files", "after", "done")}
    return kept | {"status": "waiting", "problem": "", "rounds": 0, "cost": 0.0, "said": ""}


def _shape(number: int, task) -> list[str]:
    """What is wrong with a task by itself."""
    if not isinstance(task, dict):
        return [f"task {number + 1} is no object"]
    name = task.get("id")
    if not isinstance(name, str) or not ID.fullmatch(name):
        return [f"task {number + 1}: `id` is small letters, digits, - and _"]
    if TAKEN.fullmatch(name):
        return [f"task {number + 1}: the `id` {name} is taken; choose another"]
    wrong = []
    if task.get("role") not in ROLES:
        wrong.append(f"{name}: `role` is one of {', '.join(ROLES)}")
    for key in ("title", "goal"):
        if not isinstance(task.get(key), str) or not task[key].strip():
            wrong.append(f"{name}: `{key}` is a text")
    for key in ("files", "after", "done"):
        value = task.get(key)
        if not isinstance(value, list) or not all(isinstance(word, str) for word in value):
            wrong.append(f"{name}: `{key}` is a list of texts")
        elif not value and key != "after":
            wrong.append(f"{name}: `{key}` is empty")
        elif key == "files":
            wrong += [f"{name}: no task may own `{file}`" for file in value
                      if not FILES.fullmatch(file)]
    return wrong


def _order(tasks: list[dict], first: str | None) -> list[str]:
    """What is wrong with the tasks together."""
    before = {task["id"]: set(task["after"]) for task in tasks}
    if len(before) < len(tasks):
        return ["two tasks have the same `id`"]
    if unknown := set().union(*before.values()) - set(before):
        return [f"`after` names tasks that are not there: {', '.join(sorted(unknown))}"]
    for _ in tasks:  # everything that comes before, however far away
        before = {name: known.union(*(before[other] for other in known))
                  for name, known in before.items()}
    if rings := [name for name, known in before.items() if name in known]:
        return [f"these wait for themselves: {', '.join(rings)}"]
    wrong = []
    if first and first not in before:
        wrong.append(f"there is no task `{first}`")
    elif first:
        wrong += [f"{name} has to come after `{first}`" for name, known in before.items()
                  if name != first and first not in known]
    for number, one in enumerate(tasks):
        for two in tasks[number + 1:]:
            apart = one["id"] not in before[two["id"]] and two["id"] not in before[one["id"]]
            shared = [a for a in one["files"] for b in two["files"] if overlap(a, b)]
            if apart and shared:
                wrong.append(f"{one['id']} and {two['id']} can run at once and both own "
                             f"{', '.join(sorted(set(shared)))}")
    return wrong


def overlap(one: str, two: str) -> bool:
    """Whether a file can fit both patterns. Rather yes than no if both have stars."""
    if "*" in one and "*" in two:
        return one.split("*")[0].startswith(two.split("*")[0]) or (
            two.split("*")[0].startswith(one.split("*")[0]))
    return fnmatch.fnmatchcase(one, two) or fnmatch.fnmatchcase(two, one)


def owned(files: list[str], path: str) -> bool:
    """Whether a changed file belongs to who owns `files`. What px draws belongs to who owns
    its source."""
    name = pathlib.PurePosixPath(path)
    sources = [path]
    if name.parts[0] == "gfx":
        sources.append(f"art/{name.stem}.px")
    elif name.parts[0] == "maps":
        # Of a layout by that name, or a painting: maps/sky_by_night.map is `by_night` of art/sky.px.
        words = name.stem.split("_")
        sources.append(f"art/{name.stem}.lay")
        sources += [f"art/{'_'.join(words[:count])}.px" for count in range(1, len(words))]
    return any(fnmatch.fnmatchcase(source, file) for source in sources for file in files)
