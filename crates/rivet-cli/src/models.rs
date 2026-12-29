//! `rivet models`: how the models of a project come out on machines without a depth buffer.

use rivet_project::{Model, ModelKind, Project};
use std::process::ExitCode;

use crate::Outcome;
use crate::args::Args;

/// The mistakes of a kind that are listed for a model. The others are counted.
const MOST_LISTED: usize = 5;

/// Lists the models of a project, and what is wrong with each. With `--most`, the program
/// fails if a figure has more wrong pixels than that, or a part that is not a closed skin.
pub fn models(project: &Project, args: &Args) -> Outcome<ExitCode> {
    let models = project.models().map_err(|problem| problem.to_string())?;
    if models.is_empty() {
        println!("there are no meshes and no figures");
    }
    for model in &models {
        show(model);
    }
    let Some(most) = args.most else {
        return Ok(ExitCode::SUCCESS);
    };
    let bad = failing(&models, most);
    for reason in &bad {
        eprintln!("{reason}");
    }
    Ok(if bad.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn show(model: &Model) {
    let what = match &model.kind {
        ModelKind::Mesh(flaws) if flaws.open.is_empty() => "closed".into(),
        ModelKind::Mesh(flaws) => format!("{} open edges", flaws.open.len()),
        ModelKind::Figure { poses, .. } => format!("{poses} poses"),
    };
    let poses = match model.kind {
        ModelKind::Figure { poses, .. } => poses,
        ModelKind::Mesh(_) => 1,
    };
    let mut order = String::new();
    if model.unseen > 0 {
        let some = if poses > 1 {
            format!("{} of them ", model.unseen)
        } else {
            String::new()
        };
        order += &format!(", {some}too large to be looked at");
    }
    if model.unseen < poses {
        order += &format!(", {:.1}% in the wrong order", model.order.percent());
    }
    println!("{}: {} faces, {what}{order}", model.path, model.faces);
    if let ModelKind::Mesh(flaws) = &model.kind {
        for all in [&flaws.open, &flaws.crossing] {
            for flaw in all.iter().take(MOST_LISTED) {
                println!("    {flaw}");
            }
            if all.len() > MOST_LISTED {
                println!("    and {} more like it", all.len() - MOST_LISTED);
            }
        }
    }
}

/// Why the figures among some models are not as good as wanted. A mesh that no figure has may
/// be a floor or a room, which are not closed.
fn failing(models: &[Model], most: f64) -> Vec<String> {
    let mut bad = Vec::new();
    for model in models {
        let ModelKind::Figure { open, .. } = &model.kind else {
            continue;
        };
        let (path, percent) = (&model.path, model.order.percent());
        if percent > most {
            bad.push(format!(
                "{path}: {percent:.1}% in the wrong order are more than {most}%"
            ));
        }
        if model.unseen > 0 {
            bad.push(format!("{path}: it is too large to be looked at"));
        }
        for part in open {
            bad.push(format!("{path}: `{part}` is not a closed skin"));
        }
    }
    bad
}
