//! What a mesh looks like while it is made: faces that a program could not have are left out.

use rivet_mir::space;
use rivet_space::{Mesh, Skin};

/// A mesh as the machines draw it, and what they could not.
#[derive(Clone, Debug, Default)]
pub struct Look {
    /// What can be drawn.
    pub mesh: space::Mesh,
    /// The numbers of the faces that cannot, each with the reason.
    pub refused: Vec<(usize, String)>,
    /// Why there is no smooth light although the mesh asks for it.
    pub flat: Option<String>,
}

/// What `mesh` looks like. `skins` are its textures as far as they can be read; faces on others
/// have only their colours.
pub fn look(mesh: &Mesh, skins: &[Option<Skin>]) -> Look {
    let none = Skin {
        number: 0,
        size: [0; 2],
    };
    let mut shown = mesh.clone();
    for face in &mut shown.faces {
        let skin = face.texture.and_then(|texture| *skins.get(texture)?);
        face.texture = face.texture.filter(|_| skin.is_some());
    }
    let skins: Vec<Skin> = skins.iter().map(|skin| skin.unwrap_or(none)).collect();
    let refused = shown.refused(&skins);
    for (face, _) in refused.iter().rev() {
        shown.faces.remove(*face);
    }
    let mut flat = None;
    let built = shown.build(&skins).or_else(|problem| {
        // Smooth light may need more points than there can be.
        flat = Some(problem.message);
        shown.smooth = None;
        shown.build(&skins)
    });
    Look {
        mesh: built.unwrap_or_default(),
        refused,
        flat,
    }
}
