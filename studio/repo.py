"""The git repository of a game, in which each task has a worktree of its own."""

import pathlib
import shutil
import subprocess
import tempfile

from . import plan, settings, tools

# What everybody reads and nobody changes: the language, the pages of a design, a whole game.
# A worker cannot read the folder of its skills, only the project.
REFERENCE = {
    "language.md": settings.ROOT / "docs" / "language.md",
    "guide": settings.ROOT / "docs" / "guide",
    "cookbook": settings.ROOT / "docs" / "cookbook",
    "design": settings.HERE / "skills" / "game-design" / "templates",
    "examples/bricks": settings.ROOT / "examples" / "bricks",
}
# A small game that passes all checks. Workers who begin with an empty folder plan a whole game
# in their heads and write nothing for minutes; changing what runs is what they are good at.
START = settings.HERE / "start"
IGNORED = "build/\nreference/\nart/preview/\nshots/\n"
# The settings of whoever runs the studio, such as hooks and signatures, are not for games.
OPTIONS = ("-c", "user.name=BitStudio studio", "-c", "user.email=studio@localhost",
           "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null",
           "-c", "core.autocrlf=false")


class GitError(Exception):
    """Something that git did not do."""


def git(folder: pathlib.Path, *words: str) -> str:
    """What git says, without the line end behind it."""
    done = subprocess.run(["git", *OPTIONS, *words], cwd=folder, capture_output=True,
                          check=False, stdin=subprocess.DEVNULL)
    if done.returncode:
        said = (done.stderr or done.stdout).decode("utf-8", "replace").strip()
        raise GitError(f"git {words[0]}: {said[-500:]}")
    return done.stdout.decode("utf-8", "replace").rstrip("\n")


def create(folder: pathlib.Path) -> None:
    """A new repository with the game that every game begins as."""
    shutil.copytree(START, folder, dirs_exist_ok=True)
    git(folder, "init", "-q", "-b", "main")
    (folder / ".gitignore").write_text(IGNORED, "utf-8", newline="\n")
    (folder / "design").mkdir(exist_ok=True)
    commit(folder, "A new game")
    lend(folder)


def lend(folder: pathlib.Path) -> None:
    """Puts the reference into a folder. git does not see it."""
    for name, source in REFERENCE.items():
        to = folder / "reference" / name
        to.parent.mkdir(parents=True, exist_ok=True)
        if source.is_dir():
            shutil.copytree(source, to, dirs_exist_ok=True,
                            ignore=shutil.ignore_patterns("build", "*.wav", "ide.md"))
        else:
            shutil.copyfile(source, to)


def commit(folder: pathlib.Path, message: str) -> bool:
    """Commits all that has changed, and says whether anything had."""
    git(folder, "add", "--all")
    if not git(folder, "status", "--porcelain"):
        return False
    git(folder, "commit", "-q", "-m", message)
    return True


def archive(repo: pathlib.Path, name: str) -> bytes:
    """All that belongs to the game as it is now, as a zip with one folder of that name in it.
    Only what is finished: tasks that are being worked on are not in it."""
    with tempfile.TemporaryDirectory(prefix="studio-zip-") as folder:
        path = pathlib.Path(folder) / "project.zip"
        git(repo, "archive", "--format=zip", f"--prefix={name}/", f"--output={path}", "main")
        return path.read_bytes()


def _changed(folder: pathlib.Path) -> list[tuple[str, str]]:
    """What differs from the last commit: how, in two letters, and which file."""
    said = git(folder, "status", "--porcelain", "-z", "--no-renames", "--untracked-files=all")
    return [(entry[:2], entry[3:]) for entry in said.split("\0") if entry]


def keep(folder: pathlib.Path, files: list[str], message: str) -> bool:
    """Commits what belongs to a task, and undoes the rest."""
    for how, name in _changed(folder):
        if plan.owned(files, name):
            continue
        if how == "??":
            (folder / name).unlink()
        else:
            git(folder, "checkout", "-q", "HEAD", "--", name)
    tools.sweep(folder)
    return commit(folder, message)


def branch(repo: pathlib.Path, folder: pathlib.Path, name: str) -> None:
    """A worktree for a task. One that is there from an earlier try is taken up again."""
    if folder.exists():
        return
    git(repo, "worktree", "prune")
    if name in git(repo, "branch", "--list", name, "--format=%(refname:short)").split():
        git(repo, "worktree", "add", "-q", str(folder), name)
    else:
        git(repo, "worktree", "add", "-q", "-b", name, str(folder), "main")
    lend(folder)


def catch_up(folder: pathlib.Path) -> None:
    """Brings what others have finished into a worktree. Only the button scripts and tests can
    be in both; there the task that comes later is right, and the checks run again."""
    try:
        git(folder, "merge", "-q", "--no-edit", "-X", "ours", "main")
    except GitError as error:
        try:
            git(folder, "merge", "--abort")
        except GitError:
            pass  # it had not begun
        raise GitError(f"the work of others does not fit in: {error}") from error


def land(repo: pathlib.Path, folder: pathlib.Path, name: str) -> None:
    """Makes a task that has caught up part of the game, and takes its worktree away."""
    git(repo, "merge", "-q", "--ff-only", name)
    git(repo, "worktree", "remove", "--force", str(folder))
    git(repo, "branch", "-q", "-D", name)
