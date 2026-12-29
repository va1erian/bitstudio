//! What the file of a 3D program has besides code: letters, textures, meshes and
//! instruments.

use rivet_mir::assets::{Assets, Glyphs, LETTERS};
use rivet_mir::space::{Corner, Face, Mesh, Mix, Moving, Space, Texture};

use super::ImageError;
use super::decode::{Reader, Result};
use super::encode::Writer;
use super::validate::TILE_BYTES;

/// What stands for no texture. There are never as many.
const NO_TEXTURE: u16 = u16::MAX;

impl Writer {
    pub(super) fn space(&mut self, assets: &Assets) {
        let space = &assets.space;
        self.bytes(&space.glyphs.pictures);
        self.list(&space.glyphs.palette, |w, &c| w.u16(c));
        self.list(&space.textures, |w, texture| {
            w.u16(texture.width);
            w.u16(texture.height);
            w.list(&texture.palette, |w, &c| w.u16(c));
            w.bytes(&texture.pixels);
        });
        self.list(&space.meshes, |w, mesh| {
            w.list(&mesh.points, |w, &point| w.vector(point));
            w.list(&mesh.normals, |w, &normal| w.vector(normal));
            w.list(&mesh.faces, Writer::face);
        });
        self.list(&space.stages, |w, stage| {
            w.list(stage, |w, &mesh| w.u16(mesh));
        });
        self.list(&space.moving, |w, moving| {
            w.u16(moving.texture);
            w.u16(moving.frames);
            w.u8(moving.pace);
        });
        self.list(&assets.instruments, Writer::instrument);
    }

    fn vector(&mut self, vector: [i16; 3]) {
        for part in vector {
            self.u16(part as u16);
        }
    }

    fn face(&mut self, face: &Face) {
        self.vector(face.normal);
        self.u16(face.texture.unwrap_or(NO_TEXTURE));
        self.u8(Mix::number(face.mix));
        self.list(&face.corners, |w, corner| {
            w.u16(corner.point);
            for byte in corner.color.into_iter().chain(corner.place) {
                w.u8(byte);
            }
        });
    }
}

impl Reader<'_> {
    pub(super) fn space(&mut self) -> Result<Assets> {
        let space = Space {
            glyphs: Glyphs {
                pictures: self.bytes()?,
                palette: self.list(2, Reader::u16)?,
            },
            textures: self.list(12, Reader::texture)?,
            meshes: self.list(12, Reader::mesh)?,
            stages: self.list(4, |r| r.list(2, Reader::u16))?,
            moving: self.list(5, Reader::moving)?,
            blanks: 1,
        };
        Ok(Assets {
            space,
            instruments: self.list(1, Reader::instrument)?,
            ..Assets::default()
        })
    }

    fn texture(&mut self) -> Result<Texture> {
        Ok(Texture {
            width: self.u16()?,
            height: self.u16()?,
            palette: self.list(2, Reader::u16)?,
            pixels: self.bytes()?,
        })
    }

    fn moving(&mut self) -> Result<Moving> {
        Ok(Moving {
            texture: self.u16()?,
            frames: self.u16()?,
            pace: self.u8()?,
        })
    }

    fn mesh(&mut self) -> Result<Mesh> {
        Ok(Mesh {
            points: self.list(6, Reader::vector)?,
            normals: self.list(6, Reader::vector)?,
            faces: self.list(13, Reader::face)?,
        })
    }

    fn vector(&mut self) -> Result<[i16; 3]> {
        Ok([self.u16()? as i16, self.u16()? as i16, self.u16()? as i16])
    }

    fn mix(&mut self) -> Result<Option<Mix>> {
        let number = self.u8()?;
        Mix::numbered(number).ok_or_else(|| ImageError(format!("bad way {number} to mix")))
    }

    fn face(&mut self) -> Result<Face> {
        Ok(Face {
            normal: self.vector()?,
            texture: Some(self.u16()?).filter(|number| *number != NO_TEXTURE),
            mix: self.mix()?,
            corners: self.list(7, |r| {
                let point = r.u16()?;
                let [red, green, blue, x, y] = r.array()?;
                Ok(Corner {
                    point,
                    color: [red, green, blue],
                    place: [x, y],
                })
            })?,
        })
    }
}

/// Whether a 3D program has all letters in 16 colours, and only what is valid. The PC
/// has time to show every picture, so that no other pace is in the file.
pub(super) fn fits(space: &Space) -> bool {
    let glyphs = &space.glyphs;
    glyphs.pictures.len() == LETTERS * TILE_BYTES
        && glyphs.palette.len() == 16
        && space.blanks == 1
        && space.is_valid()
}
