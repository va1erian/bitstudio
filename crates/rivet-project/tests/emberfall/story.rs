//! The way through the story, chapter by chapter, for the player of `run.rs`.

use rivet_machine::Button;

use super::bot::{self, Area, Place};
use super::run::{Run, Training};
use super::{hearthrow, night, passing};

/// Before the counter of the one who lives in a house, whichever house it is.
const fn counter(area: Area) -> Place {
    Place(area, 6, 7)
}

pub const DORA: Place = counter(Area::House(2));
const SMITH: Place = counter(Area::House(5));
const INN: Place = counter(Area::House(1));
const SALTMERE_INN: Place = counter(Area::House(8));
const SALTMERE_SHOP: Place = counter(Area::House(9));
const BRIGHT_INN: Place = counter(Area::Parlour(17));
const BRIGHT_SHOP: Place = counter(Area::Parlour(18));
const OSTER_INN: Place = counter(Area::House(26));
const OSTER_SHOP: Place = counter(Area::House(28));
const LOW_INN: Place = counter(Area::Cabin(30));
const LOW_SHOP: Place = counter(Area::Cabin(31));

const AT_HOME: Training = Training {
    ground: Some([bot::MEADOW, Place(Area::GateRoad, 34, 23)]),
    bed: bot::SHRINE,
    shop: Some(SMITH),
};
const IN_THE_CAVE: Training = Training {
    ground: Some([bot::GATE, bot::KEY]),
    bed: bot::SHRINE,
    shop: Some(SMITH),
};
const ON_THE_GLASS_ROAD: Training = Training {
    ground: Some([Place(Area::GlassRoad, 26, 9), Place(Area::GlassRoad, 4, 12)]),
    bed: BRIGHT_INN,
    shop: Some(BRIGHT_SHOP),
};
const IN_THE_MINE: Training = Training {
    ground: Some([Place(Area::Mine, 34, 22), Place(Area::Mine, 13, 33)]),
    bed: Place(Area::Mine, 12, 35),
    shop: None,
};

const AT_THE_HARBOUR: Training = Training {
    ground: None,
    bed: LOW_INN,
    shop: Some(LOW_SHOP),
};

const IN_THE_TOWER: Training = Training {
    ground: None,
    bed: Place(Area::TowerGallery, 15, 13),
    shop: None,
};

/// The harbours that can be chosen at a pier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Port {
    Emberfall,
    Frostmark,
    Brightholm,
    Oster,
    LowHarbour,
}

impl Port {
    /// Where one goes ashore.
    pub fn area(self) -> Area {
        match self {
            Port::Emberfall => Area::Landing,
            Port::Frostmark => Area::FrozenPier,
            Port::Brightholm => Area::GlassRoad,
            Port::Oster => Area::SlagRoad,
            Port::LowHarbour => Area::LowHarbour,
        }
    }
}

impl Run {
    /// From the dice to the king.
    pub fn trust(&mut self) {
        self.go_on();
        self.look_around(Area::Village, "village");
        self.until("MetCaptain", bot::CAPTAIN, Button::Up, None);
        for house in [bot::ELDER, INN, DORA, SMITH] {
            self.act(house, Button::Up);
        }
        self.until("MetElder", bot::ELDER, Button::Up, None);
        self.meet_finn();
        self.look_around_in(Area::GateRoad, "gate_road", (11, 12));
        self.act(bot::SHRINE, Button::Up);
        self.mark("1 to the mountains");
        self.until("WatchBeaten", bot::WATCH, Button::Up, Some(AT_HOME));
        self.act(bot::HERMIT, Button::Up);
        self.look_around(Area::Mountains, "mountains");
        self.until("SentryBeaten", bot::SENTRIES, Button::Up, Some(AT_HOME));
        self.look_around(Area::Mountains, "mountains");
        self.mark("1 before Marn");
        self.until("ChiefBeaten", bot::CHIEF, Button::Up, Some(AT_HOME));
        self.mark("1 Marn");
        self.until("TrustWon", bot::CAPTAIN, Button::Up, None);
        self.until("QuestGiven", bot::KING, Button::Up, None);
        self.look_around(Area::Castle, "castle");
        self.mark("1 the king");
    }

