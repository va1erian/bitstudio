//! What the faces of an OBJ file are made of, from the MTL file that it names.

use super::{color, each_line, words};
use crate::Error;
use crate::mesh::WHITE;

/// A material: a colour, or a picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    /// What faces call it.
    pub name: String,
    /// The colour of what has no texture.
    pub color: [u8; 3],
    /// The file of its picture, as the MTL file has it, with `/` between folders.
    pub texture: Option<String>,
}

impl Material {
    /// Reads the text of an MTL file. Of all that it says about light, only the colour
    /// (`Kd`) and the picture (`map_Kd`) mean anything here.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse_all(text: &str) -> Result<Vec<Material>, Error> {
        let mut materials: Vec<Material> = Vec::new();
        each_line(text, |_, word, rest| {
            if word == "newmtl" {
                materials.push(Material {
                    name: rest.to_owned(),
                    color: WHITE,
                    texture: None,
                });
            }
            let Some(material) = materials.last_mut() else {
                return Ok(());
            };
            match word {
                "Kd" => {
                    let parts: Vec<&str> = words(rest).collect();
                    let parts = <[&str; 3]>::try_from(parts);
                    material.color = color(parts.map_err(|_| "a colour is written `Kd 1 0.5 0`")?)?;
                }
                "map_Kd" => material.texture = Some(path(rest)),
                _ => {}
            }
            Ok(())
        })?;
        Ok(materials)
    }
}

/// The path of a picture. Options such as `-s 1 1 1` may stand before it, and then it is
/// one word.
fn path(text: &str) -> String {
    let path = if text.starts_with('-') {
        text.split_whitespace().next_back().unwrap_or_default()
    } else {
        text
    };
    path.replace('\\', "/")
}
