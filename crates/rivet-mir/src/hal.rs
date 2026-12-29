//! What the hardware does for a program.

use crate::{Kind, Target, Ty};

/// The hardware operations a backend implements. `docs/architecture.md`
/// ("The HAL") is the specification; argument types are given here in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HalOp {
    /// `() -> U16`: ends the frame. Presents everything written since the last
    /// call at the next vertical blank, samples the pads, empties the sprite
    /// list, and returns how many blanks passed since the previous call (>= 1).
    EndFrame,
    /// `(image U8, frame U8, x I16, y I16, flags U8)`: adds a sprite to the
    /// frame. Earlier sprites are drawn on top. Flags: 1 flips x, 2 flips y.
    Sprite,
    /// The same for a sprite that is in front of cells with the over-sprites bit. Which of
    /// two sprites is on top is still up to their order alone.
    SpriteOver,
    /// `(layer U8, x U16, y U16, cell U16)`: writes a playfield cell; `x`
    /// wraps at 64 and `y` at 32. Layer 0 is the back, 1 the front.
    SetCell,
    /// `(layer U8, x U16, y U16) -> U16`: reads a cell back.
    GetCell,
    /// `(how U8, x U16, y U16, count U16, place U16, step U16, sheet U16)`: shows a line
    /// of a map in the cells of a playfield that have the same `x` and `y`, which wrap as
    /// in `SetCell`. The map is read from [`MapTables`](crate::assets::MapTables), and
    /// all of the line must be in it. `how` is a sum: 1 for the front layer, 2 for a
    /// line that goes down and not to the right, 4 if `sheet` is where the cells of a
    /// painting begin in the table of cells and not a cell to count from, and 8 for
    /// tiles over sprites. `place` is where in the table of places the block of the first
    /// cell is, and `step` how many places on that of the next block. An empty cell of the
    /// map becomes blank, and a blank one is never over sprites. Only on consoles: the
    /// library does without it elsewhere.
    MapLine,
    /// `(layer U8, x I16, y I16)`: the map pixel shown at the screen's corner.
    Scroll,
    /// `(index U8, color U16)`: sets one of the [`Target::colors`](crate::Target::colors),
    /// native encoding.
    /// Entry 0 is the backdrop.
    SetColor,
    /// `(level U8)`: picture brightness, 0 (black) to 15 (full), and on to 30 (white) with
    /// light added to everything.
    Fade,
    /// `(stage U8)`: puts the tiles and colours of a stage in video memory, with
    /// the picture off while they are copied. Takes some frames.
    ///
    /// In 3D projects, it brings the meshes and textures of a stage, while the picture of
    /// the last frame stays. What was drawn since is gone, and no blank of that time
    /// counts for the next `EndFrame`.
    ///
    /// A stage with a [`Still`](crate::assets::Still) shows that instead.
    Stage,
    /// `(player U8) -> U16`: buttons held, sampled once a frame and handed over by
    /// `EndFrame`: up 1, down 2, left 4, right 8, A 16, B 32, C 64, Start 128.
    ///
    /// In 3D projects also Y 256, L 512, R 1024 and Select 2048. In 2D ones, on the
    /// consoles, a button also counts as held for one turn if it was down only
    /// between two `EndFrame`s, and the high byte has those that the turn before
    /// already had and that were let go and pressed again; else it is 0.
    Pad,
    /// `(voice U8, instrument U8, pitch U16, volume U8)`: plays a voice, one of
    /// [`Kind::voices`].
    /// The volume is in the lower half of its byte; the upper half is how many steps
    /// quieter the game wants it, and a note that this makes silent is held all the
    /// same. The first volume above 0 strikes a note with an instrument of
    /// [`Assets`](crate::assets::Assets); later ones change its pitch and volume, and not the
    /// instrument. Volume 0 lets the note go, and the other arguments then mean
    /// nothing. Pitch: MIDI note times 16. Not on machines
    /// where [`Target::plays_scores`].
    Voice,
    /// `(value I32)`: prints to the developer console on PC and PlayStation; nothing
    /// elsewhere.
    Log,
    /// `(tile U16, letter U8, x I16)`: draws a letter into a tile of
    /// [`Lettering`](crate::assets::Lettering), `x` pixels (-7..=7) from its
    /// left edge. Pixels left of the letter stay; those right of it become
    /// the font's paper.
    DrawLetter,
    /// `(channel U8, y U16, count U16, from U16, add I16)`: gives `count` lines
    /// of the picture, from line `y` on, values of their own: those of
    /// [`Assets::lines`](crate::assets::Assets::lines) from `from` on, plus
    /// `add`. Channel 0 is the backdrop's colour, 1 the x of the back layer's
    /// scroll and 2 that of the front one's. A frame that writes to a channel
    /// writes all its lines; later ones win.
    Lines,
    /// `(window U8, y U16, count U16, from U16, x I16, left U16, right U16)`: gives `count`
    /// lines of the picture, from line `y` on, their part of one of the two windows of
    /// [`HalOp::Spotlight`]. With `from` 0 that is from pixel `left` up to `right`. Else it is
    /// to each side of `x` as wide as the values of
    /// [`Assets::lines`](crate::assets::Assets::lines) from `from` on say, 1..=255, and
    /// no farther than `left` and `right`. A line has nothing of a window that ends where it
    /// begins or before.
    ///
    /// Window 0 is what is seen: elsewhere there is only the backdrop. Window 1 is what is
    /// bright: the rest of window 0 is half as bright. Window 2 is window 0 on lines on which
    /// the front layer is seen everywhere. A frame that writes to a window writes all
    /// its lines; later ones win, and they stay until written again.
    Spans,
    /// `(on U8)`: whether the windows of [`HalOp::Spans`] hold. They do not at first. While
    /// `Fade` adds light, all that is seen is as bright.
    Spotlight,
    /// `()`: empties the [`Canvas`](crate::assets::Canvas): colour 0 everywhere.
    ClearCanvas,
    /// `(x0 I16, y0 I16, x1 I16, y1 I16)`: a side of the shape to fill next. One
    /// that goes down bounds it on the right, one that goes up on the left. Both
    /// `y` are from 0 to the height of the canvas; `x` may lie beside it.
    CanvasEdge,
    /// `(color U8)`: fills the shape whose sides were given since the last one
    /// with an entry (0..=15) of the canvas's palette.
    FillCanvas,
    /// `(bits U8)`: in the shape whose sides were given, exclusive-ors the palette
    /// entry of each pixel with these bits (0..=15).
    FlipCanvas,
    /// `(layer U8, x U16, y U16)`: sends the canvas to video memory, and once it
    /// is there shows it, with its corner in a cell of a playfield.
    ShowCanvas,
    /// `() -> U16`: 0 once the picture of the last `ShowCanvas` is on its way
    /// to the screen: it shows from the next `EndFrame` on.
    CanvasLeft,
    /// `(sound U16)`: plays one of the effects of
    /// [`Score`](crate::score::Score), counted from 1, beside the song; 0 is
    /// silence. Only where [`Target::plays_scores`].
    Effect,
    /// `(music U16)`: ends the song, if there is one, and starts another of
    /// [`Score`](crate::score::Score), counted from 1; 0 starts none. Only where
    /// [`Target::plays_scores`].
    Song,
    /// `(what U16)`: turns voices down. The lower byte is by how many steps of 2 dB
    /// (0..=15, at which nothing is heard), the upper the first of the voices: 0 for
    /// the four of the song, 4 for the two of the effects. It holds for what sounds
    /// and what comes. Only where [`Target::plays_scores`].
    Volume,
    /// `(at U16) -> U16`: a byte of the memory that outlasts the program, of
    /// [`SAVE_BYTES`](crate::SAVE_BYTES) bytes. `at` wraps at its end. On a memory card it
    /// has to be less than [`CARD_BYTES`](crate::CARD_BYTES), and the byte is that of the
    /// card which [`HalOp::Card`] found last, or 0 if that cannot be read.
    ReadSave,
    /// `(at U16, value U8)`: writes a byte of that memory. On a memory card it is only there
    /// after [`HalOp::Card`], and of every 128 bytes of which some are written, those that
    /// are not may change.
    WriteSave,
    /// `(write U8) -> U16`: with 0, looks for a memory card, which can be another one each
    /// time; with 1, puts what was written on the card that was found last. Returns 1 if
    /// the card is there and has the game's saves or room for them, or if all is written,
    /// and else 0. Only where [`Target::saves_on_card`].
    Card,
    /// `(code U8, x I16, y I16)`: adds a letter of
    /// [`Space::glyphs`](crate::space::Space::glyphs) to the frame, 8x8 pixels with its corner at `x`, `y`, over everything and over the letters added
    /// before it. This and all below is only in 3D projects.
    Letter,
    /// `(nine I16, x I32, y I32, z I32)`: the turn and place of the meshes that follow, as
    /// the camera sees them: `x` to the right, `y` down and `z` away. The turn is what a
    /// mesh's own `x`, `y` and `z` add to each of those, row by row, with 4096 for 1;
    /// the place is in 16.16 fixed point.
    Transform,
    /// `(mesh U16, tint U16, behind U16, mirrored U8)`: adds a mesh of
    /// [`Space::meshes`](crate::space::Space::meshes) to the frame, its colours times
    /// the tint. Faces that look away are left out, and so are those with a corner 256
    /// units away or farther. What is nearer than `Lens` / 512 units, or far beside the
    /// picture, is cut off. They are drawn from the farthest to the nearest, by the mean
    /// depth of their corners in steps of a quarter of a unit; of those in one step, the
    /// last is drawn first. `behind` is how many steps farther away they are sorted than
    /// they are, less than [`MOST_BEHIND`](crate::space::MOST_BEHIND): for a floor, whose
    /// faces would cover the feet of what stands on their farther half. `mirrored` is 1 if
    /// the turn of the mesh mirrors it, so that the corners of its faces go the other way
    /// around, and 0 if not.
    Mesh,
    /// `(distance U16)`: how far away the picture is for the camera, in pixels: the
    /// larger, the narrower is what it sees. 1..=1024, and 256 at first.
    Lens,
    /// `(x I16, y I16, z I16, light U16, shade U16)`: where light comes from, as the
    /// camera sees it and with 4096 for a length of 1, its colour, and that of what is
    /// in the shade. A face gets the shade and as much of the light as it looks there.
    /// All white shade and no light at first.
    Light,
    /// `(color U16)`: the colour behind everything, in this frame already. Black at first.
    Backdrop,
    /// `(from U16, to U16)`: how far away, in parts of a [`UNIT`](crate::space::UNIT),
    /// things begin to take the colour of the backdrop, and where they are gone. `to` is
    /// at least one more than `from`. There is none at first.
    Fog,
    /// `(texture U16, left U8, top U8, width U16, height U16, x I16, y I16, tint U16, mix
    /// U8)`: adds a part of a texture of [`Space::textures`](crate::space::Space::textures) to
    /// the frame, pixel by pixel with its corner at `x`, `y` and its colours times the tint. It
    /// is over all meshes, and over the letters and pictures added before it. `mix` is a
    /// [number of a `Mix`](crate::space::Mix::number).
    Picture,
    /// `(moving U16, column U16, row U16)`: puts a frame on the texture of one of
    /// [`Space::moving`](crate::space::Space::moving), seen from the next frame on. The first
    /// is in column 0 and row 0. Said again in each frame, as a full list has no room for it.
    Paint,
    /// `(x I16, y I16, z I16, reach U16, color U16)`: a lamp for the next `Mesh` alone, of
    /// at most [`MOST_LAMPS`](crate::space::MOST_LAMPS), as the mesh sees it: its place
    /// among the points of the mesh, less than 256 units away along each axis, and how far
    /// it reaches, 2 to 64 units, both in 64ths of a unit. Each corner gets its light, times
    /// `1 - (d / reach)²` at a distance of `d`, wherever its face looks.
    Lamp,
    /// `(x I16, y I16, z I16, color U16)`: a second light like that of `Light` for the next
    /// `Mesh` alone. A face gets half of it wherever it looks, and the other half as much as
    /// it looks to where it comes from.
    Glow,
    /// `(voice U8, left U16, right U16)`: how loud a voice is on each side, beside what
    /// `Voice` says: 256 for all of it, as at first, down to 0. It holds for what sounds and
    /// what comes, until it is told anew.
    Sides,
    /// `(player U8) -> U16`: where the stick of a pad was when `EndFrame` read it. The low
    /// byte is how far to the right and the high one how far up, each from -127 to 127 as
    /// an `i8`. 0 is the middle, and what a pad without a stick says. One at rest is hardly
    /// ever quite in the middle.
    Stick,
    /// `(what U8)`: the program does without something that it asked for in this frame, a
    /// [number of a `Lack`](crate::space::Lack::number). It changes nothing: it is for
    /// whoever makes the game, so only the PC has it.
    Lack,
    /// `(pad U16, pad2 U16)`: a turn begins or is awaited, in a program with tests only.
    /// The game and its test take turns: whichever says this waits until the other does.
    /// The test says which buttons are held in the turn that it waits for; from the game,
    /// both are 0. This and all below is only on the PC, in what [`testing`](crate::testing)
    /// describes.
    TestTurn,
    /// `(value I32)`: a value that the next `TestFail` shows, in the order of its sides.
    TestValue,
    /// `(check U16)`: ends the test, as one of its [`Check`](crate::testing::Check)s does
    /// not hold.
    TestFail,
}

