"""Has Blender run a script on many names, a few at a time."""

import os
import pathlib
import subprocess

BLENDERS = 4


def render(script: pathlib.Path, renders: pathlib.Path, names: list[str]) -> None:
    """Runs `script`, which gets the folder `renders` and its share of `names`.
    Blender is the program named by `BLENDER`, else the one on the path."""
    renders.mkdir(parents=True, exist_ok=True)
    blender = os.environ.get("BLENDER", "blender")
    # Blender leaves with 0 after an error in a script unless told otherwise.
    command = [blender, "--background", "--factory-startup", "--python-exit-code", "1",
               "--python", script, "--", renders]
    shares = [names[i::BLENDERS] for i in range(BLENDERS) if names[i::BLENDERS]]
    running = [subprocess.Popen([*command, *share], stdout=subprocess.DEVNULL) for share in shares]
    if any([each.wait() for each in running]):
        raise SystemExit("Blender could not make the renders")
