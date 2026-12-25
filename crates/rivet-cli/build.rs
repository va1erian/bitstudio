//! Gives the Windows program its icon, drawn by `tools/draw_icons.py`.

use std::error::Error;

const ICON: &str = "icon.ico";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={ICON}");
    // The system built for, which is not always the one that builds.
    if std::env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            .compile()?;
    }
    Ok(())
}
