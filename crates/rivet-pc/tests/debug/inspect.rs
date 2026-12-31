//! The stack, scopes and hiding, and how every kind of value is shown.

use rivet_mir::debug::{
    AssetKind, ComponentInfo, DebugInfo, EntityStore, EnumNames, FieldInfo, FuncKind, GlobalInfo,
    Kind, LocalInfo, LocalKind,
};
use rivet_mir::{GlobalId, LocalId, Program, Ty};
use rivet_pc::debug::{Debugger, Path, Variable};

use crate::support::*;

fn info_of(name: &str, id: u16, kind: Kind) -> GlobalInfo {
    GlobalInfo {
        name: name.into(),
        global: GlobalId(id),
        kind,
    }
}

fn field(name: &str, global: Option<u16>, kind: Kind) -> FieldInfo {
    FieldInfo {
        name: name.into(),
        global: global.map(GlobalId),
        kind,
    }
}

fn component(name: &str, bit: u8, fields: Vec<FieldInfo>) -> ComponentInfo {
    ComponentInfo {
        name: name.into(),
        bit,
        fields,
    }
}

/// Variables of every kind, four entities, and `look(who)` with names that hide
/// each other.
pub fn everything() -> (Program, DebugInfo) {
    let main = vec![
        set(0, c(0, Ty::U16)),
        line(2),
        call(1, vec![c(1, Ty::U16)]),
        forever(vec![end_frame()]),
    ];
    let look = vec![
        set(1, int(5)),
        line(12),
        log(int(0)),
        line(14),
        set(2, int(7)),
        log(int(1)),
        line(16),
        log(int(2)),
    ];
    let mut program = program(vec![
        func("main", 0, &[Ty::U16], None, main),
        func("look", 1, &[Ty::U16, Ty::I32, Ty::I32], None, look),
    ]);
    program.globals = vec![
        scalar("on", Ty::U8, 1),
        scalar("score", Ty::I32, -3),
        scalar("speed", Ty::I32, -16_384),
        scalar("target", Ty::U16, 0),
        scalar("nobody", Ty::U16, 0xFFFF),
        scalar("mode", Ty::U8, 1),
        scalar("odd", Ty::U8, 9),
        scalar("later", Ty::U16, 2),
        scalar("never", Ty::U16, 0),
        scalar("art", Ty::U16, 3),
        scalar("player.hp", Ty::I16, 4),
        scalar("player.x", Ty::I32, 3 << 16),
        array("foes.hp", Ty::U8, 3, &[1, 2, 3]),
        array("foes.x", Ty::I32, 3, &[]),
        array("big", Ty::U16, 300, &[0, 11]),
        scalar("i", Ty::U8, 1),
        array("mask", Ty::U16, 4, &[0b0111, 0b0011, 0, 0b1011]),
        array("pos.x", Ty::I32, 4, &[98_304, 1 << 16, 0, 2 << 16]),
        array("pos.near", Ty::U16, 4, &[1, 0xFFFF, 0, 0]),
        scalar("flag", Ty::U8, 2),
    ];
    let globals = [
        ("on", Kind::Bool),
        ("score", Kind::Int),
        ("speed", Kind::Fix),
        ("target", Kind::Entity),
        ("nobody", Kind::Entity),
        ("mode", Kind::Enum(0)),
        ("odd", Kind::Enum(0)),
        ("later", Kind::Script),
        ("never", Kind::Script),
        ("art", Kind::Asset(AssetKind::Image)),
        ("player.hp", Kind::Int),
        ("player.x", Kind::Fix),
        ("foes.hp", Kind::Int),
        ("foes.x", Kind::Fix),
        ("big", Kind::Int),
        ("i", Kind::Int),
    ];
    let binding = |name: &str, component| LocalInfo {
        name: name.into(),
        kind: LocalKind::Component {
            entity: LocalId(0),
            component,
        },
        begins: true,
        lines: (10, 20),
    };
    let info = DebugInfo {
        enums: vec![EnumNames {
            name: "Mode".into(),
            members: vec!["Title".into(), "Play".into()],
        }],
        scripts: vec!["intro".into(), "talk".into()],
        globals: (0..)
            .zip(globals)
            .map(|(id, (name, kind))| info_of(name, id, kind))
            .collect(),
        components: vec![
            component(
                "Pos",
                1,
                vec![
                    field("x", Some(17), Kind::Fix),
                    field("near", Some(18), Kind::Entity),
                    field("spare", None, Kind::Int),
                ],
            ),
            component("Ball", 2, Vec::new()),
            component("Dead", 3, Vec::new()),
        ],
        entities: Some(EntityStore {
            mask: GlobalId(16),
            more: None,
        }),
        funcs: vec![
            None,
            named(
                "look",
                FuncKind::Function,
                10,
                vec![
                    value("who", 0, Kind::Entity, (10, 20)),
                    value("score", 1, Kind::Int, (12, 20)),
                    binding("pos", 0),
                    value("score", 2, Kind::Int, (16, 20)),
                ],
            ),
        ],
        ..DebugInfo::default()
    };
    (program, info)
}

