//! What a mesh looks like while it is made: faces that a program could not have are left out.

use rivet_mir::space;
use rivet_space::{Mesh, Skin};

/// `mesh` as the machines draw it, and the numbers of the faces that they could not, each with
/// the reason. `skins` are its textures as far as they can be read; faces on others have only
/// their colours.
pub fn look(mesh: &Mesh, skins: &[Option<Skin>]) -> (space::Mesh, Vec<(usize, String)>) {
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
    let built = shown.build(&skins).or_else(|_| {
        // Smooth light may need more points than there can be.
        shown.smooth = None;
        shown.build(&skins)
    });
    (built.unwrap_or_default(), refused)
}