/// The arguments of [`HalOp::Transform`].
const TRANSFORM: [Ty; HalOp::MOST_PARAMS] = {
    let mut types = [Ty::I16; HalOp::MOST_PARAMS];
    let mut place = 9;
    while place < types.len() {
        types[place] = Ty::I32;
        place += 1;
    }
    types
};

/// The arguments of [`HalOp::MapLine`].
const MAP_LINE: [Ty; 7] = [Ty::U8, Ty::U16, Ty::U16, Ty::U16, Ty::U16, Ty::U16, Ty::U16];

/// The arguments of [`HalOp::Spans`].
const SPANS: [Ty; 7] = [Ty::U8, Ty::U16, Ty::U16, Ty::U16, Ty::I16, Ty::U16, Ty::U16];

/// The arguments of [`HalOp::Picture`].
const PICTURE: [Ty; 9] = [
    Ty::U16,
    Ty::U8,
    Ty::U8,
    Ty::U16,
    Ty::U16,
    Ty::I16,
    Ty::I16,
    Ty::U16,
    Ty::U8,
];

impl HalOp {
    /// The most arguments that an operation has.
    pub const MOST_PARAMS: usize = 12;

    /// The type of the result, if there is one.
    pub const fn result(self) -> Option<Ty> {
        match self {
            HalOp::EndFrame
            | HalOp::GetCell
            | HalOp::Pad
            | HalOp::CanvasLeft
            | HalOp::ReadSave
            | HalOp::Stick
            | HalOp::Card => Some(Ty::U16),
            _ => None,
        }
    }