fn stopped_at(line_: u32) -> Debugger {
    let mut vm = debugger(everything());
    vm.set_breakpoints(&[breakpoint(line_)]);
    stop(&mut vm);
    vm
}

#[test]
fn every_kind_of_value_has_its_text() {
    let vm = stopped_at(12);
    let shown: Vec<(String, String)> = vm
        .globals()
        .into_iter()
        .map(|v| (v.name, v.value))
        .collect();
    let wanted = [
        ("on", "true"),
        ("score", "-3"),
        ("speed", "-0.25"),
        ("target", "#0"),
        ("nobody", "none"),
        ("mode", "Mode::Play"),
        ("odd", "9"),
        ("later", "talk"),
        ("never", "none"),
        ("art", "image 3"),
        ("player", ""),
        ("foes", ""),
        ("big", "300 elements"),
        ("i", "1"),
    ];
    let wanted: Vec<(String, String)> = wanted
        .iter()
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    assert_eq!(shown, wanted);
}

#[test]
fn structs_arrays_and_entities_have_children() {
    let vm = stopped_at(12);
    let globals = vm.globals();
    let find = |name: &str| globals.iter().find(|v| v.name == name).expect(name);
    let player: Vec<&str> = find("player").children.iter().map(|v| &*v.path).collect();
    assert_eq!(player, ["player.hp", "player.x"]);
    let big = find("big");
    assert_eq!((big.elements, big.children.len()), (Some(300), 256));
    assert_eq!(big.children[1].value, "11");
    let target = find("target");
    let components: Vec<&str> = target.children.iter().map(|v| &*v.path).collect();
    assert_eq!(components, ["target[Pos]", "target[Ball]"]);
    let fields: Vec<(&str, &str)> = target.children[0]
        .children
        .iter()
        .map(|v| (&*v.path, &*v.value))
        .collect();
    assert_eq!(
        fields,
        [
            ("target[Pos].x", "1.5"),
            ("target[Pos].near", "#1"),
            ("target[Pos].spare", "unused"),
        ]
    );
    // An entity among the fields is only named, so that no circle unfolds.
    assert!(target.children[0].children[1].children.is_empty());
}

/// Every path that a tree shows leads back to the same value.
fn check_paths(vm: &Debugger, variables: &[Variable]) {
    for variable in variables {
        let path = Path::parse(&variable.path).expect(&variable.path);
        assert_eq!(path.to_string(), variable.path);
        let found = vm.evaluate(&path, 0).expect(&variable.path);
        assert_eq!(found.value, variable.value, "{}", variable.path);
        check_paths(vm, &variable.children);
    }
}

#[test]
fn every_path_shown_can_be_evaluated() {
    let mut vm = stopped_at(16);
    check_paths(&vm, &vm.locals(0));
    // Outside the function no local hides a global.
    vm.set_breakpoints(&[]);
    assert_eq!(run(&mut vm), rivet_pc::debug::Outcome::Frame);
    check_paths(&vm, &vm.globals());
}

#[test]
fn paths_reach_into_values() {
    let vm = stopped_at(12);
    let cases = [
        ("foes[2].hp", "3"),
        ("foes.hp[i]", "2"),
        ("foes[i].hp", "2"),
        ("big[299]", "0"),
        ("#0[Pos].x", "1.5"),
        ("#3[Pos].x", "2.0"),
        ("#3", "#3"),
        ("target[Ball]", "Ball"),
        ("pos.x", "1.0"),
        ("who", "#1"),
        ("who[Pos].near", "none"),
        ("foo", "there is no `foo` here"),
        ("foes[9].hp", "index 9 is out of range (3 elements)"),
        ("foes.hp[-1]", "index -1 is out of range (3 elements)"),
        ("#2", "entity #2 does not exist"),
        ("#5", "entity #5 does not exist"),
        ("#3[Ball]", "entity #3 has no `Ball`"),
        ("nobody[Pos]", "there is no entity: it is `none`"),
        ("target[Foo]", "there is no component `Foo`"),
        (
            "target.x",
            "`target` is an entity; write `target[Component].x`",
        ),
        ("player.mp", "`player` has no field `mp`"),
        ("score.x", "`score` has no fields"),
        ("score[0]", "`score` is not an array"),
        ("big[speed]", "`speed` is not a whole number"),
    ];
    for (path, wanted) in cases {
        assert_eq!(show(&vm, path), wanted, "{path}");
    }
}

