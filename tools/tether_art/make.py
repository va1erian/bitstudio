"""Makes the pictures, the map and `src/layout.rv` of `examples/tether` from 3D models:
Blender renders them, and `compose.py` reduces them to the tiles and colours of the
consoles.

Needs Blender 5 and `pip install pillow numpy`. Blender is the program named by the
environment variable `BLENDER`, else the one on the path.

    python tools/tether_art/make.py              renders everything
    python tools/tether_art/make.py robot3 hull  renders these again
    python tools/tether_art/make.py --reduce     uses the renders there are
"""

import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.append(str(HERE.parent / "rally_art"))

import compose  # noqa: E402

RENDERS = ROOT / "target/tether_art"
BLENDERS = 4


def render(names: list[str]) -> None:
    """Has a few Blenders at a time make the renders of these names."""
    RENDERS.mkdir(parents=True, exist_ok=True)
    blender = os.environ.get("BLENDER", "blender")
    # Blender leaves with 0 after an error in a script unless told otherwise.
    command = [blender, "--background", "--factory-startup", "--python-exit-code", "1",
               "--python", HERE / "render.py", "--", RENDERS]
    shares = [names[i::BLENDERS] for i in range(BLENDERS) if names[i::BLENDERS]]
    running = [subprocess.Popen([*command, *share], stdout=subprocess.DEVNULL) for share in shares]
    if any([each.wait() for each in running]):
        raise SystemExit("Blender could not make the renders")


def main() -> None:
    names = sys.argv[1:]
    if names != ["--reduce"]:
        render(names or compose.everything())
    compose.write(RENDERS, ROOT / "examples/tether")


if __name__ == "__main__":
    main()
