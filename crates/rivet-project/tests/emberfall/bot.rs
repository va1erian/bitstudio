//! Plays Emberfall from the dice to the end, seeing only what its probe logs.

use std::collections::VecDeque;

use rivet_machine::{Button, Machine, Pad};

/// What the probe logs in every frame, in this order.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    view: i32,
    scripted: bool,
    area: i32,
    house: i32,
    x: i32,
    y: i32,
    walking: bool,
    flags: i32,
    pub party: i32,
    pub weakest: i32,
    pub level: i32,
    can_rise: i32,
}

const FIELDS: usize = 12;
const EXPLORE: i32 = 1;
const WORLD: i32 = 0;
const VILLAGE: i32 = 1;
const HOUSE: i32 = 2;
const CAVE: i32 = 3;

pub const MET_ELDER: i32 = 1 << 0;
pub const BANDIT_BEATEN: i32 = 1 << 2;
pub const GATE_OPEN: i32 = 1 << 3;
pub const WYRM_BEATEN: i32 = 1 << 4;
pub const FLAME_BACK: i32 = 1 << 5;
pub const CHEST_KEY: i32 = 1 << 9;

/// A cell to stand on, in an area; for houses with the number of the house.
#[derive(Clone, Copy, Debug)]
pub struct Place(pub i32, pub i32, pub i32, pub i32);

pub const ELDER: Place = Place(HOUSE, 0, 6, 7);
pub const RANGER: Place = Place(HOUSE, 3, 7, 9);
pub const SHRINE: Place = Place(WORLD, 0, 20, 9);
pub const MEADOW: Place = Place(WORLD, 0, 24, 17);
pub const BANDIT: Place = Place(WORLD, 0, 28, 20);
pub const KEY: Place = Place(CAVE, 0, 5, 6);
pub const GATE: Place = Place(CAVE, 0, 21, 10);
pub const WYRM: Place = Place(CAVE, 0, 21, 7);
pub const BRAZIER: Place = Place(VILLAGE, 0, 13, 10);

const DOORS: [(i32, i32); 4] = [(5, 6), (23, 6), (10, 18), (23, 18)];

pub struct Bot {
    machine: Box<dyn Machine>,
    pub state: State,
    cells: Vec<i32>,
    width: i32,
    pub frames: u32,
    limit: u32,
}

impl Bot {
    pub fn new(machine: Box<dyn Machine>, limit: u32) -> Self {
        Self {
            machine,
            state: State::default(),
            cells: Vec::new(),
            width: 1,
            frames: 0,
            limit,
        }
    }

    pub fn has(&self, flag: i32) -> bool {
        self.state.flags & flag != 0
    }

    fn step(&mut self, button: Option<Button>) {
        let mut pad = Pad(0);
        if let Some(button) = button {
            pad.set(button, true);
        }
        self.machine.step([pad, Pad(0)]).expect("it runs");
        self.machine.take_audio(&mut Vec::new());
        self.frames += 1;
        assert!(self.frames < self.limit, "stuck in {:?}", self.state);
        let lines = self.machine.take_log();
        let number = |line: &String| line.parse::<i32>().expect("a number");
        let values: Vec<i32> = lines.iter().map(number).collect();
        if let Some(end) = values.iter().rposition(|v| *v == -1000) {
            self.width = values[end - 1];
            let fours = values[..end - 1].iter();
            self.cells = fours
                .flat_map(|v| [v >> 6, v >> 4 & 3, v >> 2 & 3, v & 3])
                .collect();
        }
        if let Some(from) = values.len().checked_sub(FIELDS) {
            self.state = read(&values[from..]);
        }
    }

    fn tap(&mut self, button: Button) {
        for _ in 0..3 {
            self.step(Some(button));
        }
        for _ in 0..5 {
            self.step(None);
        }
    }

    /// Whether the player can walk now.
    fn free(&self) -> bool {
        self.state.view == EXPLORE && !self.state.scripted && !self.state.walking
    }

    /// Reads messages, says yes, and strikes the first foe.
    pub fn go_on(&mut self) {
        while !self.free() {
            if self.state.scripted {
                self.tap(Button::A);
            } else {
                self.step(None);
            }
        }
    }