#[test]
fn locals_follow_their_lines_and_hide_others() {
    let names = |vm: &Debugger| -> Vec<(String, String)> {
        let locals = vm.locals(0).into_iter();
        locals.map(|v| (v.name, v.value)).collect()
    };
    let pair = |n: &str, v: &str| (n.to_string(), v.to_string());
    let mut vm = stopped_at(12);
    assert_eq!(
        names(&vm),
        [pair("who", "#1"), pair("score", "5"), pair("pos", "Pos")]
    );
    assert_eq!(show(&vm, "score"), "5");
    vm.set_breakpoints(&[breakpoint(16)]);
    stop(&mut vm);
    assert_eq!(
        names(&vm),
        [pair("who", "#1"), pair("pos", "Pos"), pair("score", "7")]
    );
    // Without a frame, only the global is there.
    let path = Path::parse("score").expect("a path");
    assert_eq!(vm.evaluate(&path, 5).expect("the global").value, "-3");
    assert!(vm.locals(5).is_empty());
}

#[test]
fn the_stack_names_the_program_functions_only() {
    let vm = stopped_at(12);
    let stack = vm.stack();
    assert_eq!(stack.len(), 1);
    assert_eq!(
        (&*stack[0].name, stack[0].func, stack[0].kind, stack[0].line),
        ("look", 1, FuncKind::Function, 12)
    );
    assert_eq!(stack[0].file, "file.rv");
}

#[test]
fn conditions_understand_every_kind() {
    let holding = [
        "on",
        "on == true",
        "mode == Mode::Play",
        "mode == Play",
        "mode != Title",
        "later == talk",
        "never == none",
        "nobody == none",
        "target == #0",
        "target != who",
        "speed == -0.25",
        "speed < 0",
        "player.x == 3",
        "player.hp > player.x",
        "art == 3",
        "foes.hp[i] == 2",
        "#0[Pos].x > pos.x",
    ];
    let failing = ["!on", "speed > 0", "mode == Title", "score == -3"];
    for (condition, holds) in
        (holding.iter().map(|c| (c, true))).chain(failing.iter().map(|c| (c, false)))
    {
        let mut vm = debugger(everything());
        vm.set_breakpoints(&[when(12, condition)]);
        let stopped = run(&mut vm);
        let wanted = match holds {
            true => rivet_pc::debug::Outcome::Stopped(rivet_pc::debug::Reason::Breakpoint(0)),
            false => rivet_pc::debug::Outcome::Frame,
        };
        assert_eq!(stopped, wanted, "{condition}");
    }
}

#[test]
fn bad_paths_and_conditions_are_refused() {
    let long = "a.".repeat(1000);
    let deep = format!("{}a{}", "a[".repeat(60), "]".repeat(60));
    let parts = format!("a{}", ".a".repeat(40));
    let paths = [
        "",
        " ",
        ".",
        "a.",
        "a[",
        "a[]",
        "a[1",
        "a]",
        "[1]",
        "1",
        "a b",
        "#",
        "#x",
        "#70000",
        "a[-b]",
        "a[1x]",
        "a[99999999999999999999]",
        "a..b",
        "é(",
        &long,
        &deep,
        &parts,
    ];
    for text in paths {
        assert!(Path::parse(text).is_err(), "{text}");
    }
    let conditions = [
        "",
        "!",
        "a ==",
        "== 1",
        "a = 1",
        "a === 1",
        "a == 1 == 2",
        "a == 1.2.3",
        "a == -",
        "a == 1e9",
        "a == 99999999999",
        "a == ::",
        "a == A::",
        "a <> 1",
        "!a == 1",
        &long,
    ];
    for text in conditions {
        assert!(rivet_pc::debug::Condition::parse(text).is_err(), "{text}");
    }
    for text in ["a[b[c[1]]].d", "#5[Pos].x", "größe", " a . b [ 0 ] "] {
        Path::parse(text).expect(text);
    }
}
