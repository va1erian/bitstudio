"""Draws what is in the folder `art` of the project in the current folder.

    art/NAME.pal   colours that several pictures share
    art/NAME.px    a picture       -> gfx/NAME.png, and art/preview/NAME.png, enlarged
                   with `paintings` in it also maps/NAME_FRAME.map for each frame
    art/NAME.lay   a level         -> maps/NAME.map

usage: px [NAME]...     without names, all of them
"""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from PIL import Image

import layout
import sheet

MOST_BYTES = 1 << 20
PREVIEW_WIDTH = 768


class Studio:
    """The folder of a project."""

    def __init__(self, project: pathlib.Path):
        self.project = project
        self.art = project / "art"

    def text(self, path: pathlib.Path, line: int = 1) -> str:
        """A source. Nothing but a file of this folder is one."""
        if not path.is_file() or path.is_symlink() or path.stat().st_size > MOST_BYTES:
            raise sheet.PxError(line, f"there is no art/{path.name}, or it is over 1 MB")
        try:
            return path.read_text("utf-8-sig")
        except UnicodeDecodeError as error:
            raise sheet.PxError(line, f"art/{path.name} is not text") from error

    def _named(self, line: int, name: str, suffix: str) -> str:
        if not sheet.NAME.fullmatch(name):
            raise sheet.PxError(line, f"`{name}` is not a name")
        return self.text(self.art / f"{name}{suffix}", line)

    def palette(self, line: int, name: str) -> dict:
        """The colours of a palette file."""
        text = self._named(line, name, ".pal")
        try:
            return sheet.colours(sheet.words(text))
        except sheet.PxError as error:
            raise sheet.PxError(line, f"{name}.pal:{error.line}: {error}") from error

    def drawn(self, line: int, name: str) -> sheet.Sheet:
        """A sheet that a layout names."""
        text = self._named(line, name, ".px")
        try:
            return sheet.Reader(text, self.palette).read()
        except sheet.PxError as error:
            raise sheet.PxError(line, f"{name}.px:{error.line}: {error}") from error

    def draw(self, path: pathlib.Path) -> str:
        """Makes one picture or map, and says what it is."""
        if path.suffix == ".lay":
            made = layout.compiled(self.text(path), self.drawn)
            self._write(f"maps/{path.stem}.map", lambda to: to.write_text(
                made, "utf-8", newline="\n"))
            return f"maps/{path.stem}.map  {made.split(chr(10), 1)[0]}"
        read = sheet.Reader(self.text(path), self.palette).read()
        picture = read.picture()
        self._write(f"gfx/{path.stem}.png", picture.save)
        self._write(f"art/preview/{path.stem}.png", preview(picture).save)
        if read.paintings:
            return self._paintings(path.stem, read)
        size = f"{len(read.frames)} frames of {read.width}x{read.height}"
        return f"gfx/{path.stem}.png  {size}, {read.columns} in a row"

    def _paintings(self, name: str, read: sheet.Sheet) -> str:
        """The maps of a sheet of paintings."""
        for frame in read.frames:
            made = layout.painting(name, read, frame)
            self._write(f"maps/{name}_{frame}.map", lambda to, made=made: to.write_text(
                made, "utf-8", newline="\n"))
        return (f"gfx/{name}.png and maps/{name}_FRAME.map for {', '.join(read.frames)}: "
                f"{layout.different_tiles(read)} different tiles of 8x8, and about 1000 fit on the "
                "consoles together with all else on the playfields")

    def _write(self, name: str, save) -> None:
        path = self.project / name
        path.parent.mkdir(parents=True, exist_ok=True)
        save(path)


def preview(picture: Image.Image) -> Image.Image:
    """The picture as large as eyes need it, on grey squares where it is see-through."""
    scale = max(1, min(12, PREVIEW_WIDTH // picture.width))
    large = picture.resize((picture.width * scale, picture.height * scale),
                           Image.Resampling.NEAREST)
    ground = Image.new("RGBA", large.size, (120, 120, 120, 255))
    square = Image.new("RGBA", (4 * scale, 4 * scale), (150, 150, 150, 255))
    for y in range(0, large.height, 4 * scale):
        for x in range(y // (4 * scale) % 2 * 4 * scale, large.width, 8 * scale):
            ground.paste(square, (x, y))
    ground.alpha_composite(large)
    return ground


def main(names: list[str]) -> int:
    """Draws, and gives the exit code."""
    here = Studio(pathlib.Path.cwd())
    known = sorted([*here.art.glob("*.px"), *here.art.glob("*.lay")])
    chosen = [path for path in known if not names or path.stem in names]
    if missing := set(names) - {path.stem for path in known}:
        print(f"there is nothing named {', '.join(sorted(missing))} in art/")
        return 1
    wrong = 0
    for path in chosen:
        try:
            print(here.draw(path))
        except sheet.PxError as error:
            wrong += 1
            print(f"art/{path.name}:{error.line}: {error}")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
