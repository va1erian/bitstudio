use super::*;
use crate::model::debugger::tests::frame;
use rivet_pc::debug::{EntityComponent, Path};

fn value(name: &str, value: &str, children: Vec<Variable>) -> Variable {
    Variable {
        name: name.to_owned(),
        path: name.to_owned(),
        value: value.to_owned(),
        children,
        elements: None,
    }
}

fn array(name: &str, length: u32, listed: u32) -> Variable {
    let elements = (0..listed)
        .map(|i| value(&format!("{name}[{i}]"), &i.to_string(), Vec::new()))
        .collect();
    let mut array = value(name, &format!("{length} elements"), elements);
    array.elements = Some(length);
    array
}

fn labels(nodes: &[Node]) -> Vec<String> {
    let mut above = Vec::new();
    nodes
        .iter()
        .filter(|node| node.visible(&mut above))
        .map(|node| format!("{}{}", "  ".repeat(node.depth.into()), node.label))
        .collect()
}

#[test]
fn variables_open_where_the_user_opened_them() {
    let snapshot = Snapshot {
        stack: vec![frame("catch", 3)],
        globals: vec![array("board", 300, 2), value("score", "0", Vec::new())],
        ..Snapshot::default()
    };
    let mut opened = Opened::default();
    let closed = variables(&snapshot, &opened);
    assert_eq!(
        labels(&closed),
        [
            "Locals: none",
            "Globals",
            "  board  (300 elements)",
            "  score = 0"
        ]
    );
    opened.set(&closed[2], true);
    let open = variables(&snapshot, &opened);
    assert_eq!(
        labels(&open)[3..6],
        [
            "    board[0] = 0",
            "    board[1] = 1",
            "    298 more: watch board[2] and on"
        ]
    );
    opened.set(&open[2], false);
    assert_eq!(variables(&snapshot, &opened), closed);
}

#[test]
fn watches_sum_up_what_is_inside() {
    let watch = |text: &str, stop| Watch {
        path: Path::parse(text).unwrap(),
        stop,
    };
    let watches = [
        watch("board", false),
        watch("hero", true),
        watch("x", false),
    ];
    let hero = value(
        "hero",
        "",
        vec![value("hp", "3", Vec::new()), value("x", "1.5", Vec::new())],
    );
    let rows = watch_list(&watches[..2], &[Ok(array("board", 3, 3)), Ok(hero)]);
    assert_eq!(
        labels(&rows),
        ["board = [0, 1, 2]", "hero = {hp = 3, x = 1.5}"]
    );
    assert!(!rows[0].checked && rows[1].checked);
    let rows = watch_list(&watches, &[Err("there is no `board`".to_owned())]);
    assert_eq!(labels(&rows), ["board: there is no `board`", "hero", "x"]);
    let long = watch_list(&watches[..1], &[Ok(array("board", 200, 200))]);
    assert!(long[0].label.ends_with("…]") && long[0].label.len() < 90);
}

#[test]
fn entities_are_filtered_by_component() {
    let component = |name: &str, fields: &[(&str, &str)]| EntityComponent {
        component: 0,
        name: name.to_owned(),
        fields: fields
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    };
    let entity = |slot, components| Entity { slot, components };
    let snapshot = Snapshot {
        entities: vec![
            entity(0, vec![component("Player", &[])]),
            entity(1, vec![component("Pos", &[("y", "186.0")])]),
        ],
        ..Snapshot::default()
    };
    let mut opened = Opened::default();
    let all = entities(&snapshot, None, &opened);
    assert_eq!(labels(&all), ["#0   Player", "#1   Pos"]);
    opened.set(&all[2], true);
    let one = entities(&snapshot, Some("Pos"), &opened);
    assert_eq!(labels(&one), ["#1   Pos", "  Pos", "    y = 186.0"]);
    let none = entities(&snapshot, Some("Ball"), &opened);
    assert_eq!(labels(&none), ["No entity has Ball"]);
}
