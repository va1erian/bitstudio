//! The rooms in video memory for frames that are sent when they are drawn. The PC has
//! no need to save memory; it does this to report what a console could not show.

use rivet_mir::assets::Assets;

use crate::image::TILE_BYTES;

/// A place for one frame.
#[derive(Clone, Copy, Default)]
struct Room {
    /// The first tile of the frame it holds, in `Assets::streamed`.
    holds: Option<u16>,
    /// Whether that is drawn in this frame.
    used: bool,
}

/// The rooms of an image.
struct Set {
    image: usize,
    /// Whether the stage has them.
    there: bool,
    rooms: Vec<Room>,
}

/// The rooms of all images that have some, as `Assets::streams`.
pub(super) struct Rooms(Vec<Set>);

impl Rooms {
    pub fn new(assets: &Assets) -> Rooms {
        let sets = assets.streams.iter().map(|stream| {
            let image = usize::from(stream.image);
            Set {
                image,
                there: false,
                rooms: vec![Room::default(); assets.sprites[image].frames.len()],
            }
        });
        Rooms(sets.collect())
    }

    /// Empties the rooms that stage `number` does not have. The others stay where they
    /// are.
    pub fn load_stage(&mut self, assets: &Assets, number: usize) {
        for (set, stream) in self.0.iter_mut().zip(&assets.streams) {
            set.there = stream.stages >> number & 1 == 1;
            if !set.there {
                set.rooms.fill(Room::default());
            }
        }
    }

    /// Where `image` is among the images with rooms, if it is.
    pub fn of(&self, image: usize) -> Option<usize> {
        self.0.iter().position(|set| set.image == image)
    }

    /// Finds the room of the frame at `source` or gives it one, for the image at `at`.
    /// None if the stage does not have the image.
    pub fn show(
        &mut self,
        at: usize,
        source: u16,
        assets: &Assets,
        tiles: &mut [u8],
    ) -> Result<Option<usize>, String> {
        let Set {
            image,
            there,
            rooms,
        } = &mut self.0[at];
        if !*there {
            return Ok(None);
        }
        let held = rooms.iter().position(|room| room.holds == Some(source));
        let found = held.or_else(|| rooms.iter().position(|room| !room.used));
        let count = rooms.len();
        let number = found.ok_or_else(|| {
            format!(
                "`{}` has room for {count} different frames at once, as its `image` says, and \
                 the screen shows more",
                assets.streams[at].name
            )
        })?;
        if held.is_none() {
            let sprite = &assets.sprites[*image];
            let bytes = sprite.tiles() * TILE_BYTES;
            let to = usize::from(sprite.frames[number][0].tile) * TILE_BYTES;
            let from = usize::from(source) * TILE_BYTES;
            tiles[to..][..bytes].copy_from_slice(&assets.streamed[from..][..bytes]);
        }
        rooms[number] = Room {
            holds: Some(source),
            used: true,
        };
        Ok(Some(number))
    }

    /// From here on another frame is drawn.
    pub fn end_frame(&mut self) {
        let rooms = self.0.iter_mut().flat_map(|set| &mut set.rooms);
        rooms.for_each(|room| room.used = false);
    }
}