    fn meet_finn(&mut self) {
        self.visit(bot::RANGER);
        // The same button reads on, and says no.
        let answer = if self.refuses_finn {
            Button::B
        } else {
            Button::A
        };
        self.bot.tap(Button::Up);
        self.bot.tap(Button::A);
        while !self.bot.is_free() {
            self.bot.tap(answer);
        }
        let party = if self.refuses_finn { 2 } else { 3 };
        assert_eq!(self.bot.state.party, party, "Finn comes when he is asked");
    }

    /// Over the bridge and through the cave, and home with the ember.
    pub fn flame(&mut self) {
        for house in [SMITH, DORA] {
            self.act(house, Button::Up);
        }
        self.until("BanditBeaten", bot::BANDIT, Button::Right, Some(AT_HOME));
        self.look_around_in(Area::TollBridge, "toll_bridge", (24, 12));
        self.look_around_in(Area::EastRoad, "east_road", (1, 17));
        self.look_around_in(Area::OldShrine, "old_shrine", (8, 1));
        self.look_around_in(Area::Cave, "cave", (22, 38));
        self.until("ChestKey", bot::KEY, Button::Up, None);
        self.until("GateOpen", bot::GATE, Button::Up, None);
        self.look_around_in(Area::Cave, "cave", (24, 18));
        self.act(Place(Area::Cave, 30, 12), Button::Left);
        // It is warm beside the wyrm.
        self.act(Place(Area::Cave, 30, 12), Button::Up);
        self.mark("2 before the wyrm");
        self.until("WyrmBeaten", bot::WYRM, Button::Up, Some(IN_THE_CAVE));
        self.mark("2 the wyrm");
        self.until("FlameBack", bot::BRAZIER, Button::Up, None);
        self.mark("2 the flame");
    }

    /// Over the sea to Saltmere, and the boy in the dark.
    pub fn saltmere(&mut self) {
        self.look_around(Area::Village, "village");
        for house in [bot::ELDER, SMITH, DORA] {
            self.act(house, Button::Up);
        }
        self.until("HasBoat", bot::KING, Button::Up, None);
        assert_eq!(self.bot.state.party, 3, "a boat needs three");
        self.look_around_in(Area::Landing, "landing", (15, 2));
        self.timed(bot::Bot::sail_away);
        self.look_around(Area::FrozenPier, "frozen_pier");
        self.look_around_in(Area::Lake, "lake", (1, 11));
        self.look_around_in(Area::Haven, "haven", (15, 24));
        for house in [SALTMERE_INN, SALTMERE_SHOP] {
            self.act(house, Button::Up);
        }
        self.until("MetKeeper", bot::KEEPER, Button::Up, None);
        self.until("HeardOfCities", bot::JORUN, Button::Left, None);
        self.look_around(Area::Haven, "haven");
        self.look_around_in(Area::Watchtower, "watchtower", (1, 24));
        self.look_around_in(Area::Cellar, "cellar", (3, 4));
        self.act(SALTMERE_INN, Button::Up);
        self.mark("3 Saltmere");
    }

    pub fn brightholm(&mut self) {
        self.sail(Port::Brightholm);
        self.look_around(Area::GlassRoad, "glass_road");
        self.look_around_in(Area::Brightholm, "brightholm", (19, 40));
        for place in [
            counter(Area::Parlour(16)),
            counter(Area::Parlour(20)),
            BRIGHT_SHOP,
            BRIGHT_INN,
        ] {
            self.act(place, Button::Up);
        }
        self.act(Place(Area::Brightholm, 13, 41), Button::Up);
        self.climb();
        self.mark("Brightholm before the boss");
        self.until(
            "LampBeaten",
            LAMPLIGHTER,
            Button::Up,
            Some(ON_THE_GLASS_ROAD),
        );
        self.mark("Brightholm the boss");
        self.act(COAT, Button::Up);
        self.act(WEST_MIRROR, Button::Up);
        self.until("LightChosen", ORSOLA_AT_THE_LAMP, Button::Up, None);
        self.until("MapSeen", counter(Area::Parlour(19)), Button::Up, None);
        self.visit(Place(Area::Brightholm, 31, 30));
        self.mark("Brightholm");
    }

