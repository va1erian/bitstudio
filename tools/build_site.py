"""Builds the site into `target/site`: the examples as web pages and as cartridge
images, with a picture of each taken by playing it, and BitStudio itself.

Needs what tools/build_web_player.py needs.
"""

import pathlib
import shutil
import subprocess
import sys

import build_studio
import build_web_player

ROOT = build_web_player.ROOT
SITE = ROOT / "target/site"
RIVET = ROOT / "target/release" / ("rivet.exe" if sys.platform == "win32" else "rivet")

# What is copied, and as what: servers take `.md` for a text.
KINDS = {".html": ".html", ".md": ".bin", ".sfc": ".sfc", ".z64": ".z64"}

# Each example by its folder, with the name of its files, the frame that shows
# it best, and the frames in which player one presses Start to get there.
DEMOS = {
    "emberfall": ("emberfall", 300, ()),
    "bricks": ("brick-storm", 420, (60,)),
    "chess": ("chess-3d", 100, ()),
    "copper": ("copper-coast", 560, ()),
    "rally": ("clay-rally", 100, ()),
    "lawn": ("lawn-rally", 100, ()),
    "tether": ("tether", 200, (60, 120)),
    "hard_landing": ("hard-landing", 300, ()),
    "shapes": ("sphere-world", 100, ()),
}


def run(*command: object) -> None:
    subprocess.run([str(part) for part in command], cwd=ROOT, check=True)


def demo(name: str, game: str, frame: int, starts: tuple[int, ...]) -> None:
    project = ROOT / "examples" / name
    run(RIVET, "build", project, "--web")
    for file in project.glob(f"build/*/{game}.*"):
        if file.suffix in KINDS:
            shutil.copy(file, SITE / (game + KINDS[file.suffix]))
    if (project / "build/ps1").is_dir():
        # A disc is two files that need each other, and Windows takes a PlayStation's
        # `.exe` for a program of its own.
        shutil.make_archive(str(SITE / f"{game}-ps1"), "zip", project / "build/ps1")
    keys = SITE.parent / f"{name}.keys"
    lines = [f"{at} 1 start\n{at + 3} 1 none\n" for at in starts]
    keys.write_text("".join(lines), "utf-8")
    run(RIVET, "test", project, "--frames", frame + 1, "--script", keys,
        "--shot", f"{frame}:{SITE / game}.png")


def main() -> int:
    run("cargo", "build", "--release", "-p", "rivet-cli", "-p", "rivet-player")
    build_web_player.main()
    shutil.rmtree(SITE, ignore_errors=True)
    SITE.mkdir(parents=True)
    for name, (game, frame, starts) in DEMOS.items():
        demo(name, game, frame, starts)
    build_studio.build(SITE / "studio")
    shutil.copy(ROOT / "site/index.html", SITE)
    # Files are served as they are.
    (SITE / ".nojekyll").touch()
    print("\n".join(sorted(file.name for file in SITE.iterdir())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
