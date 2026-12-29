//! Stages: meshes and textures that are on the disc until `runtime/cd.s` brings them.
//!
//! All stages take the same part of the memory in turns, which is as large as the largest
//! of them needs. It begins with the tables that say where the meshes and textures are, so
//! that each stage brings its own. A mesh that is not there is one without faces.

use std::collections::HashMap;

use rivet_mips::{Error, Item, Part, Processor, Section, Value};
use rivet_mir::space::{Mesh, Space};

use crate::mesh;
use crate::sector::{DATA, position};
use crate::vram::{Picture, VideoMemory};
use crate::{BuildError, disc, moving};

/// The label of the mesh without faces.
const NOTHING: &str = "mesh_none";

/// The bytes of an address.
const ADDRESS: u32 = 4;

/// The bytes of what is known about a texture in [`VideoMemory::rectangles`].
const RECTANGLE: u32 = 8;

/// What a runtime without stages has in place of `runtime/cd.s`.
pub const NONE: &str = "start_stages:\nhal_stage:\n    jr ra\n";

/// Where the pictures of a program are, always and in each stage.
pub struct Stages<'a> {
    space: &'a Space,
    /// Which meshes are there in every stage.
    always: Vec<bool>,
    /// What is there without any.
    pub video: VideoMemory,
    stages: Vec<Stage>,
}

/// One of them.
struct Stage {
    /// Which meshes are there.
    there: Vec<bool>,
    video: VideoMemory,
    /// How much of the disc it has for the drawing chip and for the memory.
    sectors: [u32; 2],
}

impl<'a> Stages<'a> {
    /// Those of `space`. The first of the pictures has the letters, the others are its
    /// textures.
    ///
    /// # Errors
    ///
    /// When the textures of one do not fit in the video memory.
    pub fn new(space: &'a Space, pictures: &[Picture<'_>]) -> Result<Stages<'a>, BuildError> {
        let shown = |meshes: &[bool]| [vec![true], space.textures_there(meshes)].concat();
        let always = space.always_there();
        let there = (0..space.stages.len()).map(|n| space.there_in(n));
        let there: Vec<_> = there.map(|meshes| (shown(&meshes), meshes)).collect();
        let video = VideoMemory::new(pictures, &shown(&always))?;
        let mut all = Stages {
            space,
            always,
            video,
            stages: Vec::new(),
        };
        for (number, (shown, there)) in (1..).zip(there) {
            let video = all.video.with(pictures, &shown);
            let video = video.map_err(|e| BuildError::Invalid(format!("stage {number}: {e}")))?;
            let mut stage = Stage {
                there,
                sectors: [sectors(video.words.len()), 0],
                video,
            };
            // All of it is words.
            let items = all.shapes(&stage).into_iter();
            stage.sectors[1] = sectors(items.filter(|i| matches!(i, Item::Word(_))).count());
            all.stages.push(stage);
        }
        Ok(all)
    }

    /// Whether there are none, so that a program needs no disc.
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    /// The bytes of video memory that the pictures take in the stage with the most.
    pub fn most_video(&self) -> u32 {
        let stages = self.stages.iter().map(|stage| stage.video.used);
        stages.max().unwrap_or(self.video.used)
    }

    /// What is in the program itself, from the label `shapes` on.
    pub fn items(&self) -> Vec<Item> {
        let mut items = vec![Item::Label("shapes".into())];
        if self.is_empty() {
            items.push(Item::Label("meshes".into()));
            items.extend(mesh::table(&self.always, NOTHING));
            items.extend(self.meshes(&self.always, &self.video));
            items.extend(self.video.rectangles());
            items.extend(moving::table(self.space, &self.video));
            return items;
        }
        items.push(Item::Label(NOTHING.into()));
        items.extend(mesh::items(0, &Mesh::default(), &[]));
        items.extend(self.meshes(&self.always, &self.video));
        items.push(Item::Label("stages".into()));
        let mut at = disc::STAGES;
        for stage in &self.stages {
            let [minute, second, frame] = position(at);
            let place = u32::from_le_bytes([minute, second, frame, 0]);
            let [pictures, shapes] = stage.sectors;
            items.extend([place, pictures, shapes].map(mesh::word));
            at += pictures + shapes;
        }
        let tables = ADDRESS * self.space.meshes.len() as u32;
        let pictures = RECTANGLE * self.space.textures.len() as u32;
        items.extend([
            Item::Section(Section::Bss),
            Item::Label("meshes".into()),
            Item::Space(tables),
            Item::Label("pictures".into()),
            Item::Space(pictures),
            Item::Label("moving".into()),
            Item::Space(self.bytes() - tables - pictures),
            Item::Section(Section::Text),
        ]);
        items
    }

    /// The bytes that they take in the memory.
    pub fn bytes(&self) -> u32 {
        let sectors = self.stages.iter().map(|stage| stage.sectors[1]);
        sectors.max().unwrap_or(0) * DATA as u32
    }

    /// What is on the disc: for each, what the drawing chip is sent, and then what goes to
    /// the memory. `symbols` are those of the program.
    ///
    /// # Errors
    ///
    /// When something is not in the program.
    pub fn file(&self, symbols: &HashMap<String, u32>) -> Result<Vec<u8>, Error> {
        let mut file = Vec::new();
        for stage in &self.stages {
            let words = stage.video.words.iter();
            file.extend(words.flat_map(|word| word.to_le_bytes()));
            // For the chip, 0 is a command that does nothing.
            fill(&mut file);
            let known = |item| resolved(item, symbols);
            let items = self.shapes(stage).into_iter().map(known);
            let linked = rivet_mips::link(items.collect(), symbols["meshes"], Processor::R3000)?;
            file.extend(linked.bytes);
            fill(&mut file);
        }
        Ok(file)
    }

    /// The part of the memory while a stage is there.
    fn shapes(&self, stage: &Stage) -> Vec<Item> {
        let both = stage.there.iter().zip(&self.always);
        let own: Vec<bool> = both.map(|(there, always)| *there && !always).collect();
        let mut items = mesh::table(&stage.there, NOTHING);
        items.extend(stage.video.rectangles());
        items.extend(moving::table(self.space, &stage.video));
        items.extend(self.meshes(&own, &stage.video));
        items
    }

    /// The meshes that are `wanted`, with textures where they are in `video`.
    fn meshes(&self, wanted: &[bool], video: &VideoMemory) -> Vec<Item> {
        let meshes = self.space.meshes.iter().enumerate().zip(wanted);
        let meshes = meshes.filter(|(_, wanted)| **wanted);
        let items = meshes.flat_map(|((number, mesh), _)| {
            let label = Item::Label(mesh::label(number));
            [label]
                .into_iter()
                .chain(mesh::items(number, mesh, &video.places[1..]))
        });
        items.collect()
    }
}

/// The sectors that so many words take.
fn sectors(words: usize) -> u32 {
    (words * 4).div_ceil(DATA) as u32
}

/// Fills the last sector up.
fn fill(file: &mut Vec<u8>) {
    file.resize(file.len().next_multiple_of(DATA), 0);
}

/// An item with the address of what is in the program in place of its name.
fn resolved(item: Item, symbols: &HashMap<String, u32>) -> Item {
    match &item {
        Item::Word(Value::Symbol(name, add, Part::Whole)) => match symbols.get(name) {
            Some(address) => mesh::word(address.wrapping_add_signed(*add)),
            None => item,
        },
        _ => item,
    }
}
