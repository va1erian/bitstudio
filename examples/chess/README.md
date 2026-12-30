# Chess 3D

Chess on a board that turns in space, against the computer or a friend.

| Button | |
|---|---|
| directions | move the arrow; the way it goes follows the camera |
| A | take up a piece, then choose where it goes |
| B | put the piece back |
| C + left, right | turn the board |
| C + up, down | look at it from higher up or further down |
| Start | pause, and leave the game from there |

The camera stays where it is while the computer thinks about its answer. In a game
that you only watch, it can always move. A pause while it thinks does not cut its time short.

In the title, up and down choose a line, and left and right change it: who plays
which side, and the level. With two players, either pad moves, and the board turns to
whoever is next.

All rules are there: castling, taking in passing, the choice of a piece for a pawn
that arrives, and draws by stalemate, by repeating a position three times, after 50
quiet moves of both, and with too few pieces left.

## The picture

The board is drawn into the [canvas](../../docs/language.md#the-canvas): a frame, one
dark face, and then every other file and every other rank as a strip in which dark and
light change places. That makes 64 squares from 9 shapes. Squares with a colour of
their own follow, and the sides of the frame that the camera sees. `src/view.rv` cuts
this into small jobs and does a few in each frame, or many while the camera moves. The
points of the next picture are found while the last one is on its way to the screen.

The pieces are sprites that stand on the middles of the squares, in four sizes and with
the knight seen from five sides, sorted by the camera's direction. They are placed anew
in the frame in which a new picture of the board is shown, so that both always fit.

`tools/draw_chess.py` renders the pieces from solid models as this camera sees them.

## The opponent

`src/search.rv` is an alpha-beta search with captures followed to their end. As
functions of Rivet do not call themselves, each ply has its place in arrays. It is a
script that stops after a while in each frame, and finds out by itself how much the
machine can do in one.

| Level | Moves ahead | At most |
|---|---|---|
| Novice, who misjudges a lot | 1 | 10 s |
| Club | 2 | 10 s |
| Expert | 3 | 25 s |
| Master | 5 | 50 s |

A move is one of either side. A Mega Drive looks at 200 to 280 positions a second, so there
the clock ends many searches of the higher levels.

The Super Nintendo cartridge has a second processor,
[an SA-1](../../docs/architecture.md#the-sa-1), which the whole game runs on. On the emulator:

| | without it | with it |
|---|---|---|
| positions a second, Expert | 282 | 693 |
| positions a second, Master | 210 | 1022 |
| an answer of the Master after e4 | stopped after 50 s | complete after 30 s |
| pictures a second while the board turns | 5.0 | 8.7 |

`rivet test examples/chess` runs the tests in `tests`: they count the positions the rules lead
to, against known numbers, and give the opponent problems with one solution.
