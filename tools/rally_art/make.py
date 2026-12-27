"""Makes the pictures of `examples/rally` from 3D models: Blender renders them, and
`compose.py` reduces them to the tiles and colours of the consoles.

Needs Blender 5 and `pip install pillow numpy`. Blender is the program named by the
environment variable `BLENDER`, else the one on the path.

    python tools/rally_art/make.py            renders everything
    python tools/rally_art/make.py red0 pine  renders these again
    python tools/rally_art/make.py --reduce   uses the renders there are
    python tools/rally_art/make.py --cars     renders what moves in a race, and leaves the
                                              title and the scenery in the game as they are
    python tools/rally_art/make.py --track quarry   renders what this track is made of, and
                                              leaves the other pictures as they are
    python tools/rally_art/make.py --roads    needs neither: works out the roads and what
                                              they are made of, for the scenery in the game
"""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import compose  # noqa: E402
import farm  # noqa: E402
import pace  # noqa: E402
import pieces  # noqa: E402
import tracks  # noqa: E402
import wares  # noqa: E402
from space import DUST_FRAMES, HEADINGS, PAINTS, SIGNS  # noqa: E402

ROOT = HERE.parent.parent
RENDERS = ROOT / "target/rally_art"
GAME = ROOT / "examples/rally"


def _scenery(wanted) -> set[str]:
    """The names of the renders that the scenery of these tracks is made of."""
    painted = [track for track in wanted if track.place]
    return ({f"{track.place}-{_drawn(piece)}" for track in painted for piece in {"grass", "we", "ns"} | track.pieces()}
            | {name for track in painted for name, _ in track.things})


def _drawn(piece: str) -> str:
    kind, *leap = piece.split("-")
    return "-".join([pieces.drawn(kind)[0], *leap])


def write_tracks(anew: set[str]) -> None:
    compose.write_tracks(GAME, compose.Renders(RENDERS), anew)
    pace.write(GAME / "src/paces.rv")


def main() -> None:
    names = sys.argv[1:]
    if names == ["--roads"]:
        write_tracks(set())
        return
    if names[:1] == ["--track"]:
        track = next(each for each in tracks.ALL if each.map == names[1])
        farm.render(HERE / "render.py", RENDERS, sorted(_scenery([track])))
        write_tracks({track.map})
        return
    cars = [*(f"{paint}{i}" for paint in PAINTS for i in range(HEADINGS)),
            *(f"flat{paint}" for paint in PAINTS), *(f"ball{i}" for i in range(wares.BALLS)),
            *(f"roller{i}" for i in range(wares.ROLLERS)),
            *(f"dust{i}" for i in range(DUST_FRAMES)), *(f"sign{text}" for text in SIGNS)]
    if names == ["--cars"]:
        farm.render(HERE / "render.py", RENDERS, cars)
        compose.write_sprites(compose.Renders(RENDERS), GAME)
        return
    if names != ["--reduce"]:
        farm.render(HERE / "render.py", RENDERS, names or [*sorted(_scenery(tracks.ALL)), *cars, "title"])
    compose.write(RENDERS, GAME)
    pace.write(GAME / "src/paces.rv")


if __name__ == "__main__":
    main()
