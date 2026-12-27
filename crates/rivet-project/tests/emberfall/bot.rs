//! Plays Emberfall from the dice to the end, seeing only what its probe logs.

use std::collections::VecDeque;

use rivet_machine::{Button, Machine, Pad};

use super::hands::Hands;
pub use super::world::*;

/// What the probe logs in every frame, in this order.
#[derive(Clone, Debug, Default)]
pub struct State {
    view: i32,
    scripted: bool,
    pub area: Area,
    x: i32,
    y: i32,
    walking: bool,
    /// All flags, [`FLAGS`] to a number.
    flags: Vec<i32>,
    pub party: i32,
    pub weakest: i32,
    pub level: i32,
    can_rise: i32,
    /// Whether everybody has fallen.
    fallen: bool,
    /// The boat off Saltmere, in pixels.
    pub boat: (i32, i32),
    /// Where the hand points on the map of the world.
    hand: Option<Area>,
}

/// What only `player.rv` logs, after the probe.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told {
    /// How many letters there were to read.
    pub letters: i32,
    pub gold: i32,
    /// The experience that the leader has not spent.
    pub experience: i32,
    /// The leader's level: a guest does not rise.
    pub level: i32,
    /// With how many embers the next fight begins: below 0 they are owed.
    pub embers: i32,
    /// The first foe of the last fight, by its number in `Foe`.
    pub foe: i32,
    /// Tonics, then attack and defence of what each hero wears, two digits each.
    pub kit: (i32, i32),
}

/// How many numbers `player.rv` logs, and what it says at their end.
const TOLD: usize = 8;
const TOLD_ALL: i32 = -3000;

/// What the probe logs after the flags and their count.
const FIELDS: usize = 15;
const EXPLORE: i32 = 1;
const FIGHT: i32 = 2;
const STRAIT: i32 = 4;

/// How many flags the probe logs in one number.
const FLAGS: usize = 30;

/// The place of a flag in `Flag`, in `src/actions.rv`, by its name there.
pub fn flag(name: &str) -> usize {
    let place = flag_names().position(|other| other == name);
    place.unwrap_or_else(|| panic!("there is no flag {name}"))
}

/// The members of `Flag`, in their order.
pub fn flag_names() -> impl Iterator<Item = &'static str> {
    let source = include_str!("../../../../examples/emberfall/src/actions.rv");
    let list = source.split_once("enum Flag {").expect("the flags").1;
    let list = list.split_once("\n}").expect("their end").0;
    let lines = list.lines().filter(|line| !line.trim().starts_with("//"));
    let names = lines.flat_map(|line| line.split(',')).map(str::trim);
    names.filter(|name| !name.is_empty())
}

/// Rings the bell that draws the boat off Saltmere to where the way in is free.
pub fn bell(x: i32, y: i32) -> Button {
    // Around the first rocks, between the next, and past the last.
    let lane = match y {
        ..86 => 120,
        86..133 => 150,
        _ => 134,
    };
    if x > lane {
        Button::Left
    } else {
        Button::Right
    }
}

