//! What the map view knows of the level beyond its tiles: the kinds of things
//! and their pictures, the thing being placed, and the camera to look with.

use std::collections::BTreeMap;
use std::path::Path;

use rivet_assets::{Life, Map, Picture, Thing};

use super::pane::CellEvent;
use super::state::{Guide, State};
use crate::map::{Area, Catalog, Kind, Placing, PointerButton, Spot, Sprite, Tool, is_there};
use crate::project::sources;

/// The side of the box that stands for a thing without a picture.
const MARKER: i32 = 16;

pub(super) struct Level {
    pub catalog: Catalog,
    pictures: BTreeMap<String, Picture>,
    pub placing: Placing,
    /// The thing under the pointer.
    pub hover: Option<usize>,
    /// Where the screen is that the camera tool shows.
    screen: Spot,
    /// Where in the screen the pointer holds it.
    hold: Option<Spot>,
    /// Changes when the fields must show something else than was typed.
    pub fields: u64,
}

impl Level {
    pub(super) fn new(root: &Path) -> Level {
        let mut level = Level {
            catalog: Catalog::default(),
            pictures: BTreeMap::new(),
            placing: Placing::default(),
            hover: None,
            screen: (0, 0),
            hold: None,
            fields: 1,
        };
        level.reload(root);
        level
    }

    /// Reads the program and its pictures. A picture that cannot be read is
    /// left out, and its things are shown as boxes.
    pub(super) fn reload(&mut self, root: &Path) {
        self.catalog = Catalog::read(&sources(root));
        let mut pictures = BTreeMap::new();
        for path in self.catalog.pictures().filter_map(Map::tiles_path) {
            let bytes = std::fs::read(root.join(&path)).ok();
            if let Some(picture) = bytes.and_then(|bytes| Picture::decode_png(&bytes).ok()) {
                pictures.insert(path, picture);
            }
        }
        self.pictures = pictures;
        if self.placing.next.is_none() {
            let first = self.catalog.kinds().first();
            self.placing.next = first.map(|kind| Thing::new(kind.name.as_str(), 0, 0));
        }
        self.fields += 1;
    }

    /// The picture of `thing` and which part of it is shown.
    pub(super) fn sprite(&self, thing: &Thing) -> Option<(&Picture, Sprite)> {
        let sprite = self.catalog.sprite(thing)?;
        let picture = self.pictures.get(&sprite.path)?;
        let frames = picture.width / sprite.size.0 * (picture.height / sprite.size.1);
        (sprite.frame < frames).then_some((picture, sprite))
    }

    /// What `thing` covers when it is at `place`.
    pub(super) fn covers(&self, thing: &Thing, place: Spot) -> Area {
        let (offset, size) = match self.sprite(thing) {
            Some((_, sprite)) => {
                let (width, height) = sprite.size;
                (sprite.offset, (width as i32, height as i32))
            }
            None => ((-MARKER / 2, -MARKER / 2), (MARKER, MARKER)),
        };
        Area {
            at: (place.0 + offset.0, place.1 + offset.1),
            size,
        }
    }

    /// The thing on top at `spot`.
    fn hit(&self, map: &Map, spot: Spot) -> Option<usize> {
        let at_spot = |&index: &usize| {
            let place = self.placing.place(map, index);
            place.is_some_and(|place| self.covers(&map.things[index], place).holds(spot))
        };
        (0..map.things.len()).rev().find(at_spot)
    }

    /// The screen the camera tool shows, kept inside the level.
    pub(super) fn screen(&self, map: &Map, guide: Guide) -> Area {
        let size = guide.pixels().unwrap_or(Guide::SCREEN);
        let last = |side: u16, screen: i32| {
            let level = i32::from(side) * i32::from(map.block);
            (level - screen).max(0)
        };
        Area {
            at: (
                self.screen.0.clamp(0, last(map.width, size.0)),
                self.screen.1.clamp(0, last(map.height, size.1)),
            ),
            size,
        }
    }

