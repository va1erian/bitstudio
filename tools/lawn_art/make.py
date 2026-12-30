"""Makes the pictures, models and the levels of `examples/lawn` from 3D models: Blender builds
and bakes them, and the rest reduces them to what the consoles draw.

Needs `pip install bpy==5.3.1 numpy pillow shapely`, which is Blender as a module of Python.

    python tools/lawn_art/make.py                 bakes everything, in some minutes
    python tools/lawn_art/make.py gnome car_red   bakes these again
    python tools/lawn_art/make.py --compose       uses the renders there are, for the plans of the tracks
"""

import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "clay")]

import compose  # noqa: E402

ROOT = HERE.parent.parent
RENDERS = ROOT / "target/lawn_art"
GAME = ROOT / "examples/lawn"
# Blender uses several threads itself, so there are few of them.
BLENDERS = max(1, (os.cpu_count() or 4) // 2)


def _run(names: list[str]) -> list[subprocess.Popen]:
    command = [sys.executable, HERE / "model.py", RENDERS]
    shares = [names[i::BLENDERS] for i in range(BLENDERS) if names[i::BLENDERS]]
    return [subprocess.Popen([*command, *share], stdout=subprocess.DEVNULL) for share in shares]


def bake(names: list[str]) -> None:
    if any([each.wait() for each in _run(names)]):
        raise SystemExit("Blender could not bake the models")


def every_name() -> list[str]:
    """What there is to bake; only Blender can load the models."""
    listed = subprocess.run([sys.executable, HERE / "model.py", "--list"], capture_output=True, text=True, check=True)
    return listed.stdout.split()


def main() -> None:
    names = sys.argv[1:]
    known = every_name()
    if names != ["--compose"]:
        bake(names or known)
    compose.write(RENDERS, known, GAME)


if __name__ == "__main__":
    main()
