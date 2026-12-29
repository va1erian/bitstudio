//! Stages: meshes and textures that are in the cartridge until `runtime/stages.s` brings them.
//!
//! All stages take the same part of the memory in turns, which is as large as the largest
//! of them needs. It begins with the tables that say where the meshes and textures are, so
//! that each stage brings its own. A mesh that is not there is one without batches.

use std::collections::HashMap;

use rivet_mips::{Error, Item, Part, Processor, Section, Value};
use rivet_mir::space::Space;

use crate::mesh::Meshes;
use crate::{moving, texture};

/// What a runtime without stages has in place of `runtime/stages.s`.
pub const NONE: &str = "start_stages:\nhal_stage:\n    jr ra\n";

/// The label behind the program, where the first of them comes in the cartridge.
const BEHIND: &str = "program_end";
/// The label of what they take turns in.
const ROOM: &str = "pictures";

/// Where the meshes and textures of a program are, always and in each stage.
pub struct Stages<'a> {
    space: &'a Space,
    meshes: Meshes<'a>,
    always: There,
    stages: Vec<Stage>,
}

/// Which meshes and textures are there.
struct There {
    meshes: Vec<bool>,
    textures: Vec<bool>,
}

struct Stage {
    items: Vec<Item>,
    bytes: u32,
}

impl There {
    fn new(space: &Space, meshes: Vec<bool>) -> There {
        There {
            textures: space.textures_there(&meshes),
            meshes,
        }
    }

    /// Without those that are in `others`.
    fn but(&self, others: &There) -> There {
        let but = |own: &[bool], others: &[bool]| {
            own.iter()
                .zip(others)
                .map(|(own, other)| *own && !other)
                .collect()
        };
        There {
            meshes: but(&self.meshes, &others.meshes),
            textures: but(&self.textures, &others.textures),
        }
    }
}

impl<'a> Stages<'a> {
    pub fn new(space: &'a Space) -> Stages<'a> {
        let mut all = Stages {
            space,
            meshes: Meshes::new(&space.meshes, &space.textures),
            always: There::new(space, space.always_there()),
            stages: Vec::new(),
        };
        let stages = (0..space.stages.len()).map(|number| {
            let there = There::new(space, space.there_in(number));
            let mut items = all.tables(&there);
            items.extend(all.data(&there.but(&all.always)));
            items.push(Item::Align(8));
            Stage {
                bytes: bytes(&items),
                items,
            }
        });
        all.stages = stages.collect();
        all
    }

    /// Whether there are none, so that all is in the program.
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    /// The bytes of the largest.
    pub fn most(&self) -> u32 {
        self.stages
            .iter()
            .map(|stage| stage.bytes)
            .max()
            .unwrap_or(0)
    }

    /// What is in the program itself: what is always there.
    pub fn always(&self) -> Vec<Item> {
        let mut items = match self.is_empty() {
            true => self.tables(&self.always),
            false => Vec::new(),
        };
        items.extend(self.data(&self.always));
        items
    }

    /// The room for them, and the table `stages` for a program that is at `base` in the memory
    /// and at `at` in the address space of the cartridge. It has to be the last there is.
    pub fn items(&self, base: u32, at: u32) -> Vec<Item> {
        if self.is_empty() {
            return Vec::new();
        }
        let mut items = vec![
            Item::Section(Section::Data),
            Item::Align(4),
            Item::Label("stages".into()),
        ];
        let mut from = at.wrapping_sub(base);
        for stage in &self.stages {
            items.push(Item::Word(Value::Symbol(
                BEHIND.into(),
                from as i32,
                Part::Whole,
            )));
            items.push(Item::Word(Value::Number(stage.bytes as i32)));
            from = from.wrapping_add(stage.bytes);
        }
        items.extend([Item::Align(8), Item::Label(BEHIND.into())]);
        items.extend([Item::Section(Section::Bss), Item::Align(16)]);
        let sizes = [
            texture::LINE_BYTES * self.space.textures.len() as u32,
            Meshes::LINE_BYTES * self.space.meshes.len() as u32,
        ];
        for (label, bytes) in [ROOM, "meshes"].into_iter().zip(sizes) {
            items.extend([Item::Label(label.into()), Item::Space(bytes)]);
        }
        items.push(Item::Label("moving".into()));
        items.push(Item::Space(self.most() - sizes.iter().sum::<u32>()));
        items
    }

    /// What comes behind the program in the cartridge. `symbols` are those of the program.
    ///
    /// # Errors
    ///
    /// When something is not in the program.
    pub fn file(&self, symbols: &HashMap<String, u32>) -> Result<Vec<u8>, Error> {
        let mut file = Vec::new();
        for stage in &self.stages {
            let own: Vec<&String> = stage.items.iter().filter_map(label).collect();
            let known = |item: &Item| match item {
                Item::Word(Value::Symbol(name, add, Part::Whole)) if !own.contains(&name) => {
                    let place = symbols.get(name).map(|at| at.wrapping_add_signed(*add));
                    place.map_or(item.clone(), |at| Item::Word(Value::Number(at as i32)))
                }
                item => item.clone(),
            };
            let items = stage.items.iter().map(known).collect();
            let linked = rivet_mips::link(items, symbols[ROOM], Processor::Vr4300)?;
            file.extend(linked.bytes);
        }
        Ok(file)
    }

    /// Where everything is that is there, with nothing in place of the rest.
    fn tables(&self, there: &There) -> Vec<Item> {
        let mut items = texture::table(&self.space.textures, &there.textures);
        items.extend(self.meshes.table(&there.meshes));
        items.extend(moving::table(
            self.space,
            &there.textures,
            &self.meshes.loads(&there.meshes),
        ));
        items
    }

    fn data(&self, there: &There) -> Vec<Item> {
        let mut items = texture::items(self.space, &there.textures);
        items.extend(moving::frames(self.space, &there.textures));
        items.extend(self.meshes.items(&there.meshes));
        items
    }
}

fn label(item: &Item) -> Option<&String> {
    match item {
        Item::Label(name) => Some(name),
        _ => None,
    }
}

/// The bytes of data that begins at a multiple of what it is aligned to.
fn bytes(items: &[Item]) -> u32 {
    items.iter().fold(0, |at, item| match item {
        Item::Word(_) => at + 4,
        Item::Bytes(bytes) => at + bytes.len() as u32,
        Item::Align(to) => at.next_multiple_of(*to),
        _ => at,
    })
}