    /// Up through the house of the lamp, by its mirrors.
    fn climb(&mut self) {
        let floors: [&[(i32, i32)]; 4] = [
            &[(3, 65)],
            &[(12, 54), (4, 54)],
            &[(7, 43), (2, 39)],
            &[(3, 26), (1, 26), (1, 31), (13, 31)],
        ];
        for (floor, mirrors) in floors.into_iter().enumerate() {
            if floor == 1 {
                self.turn(12, 54);
                self.act(Place(Area::LampHouse, 6, 56), Button::Left);
                self.turn(4, 54);
                continue;
            }
            if floor == 3 {
                self.visit(Place(Area::LampHouse, 7, 41));
                self.visit(Place(Area::LampHouse, 8, 28));
                self.visit(Place(Area::LampHouse, 8, 26));
            }
            for &(x, y) in mirrors {
                self.turn(x, y);
            }
        }
        self.visit(Place(Area::LampHouse, 8, 27));
        self.visit(Place(Area::LampHouse, 8, 20));
        self.act(Place(Area::LampHouse, 5, 18), Button::Left);
    }

    /// Turns the mirror in a cell, from below.
    fn turn(&mut self, x: i32, y: i32) {
        let before = self.mirror(x, y);
        self.act(Place(Area::LampHouse, x, y + 1), Button::Up);
        // On a console a press can be too short for a long frame. Whoever sees that presses again.
        while before.is_some() && self.mirror(x, y) == before {
            println!("the mirror at ({x}, {y}) is as it was");
            self.act(Place(Area::LampHouse, x, y + 1), Button::Up);
        }
    }

    fn mirror(&self, x: i32, y: i32) -> Option<i32> {
        self.bot.hands.as_ref().map(|hands| hands.mirror(x, y))
    }

    pub fn oster(&mut self) {
        self.sail(Port::Oster);
        self.act(Place(Area::SlagRoad, 22, 9), Button::Up);
        self.look_around(Area::SlagRoad, "slag_road");
        self.look_around_in(Area::Oster, "oster", (19, 36));
        for place in [
            counter(Area::House(23)),
            OSTER_SHOP,
            Place(Area::House(29), 7, 9),
            OSTER_INN,
        ] {
            self.act(place, Button::Up);
        }
        self.until("MineSeen", counter(Area::House(24)), Button::Right, None);
        self.look_around(Area::Mine, "mine");
        self.until("ValveTurned", Place(Area::Mine, 13, 33), Button::Up, None);
        // Dinner is warm again.
        self.act(Place(Area::Mine, 12, 33), Button::Down);
        self.look_around(Area::Mine, "mine");
        self.act(Place(Area::Mine, 25, 19), Button::Right);
        self.mark("Oster before the boss");
        self.until(
            "EngineBeaten",
            Place(Area::Mine, 30, 34),
            Button::Up,
            Some(IN_THE_MINE),
        );
        self.mark("Oster the boss");
        self.timed(bot::Bot::dress_finn);
        self.until("OsterDone", counter(Area::House(23)), Button::Up, None);
        self.act(OSTER_INN, Button::Up);
        self.act(Place(Area::House(29), 7, 9), Button::Up);
        self.mark("Oster");
    }

    pub fn low_harbour(&mut self) {
        self.sail(Port::LowHarbour);
        self.act(Place(Area::LowHarbour, 22, 17), Button::Right);
        self.look_around(Area::LowHarbour, "low_harbour");
        for house in [LOW_SHOP, LOW_INN] {
            self.act(house, Button::Up);
        }
        self.visit(Place(Area::Saloon, 14, 21));
        self.act(Place(Area::Saloon, 4, 20), Button::Up);
        self.act(Place(Area::Saloon, 13, 11), Button::Up);
        self.visit(Place(Area::Saloon, 13, 7));
        self.act(Place(Area::Saloon, 25, 7), Button::Up);
        self.act(Place(Area::Saloon, 9, 5), Button::Left);
        self.until("SafeOpen", Place(Area::Saloon, 1, 4), Button::Up, None);
        self.mark("6 before the boss");
        self.until(
            "HarbourBeaten",
            Place(Area::Saloon, 7, 5),
            Button::Left,
            Some(AT_THE_HARBOUR),
        );
        self.mark("6 the boss");
        self.act(LOW_SHOP, Button::Up);
        self.until("BookRead", Place(Area::LowHarbour, 13, 4), Button::Up, None);
        self.until("NorthSeen", bot::RUDDER, Button::Left, None);
        self.mark("6 Low Harbour");
    }

