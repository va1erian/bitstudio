//! The variables of a stopped program, and what a [`Path`] means among them.

use rivet_mir::debug::{ComponentInfo, FieldInfo, Kind, LocalInfo, LocalKind};

use super::image::Table;
use super::path::{Path, Subscript};

/// The function and line whose locals can be seen, if any.
pub(super) type Scope = Option<(usize, u32)>;

/// The value of an entity that is no entity.
pub(super) const NO_ENTITY: i32 = 0xFFFF;

/// Something a path can lead to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// One value.
    Scalar { slot: u32, kind: Kind },
    /// A field or variable that the program never uses and does not keep.
    Unused,
    /// A whole array.
    Array { base: u32, len: u32, kind: Kind },
    /// The variables called `prefix.something`, the fields of a struct.
    Group { prefix: String },
    /// Element `index` of each array of a group.
    Element { prefix: String, index: u32 },
    /// A component of an entity that has it.
    Component { entity: u16, component: usize },
    /// An entity that exists.
    Entity(u16),
    /// What a local or a field of a component is made of, by what is after the dot.
    Parts(Vec<(String, Place)>),
}

/// What is before the first dot of a name.
pub(super) fn head(name: &str) -> &str {
    name.split('.').next().unwrap_or(name)
}

/// The heads of `names`, each once.
pub(super) fn heads<'n>(names: impl Iterator<Item = &'n str>) -> Vec<&'n str> {
    let mut found = Vec::new();
    for name in names.map(head) {
        if !found.contains(&name) {
            found.push(name);
        }
    }
    found
}

/// The place called `name`, or the parts called `name.something` together.
pub(super) fn gathered(name: &str, places: impl Iterator<Item = (String, Place)>) -> Option<Place> {
    let mut parts = Vec::new();
    for (full, place) in places {
        match full.strip_prefix(name) {
            Some("") => return Some(place),
            Some(rest) => {
                parts.extend(rest.strip_prefix('.').map(|part| (part.to_owned(), place)));
            }
            None => {}
        }
    }
    (!parts.is_empty()).then_some(Place::Parts(parts))
}

/// The memory of a program, as its table explains it.
#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    pub table: &'a Table,
    pub memory: &'a [i32],
}

impl<'a> View<'a> {
    pub fn read(self, slot: u32) -> i32 {
        self.memory.get(slot as usize).copied().unwrap_or(0)
    }

    /// The number of entity slots.
    pub fn capacity(self) -> u32 {
        let store = self.table.info.entities;
        let len = store.and_then(|s| self.table.globals[s.mask.index()].len);
        len.unwrap_or(0).min(u32::from(u16::MAX))
    }

    /// The 32 component bits of a slot.
    pub fn bits(self, entity: u32) -> u32 {
        let Some(store) = self.table.info.entities else {
            return 0;
        };
        let word = |id: rivet_mir::GlobalId| {
            let place = self.table.globals[id.index()];
            let inside = place.len.is_some_and(|len| entity < len);
            inside.then(|| self.read(place.slot + entity) as u32 & 0xFFFF)
        };
        let low = word(store.mask).unwrap_or(0);
        let high = store.more.and_then(word).unwrap_or(0);
        low | high << 16
    }

    /// The entity with the value `raw`, if it exists.
    pub fn entity(self, raw: i32) -> Result<u16, String> {
        if raw == NO_ENTITY {
            return Err("there is no entity: it is `none`".into());
        }
        u16::try_from(raw)
            .ok()
            .filter(|&e| u32::from(e) < self.capacity() && self.bits(e.into()) & 1 != 0)
            .ok_or_else(|| format!("entity #{raw} does not exist"))
    }

    pub fn has(self, entity: u16, component: usize) -> bool {
        let bit = self.table.info.components[component].bit;
        self.bits(entity.into()) >> bit & 1 != 0
    }

    /// Component `component` of the entity with the value `raw`.
    fn component(self, raw: i32, component: usize) -> Result<Place, String> {
        let entity = self.entity(raw)?;
        if !self.has(entity, component) {
            let name = &self.component_info(component).name;
            return Err(format!("entity #{entity} has no `{name}`"));
        }
        Ok(Place::Component { entity, component })
    }