pub struct Bot {
    machine: Box<dyn Machine>,
    pub state: State,
    cells: Vec<i32>,
    width: i32,
    frames: u32,
    limit: u32,
    pub told: Told,
    /// How often it tries a boss again at once.
    pub retries: u32,
    pub fights: u32,
    /// Before whom everybody has fallen, each time.
    pub losses: Vec<i32>,
    /// On a console it gives orders, buys and uses the menu with the buttons.
    pub hands: Option<Hands>,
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
            told: Told::default(),
            retries: 0,
            fights: 0,
            losses: Vec::new(),
            hands: None,
        }
    }

    /// Switches the machine off and on; only its save memory stays.
    pub fn reset(&mut self) {
        self.machine.reset();
        self.state = State::default();
        self.cells.clear();
    }

    /// Puts a save into the machine and starts it.
    pub fn insert_save(&mut self, save: &[u8]) {
        self.machine.insert_save(save);
        self.reset();
    }

    /// The save memory, if the game has written to it since this was last asked.
    pub fn take_save(&mut self) -> Option<Vec<u8>> {
        self.machine.take_save()
    }

    pub fn has(&self, flag: usize) -> bool {
        let word = self.state.flags.get(flag / FLAGS);
        word.is_some_and(|bits| bits >> (flag % FLAGS) & 1 != 0)
    }

    fn step(&mut self, button: Option<Button>) {
        let mut pad = Pad(0);
        if let Some(button) = button {
            pad.set(button, true);
        }
        self.machine.step_unseen([pad, Pad(0)]).expect("it runs");
        self.frames += 1;
        assert!(self.frames < self.limit, "stuck in {}", self.whereabouts());
        let lines = self.machine.take_log();
        let number = |line: &String| line.parse::<i32>().expect("a number");
        let mut values: Vec<i32> = lines.iter().map(number).collect();
        if values.last() == Some(&TOLD_ALL) {
            let told = values.split_off(values.len() - 1 - TOLD);
            self.told = Told {
                letters: told[0],
                gold: told[1],
                experience: told[2],
                level: told[3],
                embers: told[4],
                foe: told[5],
                kit: (told[6], told[7]),
            };
        }
        if let Some(end) = values.iter().rposition(|v| *v == -1000) {
            self.width = values[end - 1];
            let dozens = values[..end - 1].iter();
            self.cells = dozens
                .flat_map(|v| (0..12).rev().map(move |i| v >> (i * 2) & 3))
                .collect();
        }
        if let Some(from) = values.len().checked_sub(FIELDS) {
            let (before, fields) = values.split_at(from);
            let (&words, before) = before.split_last().expect("how many flags");
            let state = read(fields, &before[before.len() - words as usize..]);
            self.fights += u32::from(state.view == FIGHT && self.state.view != FIGHT);
            if state.view == FIGHT && state.fallen && !self.state.fallen {
                self.losses.push(self.told.foe);
            }
            self.state = state;
        }
    }

    /// Where it is, and on a console also what runs there.
    fn whereabouts(&self) -> String {
        let runs = self.hands.as_ref().map(Hands::trace).unwrap_or_default();
        format!("{:?} {runs}", self.state)
    }

    pub fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            self.step(None);
        }
    }

    pub fn hold(&mut self, button: Button, frames: u32) {
        for _ in 0..frames {
            self.step(Some(button));
        }
    }

    pub fn tap(&mut self, button: Button) {
        self.hold(button, 3);
        self.wait(5);
    }

    /// Whether the player can walk now.
    pub fn is_free(&self) -> bool {
        self.state.view == EXPLORE && !self.state.scripted && !self.state.walking
    }

    /// Reads messages, says yes, and strikes the first foe. Only when everybody has fallen, and
    /// it has tried again often enough, it says no: it rests, and trains, before it tries a
    /// boss again.
    pub fn go_on(&mut self) {
        self.read_on();
        // Its hands leave the bot while they use it, so that nothing here is done in there.
        if let Some(mut hands) = self.hands.take() {
            hands.look_after_the_party(self);
            self.hands = Some(hands);
        }
    }

    fn read_on(&mut self) {
        let mut fallen = self.state.fallen;
        while !self.is_free() {
            if fallen && !self.state.fallen {
                self.retries = self.retries.saturating_sub(1);
            }
            fallen = self.state.fallen;
            if self.state.view == STRAIT {
                self.ring();
            } else if self.hands.as_ref().is_some_and(Hands::turns_a_mirror) {
                // It says nothing, and an A that outlasts it turns the mirror back.
                self.step(None);
            } else if let Some(mut hands) = self.hands.take_if(|hands| hands.is_asked()) {
                hands.answer(self);
                self.hands = Some(hands);
            } else if self.state.scripted {
                self.tap(if self.state.fallen && self.retries == 0 {
                    Button::B
                } else {
                    Button::A
                });
            } else {
                self.step(None);
            }
        }
    }

    fn ring(&mut self) {
        let (x, y) = self.state.boat;
        self.tap(bell(x, y));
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

    /// Collects what Finn gave to the miners in the infirmary, and dresses him.
    pub fn dress_finn(&mut self) {
        let infirmary = Area::House(25);
        for (x, y, towards) in [
            (4, 5, Button::Left),
            (4, 7, Button::Left),
            (9, 7, Button::Right),
            (8, 8, Button::Up),
        ] {
            self.act_at(Place(infirmary, x, y), towards);
        }
        assert!(self.has(flag("FinnDressed")), "Finn sits in his shirt");
    }

    /// Goes to a place above which somebody has to be beaten, until they are.
    pub fn fight_at(&mut self, place: Place, beaten: usize) {
        while !self.has(beaten) {
            self.train();
            self.act_at(place, Button::Up);
        }
    }

    /// Goes aboard at the pier, and to the other land.
    pub fn sail_away(&mut self) {
        self.sail(PIER, Button::Right, Area::FrozenPier);
    }

    /// Goes aboard at the pier of the other land, and home.
    pub fn sail_home(&mut self) {
        self.sail(FROZEN_PIER, Button::Right, Area::Landing);
        assert_eq!(self.state.area, Area::Landing, "the boat stays");
    }

    /// Goes aboard at a pier, and to another one.
    pub fn sail(&mut self, pier: Place, towards: Button, to: Area) {
        self.visit(pier);
        self.tap(towards);
        self.tap(Button::A);
        self.choose_on_map(to);
        self.go_on();
        // On the first voyage she stops at sea.
        if self.state.area == Area::Deck {
            self.act_at(RUDDER, Button::Left);
        }
    }

    /// Points at an area on the map of the world, as soon as it is there, and chooses it.
    fn choose_on_map(&mut self, to: Area) {
        const PATIENCE: u32 = 600;
        for _ in 0..PATIENCE {
            match self.state.hand {
                None => self.wait(1),
                Some(at) if at == to => {
                    self.tap(Button::A);
                    self.wait(120);
                    return;
                }
                Some(_) => self.tap(Button::Down),
            }
        }
        panic!("{to:?} is not on the map: {:?}", self.state);
    }

    /// Whether the screen shows nothing.
    pub fn is_dark(&mut self) -> bool {
        // The pictures of all other frames are not drawn.
        self.machine.step([Pad(0); 2]).expect("it runs");
        super::is_dark(self.machine.as_ref())
    }

    /// How long it has played.
    pub fn frames(&self) -> u32 {
        self.frames
    }

    /// The number of what the screen shows, in `enum View`.
    pub fn view(&self) -> i32 {
        self.state.view
    }

    /// The cell where the leader is.
    pub fn cell(&self) -> (i32, i32) {
        (self.state.x, self.state.y)
    }

    /// What is in a cell of this area: 0 closed, 1 open, 2 open with a script on it, 3 ice.
    pub fn ground(&self, x: i32, y: i32) -> i32 {
        if x < 0 || x >= self.width || y < 0 {
            return 0;
        }
        let at = (y * self.width + x) as usize;
        self.cells.get(at).copied().unwrap_or(0)
    }

    /// Whether nothing is between the party and a cell of this area.
    pub fn can_reach(&self, x: i32, y: i32) -> bool {
        self.way_to((x, y)).is_some()
    }

    pub fn is_at(&self, Place(area, x, y): Place) -> bool {
        let here = &self.state;
        (here.area, here.x, here.y) == (area, x, y)
    }

    /// The cell of this area that is on the way to a place.
    fn next_goal(&self, Place(area, x, y): Place) -> (i32, i32) {
        let here = self.state.area;
        if here == area {
            return (x, y);
        }
        let out = way_out(here, area);
        out.unwrap_or_else(|| panic!("no way from {here:?} to {area:?}"))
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
            self.tap(Button::Start);
            // The last line but one.
            self.tap(Button::Up);
            self.tap(Button::Up);
            self.tap(Button::A);
            // The hand is at the first who can.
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
            while !self.is_free() {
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

fn read(fields: &[i32], flags: &[i32]) -> State {
    State {
        view: fields[0],
        scripted: fields[1] != 0,
        area: Area::logged(fields[2], fields[3]),
        x: fields[4],
        y: fields[5],
        walking: fields[6] != 0,
        flags: flags.to_vec(),
        party: fields[7],
        weakest: fields[8],
        level: fields[9],
        can_rise: fields[10],
        fallen: fields[11] != 0,
        boat: (fields[12], fields[13]),
        hand: (fields[14] >= 0).then(|| Area::logged(fields[14], 0)),
    }
}