    /// The argument types.
    pub const fn params(self) -> &'static [Ty] {
        match self {
            HalOp::EndFrame | HalOp::ClearCanvas | HalOp::CanvasLeft => &[],
            HalOp::Sprite | HalOp::SpriteOver => &[Ty::U8, Ty::U8, Ty::I16, Ty::I16, Ty::U8],
            HalOp::SetCell => &[Ty::U8, Ty::U16, Ty::U16, Ty::U16],
            HalOp::GetCell => &[Ty::U8, Ty::U16, Ty::U16],
            HalOp::MapLine => &MAP_LINE,
            HalOp::Scroll => &[Ty::U8, Ty::I16, Ty::I16],
            HalOp::SetColor => &[Ty::U8, Ty::U16],
            HalOp::Spans => &SPANS,
            HalOp::Fade
            | HalOp::Stage
            | HalOp::Pad
            | HalOp::Stick
            | HalOp::Card
            | HalOp::Spotlight => &[Ty::U8],
            HalOp::FillCanvas | HalOp::FlipCanvas => &[Ty::U8],
            HalOp::Voice => &[Ty::U8, Ty::U8, Ty::U16, Ty::U8],
            HalOp::Effect | HalOp::Song | HalOp::Volume | HalOp::ReadSave => &[Ty::U16],
            HalOp::WriteSave => &[Ty::U16, Ty::U8],
            HalOp::Lack => &[Ty::U8],
            HalOp::Log => &[Ty::I32],
            HalOp::Letter => &[Ty::U8, Ty::I16, Ty::I16],
            HalOp::DrawLetter => &[Ty::U16, Ty::U8, Ty::I16],
            HalOp::Lines => &[Ty::U8, Ty::U16, Ty::U16, Ty::U16, Ty::I16],
            HalOp::CanvasEdge => &[Ty::I16, Ty::I16, Ty::I16, Ty::I16],
            HalOp::ShowCanvas => &[Ty::U8, Ty::U16, Ty::U16],
            HalOp::Transform => &TRANSFORM,
            HalOp::Mesh => &[Ty::U16, Ty::U16, Ty::U16, Ty::U8],
            HalOp::Lens => &[Ty::U16],
            HalOp::Light => &[Ty::I16, Ty::I16, Ty::I16, Ty::U16, Ty::U16],
            HalOp::Backdrop => &[Ty::U16],
            HalOp::Fog => &[Ty::U16, Ty::U16],
            HalOp::Picture => &PICTURE,
            HalOp::Paint => &[Ty::U16, Ty::U16, Ty::U16],
            HalOp::Lamp => &[Ty::I16, Ty::I16, Ty::I16, Ty::U16, Ty::U16],
            HalOp::Glow => &[Ty::I16, Ty::I16, Ty::I16, Ty::U16],
            HalOp::Sides => &[Ty::U8, Ty::U16, Ty::U16],
            HalOp::TestTurn => &[Ty::U16, Ty::U16],
            HalOp::TestValue => &[Ty::I32],
            HalOp::TestFail => &[Ty::U16],
        }
    }

    /// Whether the machine has this operation.
    pub const fn is_on(self, target: Target) -> bool {
        let flat = matches!(target.kind(), Kind::Flat);
        match self {
            HalOp::EndFrame | HalOp::Pad | HalOp::Log | HalOp::Stage => true,
            HalOp::ReadSave | HalOp::WriteSave => true,
            HalOp::Card => target.saves_on_card(),
            HalOp::Letter
            | HalOp::Transform
            | HalOp::Mesh
            | HalOp::Lens
            | HalOp::Light
            | HalOp::Backdrop
            | HalOp::Fog
            | HalOp::Picture
            | HalOp::Paint
            | HalOp::Lamp
            | HalOp::Glow
            | HalOp::Sides
            | HalOp::Stick => !flat,
            HalOp::Lack => !flat && !target.is_console(),
            HalOp::Voice => !target.plays_scores(),
            HalOp::Effect | HalOp::Song | HalOp::Volume => target.plays_scores(),
            HalOp::MapLine => flat && target.is_console(),
            // A Mega Drive's window is a rectangle at an edge that hides nothing of sprites.
            HalOp::Spans | HalOp::Spotlight => matches!(target, Target::Pc | Target::Snes),
            HalOp::TestTurn | HalOp::TestValue | HalOp::TestFail => !target.is_console(),
            _ => flat,
        }
    }
}
