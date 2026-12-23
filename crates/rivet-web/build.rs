//! Translates the shader of `rivet-screen` to the GLSL of WebGL 2, so that the
//! web player shows the same picture as the PC player.

use naga::back::glsl;
use naga::valid::{Capabilities, ModuleInfo, ValidationFlags, Validator};
use naga::{Module, ShaderStage};
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    let folder = std::env::var("OUT_DIR")?;
    let module = naga::front::wgsl::parse_str(rivet_screen::SHADER)?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty()).validate(&module)?;
    for (stage, entry, file) in [
        (ShaderStage::Vertex, "corner", "corner.glsl"),
        (ShaderStage::Fragment, "pixel", "pixel.glsl"),
    ] {
        let text = translate(&module, &info, stage, entry)?;
        std::fs::write(Path::new(&folder).join(file), text)?;
    }
    Ok(())
}

fn translate(
    module: &Module,
    info: &ModuleInfo,
    shader_stage: ShaderStage,
    entry: &str,
) -> Result<String, glsl::Error> {
    let options = glsl::Options {
        version: glsl::Version::Embedded {
            version: 300,
            is_webgl: true,
        },
        // The shader counts from the top already.
        writer_flags: glsl::WriterFlags::empty(),
        ..glsl::Options::default()
    };
    let pipeline = glsl::PipelineOptions {
        shader_stage,
        entry_point: entry.to_owned(),
        multiview: None,
    };
    let mut text = String::new();
    let policies = naga::proc::BoundsCheckPolicies::default();
    glsl::Writer::new(&mut text, module, info, &options, &pipeline, policies)?.write()?;
    Ok(text)
}
