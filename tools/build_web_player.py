"""Builds `rivet-player.html`, the page that `rivet build --web` puts games in.

Needs what tools/install_web_tools.py installs.

usage: python tools/build_web_player.py [folder]     (default: target/release,
                                                      where `rivet` looks)
"""

import base64
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "crates/rivet-web/page"
WASM = ROOT / "target/wasm32-unknown-unknown/release/rivet_web.wasm"
GLUE = ROOT / "target/web-player"


def run(*command: str) -> None:
    subprocess.run(command, cwd=ROOT, check=True)


def main() -> int:
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/release"
    run("cargo", "build", "--release", "-p", "rivet-web",
        "--target", "wasm32-unknown-unknown")
    run("wasm-bindgen", "--target", "no-modules", "--no-typescript",
        "--out-dir", str(GLUE), str(WASM))
    program = (GLUE / "rivet_web_bg.wasm").read_bytes()
    parts = {
        name: (PAGE / name).read_text("utf-8")
        for name in ("player.css", "sound.js", "clock.js", "gamepad.js", "screen.js", "player.js")
    }
    parts["glue.js"] = (GLUE / "rivet_web.js").read_text("utf-8")
    parts["player.wasm"] = base64.b64encode(program).decode()
    page = (PAGE / "index.html").read_text("utf-8")
    for name, content in parts.items():
        mark = f"/*{name}*/"
        if page.count(mark) != 1 or "</script" in content:
            sys.exit(f"{name} cannot be put into the page")
        page = page.replace(mark, content)
    folder.mkdir(parents=True, exist_ok=True)
    target = folder / "rivet-player.html"
    target.write_text(page, "utf-8", newline="\n")
    print(f"{target} ({len(page) // 1024} KiB)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