    /// Whether the thing at `index` is there while the camera shows `screen`.
    pub(super) fn is_there(&self, map: &Map, index: usize, screen: &Area) -> bool {
        let life = map.things.get(index).map(|thing| self.catalog.life(thing));
        let place = self.placing.place(map, index);
        life.zip(place)
            .is_some_and(|(life, place)| is_there(place, life, screen, map.margin))
    }

    /// The kind of `thing`, if the program has it.
    pub(super) fn kind_of(&self, thing: &Thing) -> Option<&Kind> {
        self.catalog.kind(&thing.spec.kind)
    }

    /// Why the program would refuse `thing`, as far as that can be told here.
    pub(super) fn problem(&self, thing: &Thing) -> Option<String> {
        let Some(kind) = self.kind_of(thing) else {
            return Some(format!("The code has no thing `{}`", thing.spec.kind));
        };
        for value in &kind.values {
            if value.usual.is_none() && thing.spec.value(&value.name).is_none() {
                return Some(format!("`{}` needs a value", value.name));
            }
        }
        for (name, value) in &thing.spec.values {
            if !kind.values.iter().any(|known| known.name == *name) {
                return Some(format!("`{}` has no value `{name}`", kind.name));
            }
            if rivet_syntax::parse_value(value).is_err() {
                return Some(format!("`{name}`: this is not a value"));
            }
        }
        None
    }
}

impl State {
    /// The thing that the fields show: the chosen one, or the next to place.
    pub(super) fn target(&self) -> Option<&Thing> {
        let map = self.editor.document.map();
        let selected = self.level.placing.selected(map);
        let chosen = selected.and_then(|index| map.things.get(index));
        chosen.or(self.level.placing.next.as_ref())
    }

    /// Changes the thing that the fields show. `field` names what is typed in.
    pub(super) fn change_target(&mut self, field: Option<&str>, change: impl FnOnce(&mut Thing)) {
        let placing = &mut self.level.placing;
        if let Some(index) = placing.selected(self.editor.document.map()) {
            placing.settle(&mut self.editor.document);
            self.editor.document.edit_thing(index, field, change);
        } else if let Some(next) = &mut placing.next {
            change(next);
        }
        self.revision += 1;
    }

    /// Chooses the thing at `index` and puts it in the middle of the view.
    pub(super) fn show_thing(&mut self, index: usize) {
        // Only chosen: what is placed next stays, as this one may be a mistake.
        self.level.placing.select(Some(index));
        let map = self.editor.document.map();
        let Some(place) = self.level.placing.place(map, index) else {
            return;
        };
        let (width, height) = self.map.view();
        let middle = self.map.camera.spot_at(width / 2, height / 2);
        self.map.scroll((place.0 - middle.0, place.1 - middle.1));
        self.touch_level();
    }

    /// Places things of the kind at `index` of the catalog from now on.
    pub(super) fn choose_kind(&mut self, index: usize) {
        if let Some(kind) = self.level.catalog.kinds().get(index) {
            let same = self
                .target()
                .is_some_and(|thing| thing.spec.kind == kind.name);
            if !same {
                self.level.placing.next = Some(Thing::new(kind.name.as_str(), 0, 0));
                self.level.placing.select(None);
                self.touch_level();
            }
        }
    }

    /// The fields and the picture show something else now.
    pub(super) fn touch_level(&mut self) {
        self.level.fields += 1;
        self.revision += 1;
    }

    /// Acts on the pointer with a tool for the level.
    pub(super) fn level_pointer(&mut self, event: CellEvent) {
        let spot = self.map.spot();
        if self.editor.tool == Tool::Camera {
            self.move_camera(event, spot);
        } else {
            self.place_things(event, spot);
        }
    }

