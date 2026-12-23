"""Installs what tools/build_web_player.py needs: the WebAssembly target, and
`wasm-bindgen` in the version the workspace uses."""

import pathlib
import re
import subprocess
import sys

MANIFEST = pathlib.Path(__file__).resolve().parent.parent / "Cargo.toml"


def main() -> int:
    found = re.search(r'^wasm-bindgen = "=([\d.]+)"', MANIFEST.read_text("utf-8"), re.M)
    if not found:
        sys.exit("Cargo.toml does not pin wasm-bindgen")
    for command in (
        ["rustup", "target", "add", "wasm32-unknown-unknown"],
        ["cargo", "install", "wasm-bindgen-cli", "--version", found[1], "--locked"],
    ):
        subprocess.run(command, check=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
