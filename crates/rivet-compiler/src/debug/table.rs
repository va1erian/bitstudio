//! Puts the table together from the declarations and the functions' records.

use rivet_mir::debug::{
    AssetKind, ComponentInfo, DebugInfo, EntityStore, EnumNames, FieldInfo, GlobalInfo, Kind,
    SystemInfo,
};
use rivet_mir::{FuncId, GlobalId};
use rivet_syntax::ast::{File, Item};

use super::Recorded;
use crate::collect;
use crate::context::{Context, Script, Symbol};
use crate::parts::Parts;
use crate::prune::Renumbering;
use crate::types::Type;

/// How the debugger shows a value of type `ty`, or each part of it.
pub fn kind(ty: Type) -> Kind {
    match ty {
        Type::Bool => Kind::Bool,
        Type::U8 | Type::U16 | Type::I16 | Type::I32 => Kind::Int,
        // There is never a value to show.
        Type::Unit | Type::Never => Kind::Int,
        Type::Fix | Type::Vec => Kind::Fix,
        Type::Entity => Kind::Entity,
        Type::Enum(id) => Kind::Enum(id),
        Type::Script => Kind::Script,
        Type::Tile => Kind::Asset(AssetKind::Tile),
        Type::Sheet => Kind::Asset(AssetKind::Tiles),
        Type::Stage => Kind::Asset(AssetKind::Stage),
        Type::Picture => Kind::Asset(AssetKind::Picture),
        Type::Color => Kind::Asset(AssetKind::Color),
        Type::Image => Kind::Asset(AssetKind::Image),
        Type::Map => Kind::Asset(AssetKind::Map),
        Type::Mesh => Kind::Asset(AssetKind::Mesh),
        Type::Texture => Kind::Asset(AssetKind::Texture),
        Type::Figure => Kind::Asset(AssetKind::Figure),
        Type::Movement => Kind::Asset(AssetKind::Movement),
        Type::Level => Kind::Asset(AssetKind::Level),
        Type::Sound => Kind::Asset(AssetKind::Sound),
        Type::Music => Kind::Asset(AssetKind::Music),
        Type::Gradient => Kind::Asset(AssetKind::Gradient),
        Type::Wave => Kind::Asset(AssetKind::Wave),
        Type::Spotlight => Kind::Asset(AssetKind::Spotlight),
        Type::Text => Kind::Asset(AssetKind::Text),
    }
}

/// The table for a program that was lowered from `files`, of which the first is
/// the prelude. `records` has one place for each function as it was numbered
/// before pruning, in that order.
pub fn assemble(
    cx: &Context<'_>,
    files: &[File],
    records: Vec<Option<Recorded>>,
    numbers: &Renumbering,
) -> DebugInfo {
    let systems = systems(files, &records, numbers);
    let kept = records
        .into_iter()
        .enumerate()
        .filter(|(old, _)| numbers.func(*old).is_some());
    DebugInfo {
        enums: enums(cx),
        scripts: scripts(cx),
        globals: globals(cx, files, numbers),
        components: components(cx, numbers),
        entities: entities(cx, numbers),
        funcs: kept.map(|(_, record)| record.map(|r| r.func)).collect(),
        systems,
    }
}

fn enums(cx: &Context<'_>) -> Vec<EnumNames> {
    let names = |info: &crate::context::EnumInfo<'_>| EnumNames {
        name: info.name.into(),
        members: info.members.iter().map(|&m| m.into()).collect(),
    };
    cx.enums.iter().map(names).collect()
}

/// The names of what is used as a script, in the order of their numbers.
fn scripts(cx: &Context<'_>) -> Vec<String> {
    let name = |script: &Script| {
        let found = cx.symbols.iter().find(|(_, (symbol, _))| {
            matches!(
                (*symbol, script.runs),
                (Symbol::Function(a), Symbol::Function(b)) | (Symbol::Event(a), Symbol::Event(b))
                    if a == b
            )
        });
        let (name, _) = found?;
        // As it is called, with the numbers behind its values.
        let with: Vec<String> = script.with.iter().map(|(n, _)| n.to_string()).collect();
        let with = (!with.is_empty()).then(|| format!("({})", with.join(", ")));
        Some(format!("{name}{}", with.unwrap_or_default()))
    };
    cx.scripts
        .iter()
        .map(|script| name(script).unwrap_or_default())
        .collect()
}

/// The program's own variables that are left.
fn globals(cx: &Context<'_>, files: &[File], numbers: &Renumbering) -> Vec<GlobalInfo> {
    let mut found = Vec::new();
    let mut add = |name: &str, old: Parts<GlobalId>, ty: Type| {
        for (name, old) in Parts::named(ty, name).zip(old) {
            if let Some(global) = numbers.global(old) {
                found.push(GlobalInfo {
                    name,
                    global,
                    kind: kind(ty),
                });
            }
        }
    };
    for item in files.iter().skip(1).flat_map(|f| &f.items) {
        let Item::Let(variable) = item else {
            continue;
        };
        let name = &variable.name.text;
        match cx.symbol(name) {
            Some(Symbol::Global(ty, id, _)) => add(name, id, ty),
            Some(Symbol::Instance(id)) => {
                for field in &cx.instances[id].fields {
                    add(&format!("{name}.{}", field.name), field.global, field.ty);
                }
            }
            _ => {}
        }
    }
    found
}

fn components(cx: &Context<'_>, numbers: &Renumbering) -> Vec<ComponentInfo> {
    let component = |info: &crate::context::ComponentInfo<'_>| {
        let fields = info.fields.iter().flat_map(|field| {
            let parts = Parts::named(field.ty, &field.name).zip(field.global);
            parts.map(|(name, global)| FieldInfo {
                name,
                global: numbers.global(global),
                kind: kind(field.ty),
            })
        });
        ComponentInfo {
            name: info.name.into(),
            bit: info.bit as u8,
            fields: fields.collect(),
        }
    };
    cx.components.iter().map(component).collect()
}

fn entities(cx: &Context<'_>, numbers: &Renumbering) -> Option<EntityStore> {
    let array = |name| match cx.symbol(name) {
        Some(Symbol::Global(_, Parts::One(id), _)) => numbers.global(id),
        _ => None,
    };
    Some(EntityStore {
        mask: array("__mask")?,
        more: array("__more"),
    })
}

/// The program's systems, in the order `program::frame` calls them.
fn systems(files: &[File], records: &[Option<Recorded>], numbers: &Renumbering) -> Vec<SystemInfo> {
    let functions = files
        .iter()
        .flat_map(|f| &f.items)
        .filter(|item| collect::is_function(item));
    let system = |(old, (item, record)): (usize, (&Item, &Option<Recorded>))| {
        let Item::System(_, condition, _) = item else {
            return None;
        };
        Some(SystemInfo {
            func: FuncId(numbers.func(old)?),
            conditional: condition.is_some(),
            queries: record.as_ref()?.queries.clone(),
        })
    };
    let all = functions.zip(records).enumerate();
    all.filter_map(system).collect()
}