    fn sail_north(&mut self) {
        self.timed(|bot| bot.sail(hearthrow::PLANK, Button::Up, Area::Hearthrow));
    }

    /// Over the sea to the tower, and to who waits at its top.
    pub fn hearthrow(&mut self) {
        for house in [LOW_SHOP, LOW_INN] {
            self.act(house, Button::Up);
        }
        self.sail_north();
        self.until("HearthSeen", bot::RUDDER, Button::Left, None);
        self.act(hearthrow::TABLE, Button::Right);
        self.act(hearthrow::TACE, Button::Down);
        self.look_around(Area::Hearthrow, "hearthrow");
        self.timed(hearthrow::cross_the_ice);
        self.look_around(Area::Tower, "tower");
        self.act(hearthrow::MIRROR, Button::Right);
        self.look_around(Area::Tower, "tower");
        self.act(hearthrow::WINCH_BELOW, Button::Up);
        self.visit(hearthrow::TO_THE_BEDS);
        self.look_around(Area::Tower, "tower");
        self.timed(hearthrow::cross_the_hall);
        self.act(Place(Area::TowerGallery, 15, 11), Button::Down);
        self.mark("7 before the boss");
        self.until(
            "VailBeaten",
            hearthrow::VAIL,
            Button::Up,
            Some(IN_THE_TOWER),
        );
        self.mark("7 the boss");
        self.visit(Place(Area::TowerGallery, 9, 3));
        self.timed(|bot| {
            bot.tap(Button::Up);
            hearthrow::give_her_the_book(bot);
            bot.wait(60);
            bot.go_on();
        });
        self.mark("7 the top");
    }

    /// The Long Night, from the pier to the brazier.
    pub fn night(&mut self) {
        self.act(night::CAPTAIN, Button::Down);
        self.mark("8 the city");
        while !self.bot.has(bot::flag("GateHeld")) {
            let (x, y) = self.bot.cell();
            self.act(Place(Area::Village, x, y), Button::Right);
        }
        self.mark("8 the siege");
        self.act(night::BEFORE_THE_KING, Button::Left);
        for place in [night::PAGE, night::GUILDS, night::TABLE] {
            self.act(place, Button::Up);
        }
        self.act(night::DOOR, Button::Up);
        self.mark("8 the door");
        for fire in [night::KILN, night::BOWL, night::ROAD_SHRINE] {
            self.act(fire, Button::Up);
        }
        self.until("Relit", night::BRAZIER, Button::Up, None);
        self.mark("8 the brazier");
    }

    /// The light goes on to everybody, up the tower, and home again to the last picture.
    pub fn gift(&mut self) {
        self.moored = Port::Emberfall;
        for (sails, place, comes) in passing::KEEPERS {
            if let Some(to) = sails {
                self.sail(to);
            }
            self.until(comes, place, Button::Up, None);
        }
        self.mark("9 six lights");
        self.sail_north();
        self.until("VailComes", passing::BEFORE_VAIL, Button::Right, None);
        self.timed(passing::up_the_tower);
        self.mark("9 the top");
        self.timed(passing::walk_to_the_end);
        self.mark("9 the end");
    }
}

const COAT: Place = Place(Area::LampHouse, 7, 9);
const WEST_MIRROR: Place = Place(Area::LampHouse, 1, 9);
const LAMPLIGHTER: Place = Place(Area::LampHouse, 8, 6);
const ORSOLA_AT_THE_LAMP: Place = Place(Area::LampHouse, 9, 13);
