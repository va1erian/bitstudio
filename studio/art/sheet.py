"""Reads `.px` files: pictures written as letters and simple shapes."""

import dataclasses
import re

from PIL import Image

import shapes

MOST_SIDE = 1024  # of a picture: rivet refuses larger ones
MOST_FRAMES = 256
COLOUR = re.compile(r"#[0-9a-fA-F]{6}")
NAME = re.compile(r"[A-Za-z0-9_-]{1,40}")


class PxError(Exception):
    """What is wrong, and in which line of which file."""

    def __init__(self, line: int, message: str):
        super().__init__(message)
        self.line = line


@dataclasses.dataclass
class Sheet:
    """Frames of one size, by name, and how many stand side by side in the picture."""

    width: int
    height: int
    columns: int
    tiles: bool
    paintings: bool
    frames: dict[str, Image.Image]

    def place(self, name: str) -> tuple[int, int]:
        """The column and row of a frame."""
        number = list(self.frames).index(name)
        return number % self.columns, number // self.columns

    def picture(self) -> Image.Image:
        """All frames in one picture."""
        rows = -(-len(self.frames) // self.columns)
        whole = Image.new("RGBA", (self.width * self.columns, self.height * rows))
        for name, frame in self.frames.items():
            column, row = self.place(name)
            whole.paste(frame, (column * self.width, row * self.height))
        return whole


def words(text: str) -> list[tuple[int, str]]:
    """The lines with something in them, with their numbers. `//` begins a comment."""
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        line = line.split("//")[0].rstrip()
        if line.strip():
            found.append((number, line.strip()))
    return found


def number(line: int, word: str, least: int, most: int) -> int:
    """A whole number within its limits."""
    if not re.fullmatch(r"-?\d{1,6}", word) or not least <= int(word) <= most:
        raise PxError(line, f"`{word}` is not a number from {least} to {most}")
    return int(word)


def colours(lines: list[tuple[int, str]]) -> dict[str, tuple]:
    """A palette: one letter and one colour in each line."""
    found = {}
    for line, text in lines:
        parts = text.split()
        if len(parts) != 2 or len(parts[0]) != 1 or parts[0] == ">":
            raise PxError(line, "a colour is a letter and #rrggbb, or a letter and `none`")
        if parts[0] in found:
            raise PxError(line, f"`{parts[0]}` has a colour already")
        if parts[1] == "none":
            found[parts[0]] = (0, 0, 0, 0)
        elif COLOUR.fullmatch(parts[1]):
            code = parts[1]
            found[parts[0]] = tuple(int(code[i:i + 2], 16) for i in (1, 3, 5)) + (255,)
        else:
            raise PxError(line, f"`{parts[1]}` is neither #rrggbb nor `none`")
    return found


class Reader:
    """Reads one sheet. `shared` gives the text of a palette file by its name."""

    def __init__(self, text: str, shared):
        self.lines = words(text)
        self.shared = shared
        self.palette: dict[str, tuple] = {".": (0, 0, 0, 0)}
        self.sheet = Sheet(0, 0, 0, False, False, {})

    def read(self) -> Sheet:
        """The sheet, or a `PxError`."""
        blocks = self._blocks()
        for line, head, body in blocks:
            if head[0] == "colours":
                self.palette |= colours(body)
            elif head[0] == "frame":
                self._frame(line, head[1:], body)
            else:
                self._setting(line, head)
        if not self.sheet.frames:
            raise PxError(1, "there is no `frame`")
        self._arrange()
        self._count_colours()
        return self.sheet

    def _blocks(self):
        """Settings, and `colours` and `frame` with the lines that belong to them."""
        blocks, heads = [], ("size", "columns", "tiles", "paintings", "palette", "colours",
                         "frame")
        for line, text in self.lines:
            parts = text.split()
            is_row = blocks and blocks[-1][1][0] == "frame" and len(parts) == 1 and (
                len(text) == self._width(blocks))
            if parts[0] in heads and not is_row:
                blocks.append((line, parts, []))
            elif blocks and blocks[-1][1][0] in ("colours", "frame"):
                blocks[-1][2].append((line, text))
            else:
                raise PxError(line, f"`{parts[0]}` is not known here; known are {', '.join(heads)}")
        return blocks

    @staticmethod
    def _width(blocks) -> int:
        sizes = [head[1] for _, head, _ in blocks if head[0] == "size" and len(head) > 1]
        return int(sizes[-1]) if sizes and sizes[-1].isdigit() else 0

    def _setting(self, line: int, head: list[str]) -> None:
        match head:
            case ["size", width, height]:
                self.sheet.width = number(line, width, 8, MOST_SIDE)
                self.sheet.height = number(line, height, 8, MOST_SIDE)
                if self.sheet.width % 8 or self.sheet.height % 8:
                    raise PxError(line, "consoles draw tiles: both sides are multiples of 8")
            case ["columns", count]:
                self.sheet.columns = number(line, count, 1, 64)
            case ["tiles"]:
                self.sheet.tiles = True
            case ["paintings"]:
                self.sheet.tiles = self.sheet.paintings = True
            case ["palette", name]:
                self.palette |= self.shared(line, name)
            case _:
                raise PxError(line, f"`{' '.join(head)}` is not how `{head[0]}` is written")

    def _frame(self, line: int, head: list[str], body) -> None:
        if len(head) != 1 or not NAME.fullmatch(head[0]):
            raise PxError(line, "a frame has a name of letters, digits, - and _")
        if not self.sheet.width:
            raise PxError(line, "`size` comes before the first frame")
        if head[0] in self.sheet.frames or len(self.sheet.frames) >= MOST_FRAMES:
            raise PxError(line, f"`{head[0]}` is there twice, or there are over {MOST_FRAMES}")
        frame = Image.new("RGBA", (self.sheet.width, self.sheet.height))
        rows = 0
        for at, text in body:
            if text.startswith(">"):
                try:
                    frame = shapes.draw(frame, text[1:].split(), self.palette, self.sheet.frames)
                except shapes.ShapeError as error:
                    raise PxError(at, str(error)) from error
            else:
                self._row(frame, at, rows, text)
                rows += 1
        if rows not in (0, self.sheet.height):
            raise PxError(line, f"`{head[0]}` has {rows} rows and needs {self.sheet.height}")
        self.sheet.frames[head[0]] = frame

    def _row(self, frame: Image.Image, line: int, y: int, text: str) -> None:
        if len(text) != self.sheet.width:
            raise PxError(line, f"this row has {len(text)} letters and needs {self.sheet.width}")
        if y >= self.sheet.height:
            raise PxError(line, f"a frame has only {self.sheet.height} rows")
        for x, letter in enumerate(text):
            if letter not in self.palette:
                raise PxError(line, f"`{letter}` has no colour")
            if self.palette[letter][3]:
                frame.putpixel((x, y), self.palette[letter])

    def _arrange(self) -> None:
        """How many frames stand in a row, so that the picture is no larger than one may be."""
        sheet, count = self.sheet, len(self.sheet.frames)
        sheet.columns = sheet.columns or min(count, 8, MOST_SIDE // sheet.width)
        size = (sheet.columns * sheet.width, -(-count // sheet.columns) * sheet.height)
        if max(size) > MOST_SIDE:
            raise PxError(1, f"all frames together are {size[0]}x{size[1]} pixels, and a picture "
                             f"has at most {MOST_SIDE} each way: fewer frames, or smaller ones")

    def _count_colours(self) -> None:
        """The limits of docs/language.md, "Assets", told before the compiler does."""
        most = 60 if self.sheet.tiles else 15
        used = {c for f in self.sheet.frames.values() for _, c in f.getcolors(1 << 20) if c[3]}
        if len(used) > most:
            kind = "a sheet of tiles" if self.sheet.tiles else "an image"
            raise PxError(1, f"{kind} may use {most} colours, and this one has {len(used)}")
