"""Makes the pictures of `docs/undergrounds`.

    python tools/undergrounds_art/make.py --emberfall ../bitstudio-emberfall

`--emberfall` is a checkout with the whole of Emberfall, whose people are used here. Without it
the one that this file is in is taken. Needs Blender 5, `pip install pillow numpy`, and
`cargo build --release -p rivet-cli`. `--only rooms` leaves out what was rendered before.
"""

import argparse
import os
import pathlib
import shutil
import subprocess
import sys

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path[:0] = [str(HERE)]

import preview  # noqa: E402
import scenes  # noqa: E402

OUT = ROOT / "docs/undergrounds"
RENDERS = preview.WORK / "renders"


def blender() -> str:
    usual = pathlib.Path("C:/Program Files/Blender Foundation/Blender 5.0/blender.exe")
    return os.environ.get("BLENDER") or shutil.which("blender") or str(usual)


def render(tools: pathlib.Path) -> None:
    """Runs the three scripts for Blender at the same time."""
    jobs = {"figures.py": RENDERS / "figures.json", "textures.py": RENDERS / "textures", "posters.py": RENDERS / "posters"}
    RENDERS.mkdir(parents=True, exist_ok=True)
    running = [subprocess.Popen([blender(), "-b", "--python-exit-code", "1", "-P", HERE / name, "--", tools, out],
                                stdout=subprocess.DEVNULL) for name, out in jobs.items()]
    if any([job.wait() for job in running]):
        raise SystemExit("Blender has failed; run one of its scripts by hand to see why")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--emberfall", type=pathlib.Path, default=ROOT)
    parser.add_argument("--only", choices=["rooms"])
    args = parser.parse_args()
    tools = args.emberfall.resolve() / "tools"
    if args.only is None:
        render(tools)
    sys.path.append(str(tools / "emberfall_art"))
    import sheets
    from looks import LOOKS

    studio = preview.Studio(RENDERS / "textures", RENDERS / "figures.json", LOOKS)
    OUT.mkdir(parents=True, exist_ok=True)
    shots = {}
    for name, (plan, kit, light, folk, focus, more) in scenes.ROOMS.items():
        shots[name], counts = preview.room_picture(studio, name, plan, kit, light, folk, focus, more=more)
        print(name, counts)
    sheets.grid(list(shots.values()), 2).save(OUT / "rooms.png")
    sheets.turn(studio).save(OUT / "turn.png")
    sheets.people(studio).save(OUT / "people.png")
    sheets.machines(studio).save(OUT / "machines.png")
    sheets.screens(shots, RENDERS / "posters").save(OUT / "screens.png")
    sheets.mission_map().save(OUT / "mission.png")
    poster = Image.open(RENDERS / "posters/way_down.png").convert("RGB")
    poster.save(OUT / "way_down.png", optimize=True)


if __name__ == "__main__":
    main()
