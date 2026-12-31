"""Makes the pictures, models and rooms of `examples/undergrounds`.

    python tools/undergrounds_game/make.py            # all but the renders, which have to be there
    python tools/undergrounds_game/make.py --render   # those first; needs Blender 5

Needs `pip install pillow numpy`. The renders are those of `tools/undergrounds_art`, in `target`.
"""

import argparse
import os
import shutil
import subprocess

import cellars
import decor
import figures
import moves
import pictures
import shades
import things


def render() -> None:
    blender = os.environ.get("BLENDER") or shutil.which("blender") or "blender"
    art = pictures.ROOT / "tools/undergrounds_art"
    for name in ("textures", "posters"):
        out = pictures.RENDERS / name
        subprocess.run([blender, "-b", "--python-exit-code", "1", "-P", art / f"{name}.py", "--", pictures.ROOT / "tools", out], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--render", action="store_true", help="renders the walls and the large pictures again")
    if parser.parse_args().render:
        render()
    pictures.paint()
    cellars.build()
    decor.build()
    figures.build()
    moves.build()
    shades.build()
    things.build()
