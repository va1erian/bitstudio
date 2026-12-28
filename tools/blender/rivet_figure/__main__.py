"""Writes a figure without a window:

    blender --background hero.blend --python tools/blender/rivet_figure/__main__.py -- game/models/hero.figure
"""

import pathlib
import sys

# Blender runs this as a file that belongs to no package.
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))

import rivet_figure  # noqa: E402 - found only there

rivet_figure.main(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
