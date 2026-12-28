"""Builds BitStudio as a web page into `target/site/studio`, with the examples.

Needs what tools/install_web_tools.py installs. The page is served over HTTP: a
browser runs no worker from a disk.

usage: python tools/build_studio.py [folder]
"""

import hashlib
import json
import pathlib
import shutil
import subprocess
import sys
import zipfile

import build_web_player

ROOT = build_web_player.ROOT
PAGE = ROOT / "crates/bitstudio-web/page"
TARGET = "wasm32-unknown-unknown"
WASM = ROOT / "target" / TARGET / "release/bitstudio_web.wasm"
RELEASE = ROOT / "target/release"
# The first is that of the window, the second that of the code.
FONTS = ["InterVariable.ttf", "FiraMono-Medium.ttf"]
LICENSES = ["Inter-LICENSE", "FiraMono-LICENSE"]


def fonts_folder() -> pathlib.Path:
    """The fonts come with `cosmic-text`, which lays out all text of the window."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked"]
    found = subprocess.run(command, cwd=ROOT, check=True, capture_output=True)
    for package in json.loads(found.stdout)["packages"]:
        if package["name"] == "cosmic-text":
            return pathlib.Path(package["manifest_path"]).parent / "fonts"
    sys.exit("cosmic-text is not in the workspace")


def pack(project: pathlib.Path, archive: pathlib.Path) -> str:
    """Packs a project as git has it, the same each time, and returns its hash."""
    listed = subprocess.run(["git", "ls-files", "-z", "."], cwd=project, check=True,
                            capture_output=True)
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as packed:
        for name in sorted(filter(None, listed.stdout.decode("utf-8").split("\0"))):
            packed.writestr(zipfile.ZipInfo(name), (project / name).read_bytes(),
                            zipfile.ZIP_DEFLATED)
    return hashlib.sha256(archive.read_bytes()).hexdigest()[:16]


def examples(folder: pathlib.Path) -> dict[str, str]:
    folder.mkdir()
    projects = sorted(ROOT.glob("examples/*/rivet.toml"))
    return {path.parent.name: pack(path.parent, folder / f"{path.parent.name}.zip")
            for path in projects}


def build(studio: pathlib.Path) -> None:
    build_web_player.run("cargo", "build", "--release", "-p", "bitstudio-web",
                         "--target", TARGET)
    shutil.rmtree(studio, ignore_errors=True)
    studio.mkdir(parents=True)
    build_web_player.run("wasm-bindgen", "--target", "web", "--no-typescript",
                         "--out-dir", str(studio), str(WASM))
    for file in PAGE.iterdir():
        shutil.copy(file, studio)
    shutil.copy(build_web_player.PAGE / "sound.js", studio / "speaker.js")
    shutil.copy(ROOT / "crates/bitstudio/icon.ico", studio)
    fonts = fonts_folder()
    for name in FONTS + LICENSES:
        shutil.copy(fonts / name, studio)
    players = [name for name in ("rivet-player.html", "rivet-player.exe")
               if (RELEASE / name).is_file()]
    for name in players:
        shutil.copy(RELEASE / name, studio)
    contents = {"fonts": FONTS, "players": players, "examples": examples(studio / "examples")}
    (studio / "contents.json").write_text(json.dumps(contents), "utf-8")
    version = hashlib.sha256()
    for file in sorted(path for path in studio.rglob("*") if path.is_file()):
        version.update(file.read_bytes())
    page = studio / "index.html"
    text = page.read_text("utf-8")
    page.write_text(text.replace("/*version*/", version.hexdigest()[:16]), "utf-8", newline="\n")
    size = sum(path.stat().st_size for path in studio.rglob("*") if path.is_file())
    print(f"{studio} ({size // 1024} KiB)")


def main() -> int:
    build(pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/site/studio")
    return 0


if __name__ == "__main__":
    sys.exit(main())