    pub fn component_info(self, component: usize) -> &'a ComponentInfo {
        &self.table.info.components[component]
    }

    /// The field `name` of a component of an entity that has it.
    pub fn field_named(self, entity: u16, info: &ComponentInfo, name: &str) -> Option<Place> {
        let fields = info.fields.iter();
        gathered(
            name,
            fields.map(|field| (field.name.clone(), self.field(entity, field))),
        )
    }

    /// Where an entity keeps a field.
    pub fn field(self, entity: u16, field: &FieldInfo) -> Place {
        let place = field.global.map(|id| self.table.globals[id.index()]);
        match place {
            Some(place) if place.len.is_some_and(|len| u32::from(entity) < len) => Place::Scalar {
                slot: place.slot + u32::from(entity),
                kind: field.kind,
            },
            _ => Place::Unused,
        }
    }

    /// The names that can be seen in `scope`, a later declaration hiding an
    /// earlier one of the same name.
    pub fn locals(self, scope: Scope) -> Vec<&'a LocalInfo> {
        let Some((func, line)) = scope else {
            return Vec::new();
        };
        let all = self.table.func(func).map_or(&[][..], |f| &f.locals);
        let mut seen: Vec<&LocalInfo> = Vec::new();
        for local in all {
            if (local.lines.0..=local.lines.1).contains(&line) {
                let (name, part_of) = (&local.name, head(&local.name));
                seen.retain(|other| {
                    other.name != *name && head(&other.name) != name && other.name != part_of
                });
                seen.push(local);
            }
        }
        seen
    }

    /// What the local `name` is, if `scope` has one.
    pub fn local_named(self, scope: Scope, name: &str) -> Option<Result<Place, String>> {
        let (func, _) = scope?;
        let mut parts = Vec::new();
        for local in self.locals(scope) {
            if head(&local.name) != name {
                continue;
            }
            match self.local(func, local) {
                Ok(place) => parts.push((local.name.clone(), place)),
                Err(message) => return Some(Err(message)),
            }
        }
        gathered(name, parts.into_iter()).map(Ok)
    }

    /// Where a local of `func` is. A component of an entity that has lost it is
    /// an error.
    fn local(self, func: usize, local: &LocalInfo) -> Result<Place, String> {
        match local.kind {
            LocalKind::Value(id, kind) => Ok(Place::Scalar {
                slot: self.table.local_slot(func, id.index()),
                kind,
            }),
            LocalKind::Component { entity, component } => {
                let raw = self.read(self.table.local_slot(func, entity.index()));
                self.component(raw, component.into())
            }
        }
    }

    /// The variable called `name`, or the group of those whose names begin
    /// with it.
    pub fn global(self, name: &str) -> Option<Place> {
        let info = &self.table.info;
        if let Some(global) = info.globals.iter().find(|g| g.name == name) {
            let place = self.table.globals[global.global.index()];
            let (base, kind) = (place.slot, global.kind);
            return Some(match place.len {
                Some(len) => Place::Array { base, len, kind },
                None => Place::Scalar { slot: base, kind },
            });
        }
        let prefix = format!("{name}.");
        let grouped = info.globals.iter().any(|g| g.name.starts_with(&prefix));
        grouped.then(|| Place::Group {
            prefix: name.to_owned(),
        })
    }

    /// The names directly inside the group `prefix`, in source order.
    pub fn members(self, prefix: &str) -> Vec<&'a str> {
        let globals = self.table.info.globals.iter();
        heads(globals.filter_map(|global| global.name.strip_prefix(prefix)?.strip_prefix('.')))
    }

    /// How many elements the arrays of a group have, if that is all there is in it.
    fn group_len(self, prefix: &str) -> Option<u32> {
        let is_inside = |name: &str| {
            let rest = name.strip_prefix(prefix);
            rest.is_some_and(|rest| rest.starts_with('.'))
        };
        let globals = self.table.info.globals.iter();
        let inside = globals.filter(|global| is_inside(&global.name));
        let lens = inside.map(|global| self.table.globals[global.global.index()].len);
        lens.collect::<Option<Vec<_>>>()?.into_iter().min()
    }

    /// What `name` in the group `prefix` is, and in one element of it.
    pub fn member(self, prefix: &str, name: &str, index: Option<u32>) -> Result<Place, String> {
        let full = format!("{prefix}.{name}");
        let place = self.global(&full);
        let place = place.ok_or_else(|| format!("`{prefix}` has no field `{name}`"))?;
        match (index, place) {
            (None, place) => Ok(place),
            (Some(index), Place::Array { base, len, kind }) => {
                check_index(index.into(), len)?;
                Ok(Place::Scalar {
                    slot: base + index,
                    kind,
                })
            }
            (Some(index), Place::Group { prefix }) => Ok(Place::Element { prefix, index }),
            (Some(_), _) => Err(format!("`{full}` is not an array")),
        }
    }

    /// Finds what `path` means.
    pub fn resolve(self, scope: Scope, path: &Path) -> Result<Place, String> {
        match path {
            Path::Name(name) => self.resolve_name(scope, name),
            Path::Slot(slot) => self.entity((*slot).into()).map(Place::Entity),
            Path::Field(base, name) => {
                let place = self.resolve(scope, base)?;
                self.resolve_field(base, &place, name)
            }
            Path::Index(base, index) => {
                let place = self.resolve(scope, base)?;
                self.resolve_index(scope, base, &place, index)
            }
        }
    }

    fn resolve_name(self, scope: Scope, name: &str) -> Result<Place, String> {
        if let Some(place) = self.local_named(scope, name) {
            return place;
        }
        self.global(name)
            .ok_or_else(|| format!("there is no `{name}` here"))
    }

    fn resolve_field(self, base: &Path, place: &Place, name: &str) -> Result<Place, String> {
        match place {
            Place::Group { prefix } => self.member(prefix, name, None),
            Place::Element { prefix, index } => self.member(prefix, name, Some(*index)),
            Place::Component { entity, component } => {
                let info = self.component_info(*component);
                let field = self.field_named(*entity, info, name);
                field.ok_or_else(|| format!("`{}` has no field `{name}`", info.name))
            }
            Place::Parts(parts) => {
                let part = gathered(name, parts.iter().cloned());
                part.ok_or_else(|| format!("`{base}` has no field `{name}`"))
            }
            Place::Entity(_)
            | Place::Scalar {
                kind: Kind::Entity, ..
            } => Err(format!(
                "`{base}` is an entity; write `{base}[Component].{name}`"
            )),
            _ => Err(format!("`{base}` has no fields")),
        }
    }

    fn resolve_index(
        self,
        scope: Scope,
        base: &Path,
        place: &Place,
        index: &Subscript,
    ) -> Result<Place, String> {
        match place {
            Place::Entity(entity) => self.resolve_component((*entity).into(), index),
            Place::Scalar {
                slot,
                kind: Kind::Entity,
            } => self.resolve_component(self.read(*slot), index),
            Place::Array { base, len, kind } => {
                let index = check_index(self.number(scope, index)?, *len)?;
                Ok(Place::Scalar {
                    slot: base + index,
                    kind: *kind,
                })
            }
            Place::Group { prefix } => {
                let index = self.number(scope, index)?;
                let len = self.group_len(prefix);
                let len = len.ok_or_else(|| format!("`{prefix}` is not an array"))?;
                Ok(Place::Element {
                    prefix: prefix.clone(),
                    index: check_index(index, len)?,
                })
            }
            _ => Err(format!("`{base}` is not an array")),
        }
    }

    fn resolve_component(self, entity: i32, index: &Subscript) -> Result<Place, String> {
        let Subscript::Path(Path::Name(name)) = index else {
            return Err("an entity is indexed by a component's name".into());
        };
        let mut components = self.table.info.components.iter();
        let component = components.position(|c| &c.name == name);
        let component = component.ok_or_else(|| format!("there is no component `{name}`"))?;
        self.component(entity, component)
    }

    /// The number an index stands for.
    fn number(self, scope: Scope, index: &Subscript) -> Result<i64, String> {
        let path = match index {
            Subscript::Number(number) => return Ok(*number),
            Subscript::Path(path) => path,
        };
        match self.resolve(scope, path)? {
            Place::Scalar {
                slot,
                kind: Kind::Int | Kind::Enum(_),
            } => Ok(self.read(slot).into()),
            _ => Err(format!("`{path}` is not a whole number")),
        }
    }
}

fn check_index(index: i64, len: u32) -> Result<u32, String> {
    u32::try_from(index)
        .ok()
        .filter(|&i| i < len)
        .ok_or_else(|| format!("index {index} is out of range ({len} elements)"))
}