    fn place_things(&mut self, event: CellEvent, spot: Spot) {
        let document = &mut self.editor.document;
        let hit = self.level.hit(document.map(), spot);
        let placing = &mut self.level.placing;
        match event {
            CellEvent::Press(_, PointerButton::Primary) => {
                let before = document.map().things.len();
                placing.press(document, spot, hit);
                let full = before == rivet_assets::MAX_THINGS && hit.is_none();
                self.message = full.then(|| format!("A level has at most {before} things"));
                self.touch_level();
            }
            CellEvent::Press(_, PointerButton::Secondary) => {
                match hit {
                    Some(index) => placing.pick(document.map(), index),
                    None => placing.select(None),
                }
                self.touch_level();
            }
            CellEvent::Move(_) if placing.is_dragging() => {
                placing.drag_to(document.map(), spot);
                self.revision += 1;
            }
            // The state ends every drag itself.
            CellEvent::Move(_) | CellEvent::Release | CellEvent::Leave | CellEvent::View => {}
        }
        let hovered = hit.filter(|_| event != CellEvent::Leave);
        self.level.hover = hovered;
    }

    fn move_camera(&mut self, event: CellEvent, spot: Spot) {
        let screen = self.level.screen(self.editor.document.map(), self.guide);
        match event {
            CellEvent::Press(..) => {
                let hold = if screen.holds(spot) {
                    (spot.0 - screen.at.0, spot.1 - screen.at.1)
                } else {
                    (screen.size.0 / 2, screen.size.1 / 2)
                };
                self.level.hold = Some(hold);
                self.look_at((spot.0 - hold.0, spot.1 - hold.1));
            }
            CellEvent::Move(_) => {
                if let Some(hold) = self.level.hold {
                    self.look_at((spot.0 - hold.0, spot.1 - hold.1));
                }
            }
            CellEvent::Release | CellEvent::Leave | CellEvent::View => {}
        }
    }

    fn look_at(&mut self, corner: Spot) {
        self.level.screen = corner;
        let screen = self.level.screen(self.editor.document.map(), self.guide);
        self.level.screen = screen.at;
        self.revision += 1;
    }

    /// Moves the chosen thing by cells of its grid, or the camera by 8 pixels.
    pub(super) fn nudge(&mut self, dx: i32, dy: i32) {
        match self.editor.tool {
            Tool::Things => {
                let placing = &mut self.level.placing;
                placing.nudge(&mut self.editor.document, dx, dy);
                self.touch_level();
            }
            Tool::Camera => {
                let map = self.editor.document.map();
                let (x, y) = self.level.screen(map, self.guide).at;
                self.look_at((x + 8 * dx, y + 8 * dy));
                let moved = (self.level.screen.0 - x, self.level.screen.1 - y);
                self.map.scroll(moved);
            }
            _ => {}
        }
    }

    /// Puts down what the pointer holds of the level.
    pub(super) fn finish_level_drag(&mut self) {
        self.level.hold = None;
        if self.level.placing.is_dragging() {
            self.level.placing.release(&mut self.editor.document);
            self.touch_level();
        }
    }

    /// Undoes or redoes. A thing stays chosen while it is sure to be the same.
    pub(super) fn step_back(&mut self, redo: bool) {
        self.finish_drag();
        let count = |state: &State| state.editor.document.map().things.len();
        let before = count(self);
        if redo {
            self.editor.document.redo();
        } else {
            self.editor.document.undo();
        }
        if count(self) != before {
            self.level.placing.select(None);
        }
        self.level.fields += 1;
        self.follow_document();
    }

    /// How many things there are with the camera where it is, and in all.
    pub(super) fn alive(&self) -> (usize, usize) {
        let map = self.editor.document.map();
        let screen = self.level.screen(map, self.guide);
        let all = map.things.len();
        let there = (0..all).filter(|&index| self.level.is_there(map, index, &screen));
        (there.count(), all)
    }
}

/// What a life means, for people.
pub(super) fn life_label(life: Life) -> &'static str {
    match life {
        Life::Near => "Near the camera, once",
        Life::Again => "Near the camera, comes back",
        Life::Always => "Always",
    }
}
