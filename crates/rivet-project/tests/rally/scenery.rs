//! The edges of the screen, where scenery that is drawn too late would show.

use super::*;
use rivet_assets::Picture;

/// The size of the PC's picture.
const WIDE: usize = 320;
const HIGH: usize = 224;

/// The tiles of the scenery, and which of them is in each cell of the world.
struct World {
    land: Picture,
    cells: Vec<Vec<usize>>,
}

impl World {
    fn read() -> World {
        let gfx = std::fs::read(Path::new(GAME).join("gfx/land.png")).expect("the tiles");
        let map = std::fs::read_to_string(Path::new(GAME).join("maps/world.map")).expect("a map");
        // Without the comments, the size, and the cars below the rows.
        let rows = map
            .lines()
            .filter(|line| line.starts_with(|c: char| c.is_ascii_digit()));
        let numbers = |row: &str| row.split(' ').map(|n| n.parse().expect("a tile")).collect();
        World {
            land: Picture::decode_png(&gfx).expect("a picture"),
            cells: rows.map(numbers).collect(),
        }
    }

    /// The colour of a pixel: that of the top, or of the ground where there is none.
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let cell = self.cells[y / 8][x / 8];
        let (wide, high) = (self.land.width as usize, self.land.height as usize);
        let (column, row) = (cell % (wide / 8), cell / (wide / 8));
        let ground = (row * 8 + y % 8) * wide + column * 8 + x % 8;
        let top = self.land.pixels[ground + high / 2 * wide];
        if top[3] > 0 {
            top
        } else {
            self.land.pixels[ground]
        }
    }
}

/// Compares the edges of the screen with the world, while the camera moves as `lead`
/// does. There scenery that is drawn too late would show.
fn scenery_is_there_in_time(name: &str, lead: &str) {
    let spy = "system spy if mode == Mode::Race {
        for (pos: mut Pos) { pos.y = 300.0; }
        log(view.x as i32 * 1024 + view.y as i32);
    }";
    let world = World::read();
    let copy = with_spy(name, &format!("{spy}\n{lead}"));
    // Only the playfields are compared.
    for (file, name) in [
        ("dust.rv", "drift_away"),
        ("air.rv", "fly"),
        ("sparks.rv", "show_sparks"),
        ("moods.rv", "show_moods"),
        ("lying.rv", "lie_there"),
        ("codriver.rv", "read_out"),
    ] {
        let system = format!("system {name} if mode == Mode::Race");
        replace(
            &copy,
            file,
            &system,
            &format!("system {name} if false && mode == Mode::Race"),
        );
    }
    replace(&copy, "lying.rv", "lies[i] = true;", "");
    replace(&copy, "cars.rv", "    follow();", "    lead();");
    let mut machine = start(&copy, Target::Pc);
    let mut seen = 0;
    while seen < STARTING + LAP {
        step(&mut *machine, Pad(0));
        let Some(&view) = logged(&mut *machine).first() else {
            continue;
        };
        seen += 1;
        let (left, top) = (
            view as usize / 1024 + 1024 - WIDE / 2,
            view as usize % 1024 + 1024 - HIGH / 2,
        );
        for (i, pixel) in pixels(machine.picture()).enumerate() {
            let (x, y) = (i % WIDE, i / WIDE);
            if !(8..WIDE - 8).contains(&x) || !(8..HIGH - 8).contains(&y) {
                let wanted = world.at((left + x) % 1024, (top + y) % 1024);
                assert!(alike(pixel, &wanted), "frame {seen} at {x}, {y}");
            }
        }
    }
}

#[test]
fn the_scenery_is_there_before_it_is_seen() {
    let car = "fn lead() { follow(); }";
    scenery_is_there_in_time("rally-view", car);
}

/// 3.5 pixels a frame over the ground, in each of 32 directions in turn. It begins where
/// the player's car stands.
#[test]
fn the_scenery_is_there_for_the_fastest_camera() {
    let around = "let mut far_x: i32 = 0;
    let mut far_y: i32 = 0;
    fn lead() {
        let heading = (frames / 64 * 8) as u8;
        // In 1/256 of a pixel; up and down are a quarter shorter on the screen.
        far_x += east(heading) as i32 * 14;
        far_y += south(heading) as i32 * 21 / 2;
        look_at((far_x >> 8) as i16 + 406 & 1023, (far_y >> 8) as i16 + 822 & 1023);
    }";
    scenery_is_there_in_time("rally-camera", around);
}