    /// Walks to a place, through doors and fights. Says whether it is there.
    pub fn visit(&mut self, place: Place) {
        self.go_on();
        while !self.is_at(place) {
            let goal = self.next_goal(place);
            let button = self.way_to(goal);
            assert!(button.is_some(), "no way to {goal:?} from {:?}", self.state);
            self.step(button);
            self.go_on();
        }
    }

    /// Visits a place and acts there, upwards unless it is the bandit.
    pub fn act_at(&mut self, place: Place, towards: Button) {
        self.visit(place);
        self.tap(towards);
        self.go_on();
        if self.is_at(place) {
            self.tap(Button::A);
            self.go_on();
        }
    }

    /// Whether nothing is between the party and a cell of this area.
    pub fn can_reach(&self, x: i32, y: i32) -> bool {
        self.way_to((x, y)).is_some()
    }

    fn is_at(&self, Place(area, house, x, y): Place) -> bool {
        let here = &self.state;
        (here.area, here.x, here.y) == (area, x, y) && (area != HOUSE || here.house == house)
    }

    /// The cell of this area that is on the way to a place.
    fn next_goal(&self, Place(area, house, x, y): Place) -> (i32, i32) {
        let here = &self.state;
        match (here.area, area) {
            (HOUSE, HOUSE) if here.house == house => (x, y),
            (HOUSE, _) => (6, 11),
            (VILLAGE, HOUSE) => DOORS[house as usize],
            (from, to) if from == to => (x, y),
            (VILLAGE, _) => (15, 23),
            (CAVE, _) => (18, 22),
            (_, CAVE) => (52, 11),
            _ => (14, 24),
        }
    }

    /// The first step of a shortest way that touches no other script.
    fn way_to(&self, goal: (i32, i32)) -> Option<Button> {
        let steps = [
            (0, 1, Button::Up),
            (0, -1, Button::Down),
            (1, 0, Button::Left),
            (-1, 0, Button::Right),
        ];
        let mut seen = vec![false; self.cells.len()];
        let mut next = VecDeque::from([goal]);
        // From the goal back, so the step that finds the leader is the first.
        while let Some((x, y)) = next.pop_front() {
            for (dx, dy, button) in steps {
                let (x, y) = (x + dx, y + dy);
                if (x, y) == (self.state.x, self.state.y) {
                    return Some(button);
                }
                let at = (y * self.width + x) as usize;
                let inside = x >= 0 && x < self.width && y >= 0 && at < self.cells.len();
                if inside && self.cells[at] == 1 && !seen[at] {
                    seen[at] = true;
                    next.push_back((x, y));
                }
            }
        }
        None
    }

    /// Spends experience in the menu, one level at a time.
    pub fn train(&mut self) {
        while self.state.can_rise >= 0 {
            let who = self.state.can_rise;
            self.tap(Button::Start);
            self.tap(Button::Up);
            self.tap(Button::A);
            for _ in 0..who {
                self.tap(Button::Down);
            }
            self.tap(Button::A);
            for _ in 0..12 {
                self.tap(Button::Left);
            }
            // Might, and body every other time.
            if self.state.level % 2 == 0 {
                self.tap(Button::Down);
                self.tap(Button::Down);
            }
            self.tap(Button::A);
            while !self.free() {
                self.tap(Button::B);
            }
        }
    }

    /// Fights in the meadow by the shrine until everyone has a level.
    pub fn grind(&mut self, level: i32) {
        while self.state.level < level {
            self.visit(MEADOW);
            self.visit(SHRINE);
            if self.state.weakest < 60 {
                self.act_at(SHRINE, Button::Up);
            }
            self.train();
        }
        self.act_at(SHRINE, Button::Up);
    }
}

fn read(values: &[i32]) -> State {
    State {
        view: values[0],
        scripted: values[1] != 0,
        area: values[2],
        house: values[3],
        x: values[4],
        y: values[5],
        walking: values[6] != 0,
        flags: values[7],
        party: values[8],
        weakest: values[9],
        level: values[10],
        can_rise: values[11],
    }
}
