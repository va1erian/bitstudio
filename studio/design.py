"""Checks that a design is whole: its pages, their parts, and the links between them."""

import pathlib
import re

# What each page has to say. The skill `game-design` tells how.
PAGES = {
    "README.md": ("In short", "Pillars", "The shape", "The first minute, and the last",
                  "Decisions"),
    "gameplay.md": ("Hands", "The rules", "Ideas, and when they come"),
    "world.md": ("Places", "What stands in them"),
    "presentation.md": ("Colours", "Pictures", "Screens", "Sound", "Feel"),
    "production.md": ("Limits", "The order of work", "If time is short, leave out", "Tests"),
}
REVIEWS = {"reviews.md": ("Found", "Not taken", "Still open")}
MOST_WORDS = 9000
LINK = re.compile(r"\]\(([^)#\s]+\.md)(?:#[^)]*)?\)")


def problems(folder: pathlib.Path, reviewed: bool) -> list[str]:
    """What is missing. Once it is reviewed, there is a page that says what became of it."""
    wrong, count = [], 0
    pages = PAGES | (REVIEWS if reviewed else {})
    for name, parts in pages.items():
        path = folder / name
        if not path.is_file():
            wrong.append(f"design/{name} is not there")
            continue
        text = path.read_text("utf-8", "replace")
        count += len(text.split())
        heads = [line.lstrip("#").strip().lower() for line in text.splitlines()
                 if line.startswith("#")]
        wrong += [f"design/{name} has no part `## {part}`" for part in parts
                  if part.lower() not in heads]
        wrong += [f"design/{name} links to {link}, which is not there"
                  for link in LINK.findall(text)
                  if "://" not in link and not (folder / link).is_file()]
    if count > MOST_WORDS:
        wrong.append(f"the design has {count} words; more than {MOST_WORDS} nobody reads")
    return wrong


def title(folder: pathlib.Path) -> str:
    """The name of the game, from the first line: `# Name: the design of the whole game`."""
    try:
        first = (folder / "README.md").read_text("utf-8", "replace").split("\n", 1)[0]
    except OSError:
        return ""
    return first.lstrip("#").split(":")[0].strip()[:60]
