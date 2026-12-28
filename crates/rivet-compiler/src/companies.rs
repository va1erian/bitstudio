//! What is in video memory together: a stage has the assets that it names, and all that is in
//! the stages that it names.

use std::collections::{BTreeSet, HashMap};

use rivet_syntax::ast::Name;

use crate::context::Context;
use crate::declared::Declared;

/// What a stage has.
pub struct Company {
    /// The assets that it names itself.
    pub own: Vec<Name>,
    /// The numbers of the stages whose assets it has, its own number among them.
    pub stages: BTreeSet<usize>,
}

/// The company of each stage, in the order they are written. That a name is no asset is for
/// the caller to find, who then says so once, however many stages have it by another.
pub fn of<'a>(cx: &mut Context<'a>, stages: &[Declared<'a>]) -> Vec<Company> {
    let mut numbers = HashMap::new();
    for (number, stage) in stages.iter().enumerate() {
        numbers
            .entry(stage.variable.name.text.as_str())
            .or_insert(number);
    }
    let mut own = Vec::new();
    let mut named: Vec<Vec<(usize, Name)>> = Vec::new();
    for stage in stages {
        let (mut assets, mut others) = (Vec::new(), Vec::new());
        for member in stage.members(cx) {
            match numbers.get(member.text.as_str()) {
                Some(number) => others.push((*number, member)),
                None => assets.push(member),
            }
        }
        own.push(assets);
        named.push(others);
    }
    let behind: Vec<BTreeSet<usize>> = (0..stages.len()).map(|at| reached(&named, at)).collect();
    report_circles(cx, &named, &behind);
    let companies = own.into_iter().zip(behind).enumerate();
    companies
        .map(|(number, (own, mut stages))| {
            stages.insert(number);
            Company { own, stages }
        })
        .collect()
}

/// The stages that one leads to by the names in it: itself only if it is in a circle.
fn reached(named: &[Vec<(usize, Name)>], from: usize) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    let mut next = vec![from];
    while let Some(at) = next.pop() {
        let others = named[at].iter().map(|(number, _)| *number);
        next.extend(others.filter(|number| found.insert(*number)));
    }
    found
}

/// Says of each circle once, in its first stage, where that goes on to the others.
fn report_circles(cx: &mut Context<'_>, named: &[Vec<(usize, Name)>], behind: &[BTreeSet<usize>]) {
    for (number, others) in named.iter().enumerate() {
        let earlier = behind[number].range(..number);
        if earlier.into_iter().any(|at| behind[*at].contains(&number)) {
            continue;
        }
        let back = |at: usize| at == number || behind[at].contains(&number);
        if let Some((_, name)) = others.iter().find(|(at, _)| back(*at)) {
            let _ = cx.error::<()>(name.span, "this stage would be in itself");
        }
    }
}
