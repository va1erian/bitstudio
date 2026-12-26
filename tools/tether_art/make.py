"""Makes the pictures, the map and `src/layout.rv` of `examples/tether` from 3D models:
Blender renders them, and `compose.py` reduces them to the tiles and colours of the
consoles.

Needs Blender 5 and `pip install pillow numpy`. Blender is the program named by the
environment variable `BLENDER`, else the one on the path.

    python tools/tether_art/make.py              renders everything
    python tools/tether_art/make.py robot3 hull  renders these again
    python tools/tether_art/make.py --reduce     uses the renders there are
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.append(str(HERE.parent / "clay"))

import compose  # noqa: E402
import farm  # noqa: E402

RENDERS = ROOT / "target/tether_art"


def main() -> None:
    names = sys.argv[1:]
    if names != ["--reduce"]:
        farm.render(HERE / "render.py", RENDERS, names or compose.everything())
    compose.write(RENDERS, ROOT / "examples/tether")


if __name__ == "__main__":
    main()
