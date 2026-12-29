"""What the skills show has to be true, as cheap models copy it to the letter."""

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

from studio import design, repo, rivet, roles, settings
from studio.tests import fakes

PALETTE = "".join(f"{letter} #{shade * 0x111111:06x}\n" for shade, letter in enumerate("krRyzg", 1))


class Skills(unittest.TestCase):
    def test_each_has_a_head_that_opencode_reads(self):
        for path in fakes.SKILLS.glob("*/SKILL.md"):
            head = path.read_text("utf-8").split("---\n")[1]
            self.assertIn(f"name: {path.parent.name}\n", head)
            about = re.search(r"^description: (.+)$", head, re.M)[1]
            self.assertLess(len(about), 1024, path)

    def test_every_role_gets_skills_that_are_there(self):
        for name, role in roles.ROLES.items():
            for skill in role.skills:
                self.assertTrue((fakes.SKILLS / skill / "SKILL.md").is_file(), f"{name}: {skill}")

    def test_what_they_refer_to_is_lent_to_the_workers(self):
        with tempfile.TemporaryDirectory() as name:
            repo.lend(pathlib.Path(name))
            for path in fakes.SKILLS.glob("*/SKILL.md"):
                for file in re.findall(r"`(reference/[\w/.-]+)`", path.read_text("utf-8")):
                    self.assertTrue((pathlib.Path(name) / file).exists(), f"{path}: {file}")

    def test_the_templates_have_what_the_check_wants(self):
        folder = fakes.SKILLS / "game-design" / "templates"
        self.assertEqual(design.problems(folder, reviewed=True), [])

    def test_the_game_that_all_begin_as_passes_all_checks(self):
        with tempfile.TemporaryDirectory() as name:
            folder = pathlib.Path(name) / "game"
            shutil.copytree(repo.START, folder)
            report = rivet.Rivet().check(folder, folder / "shots")
            self.assertEqual(report.problems, [])
            self.assertRegex(" ".join(report.notes), r"^md: at worst \d of 120 .*snes: at worst \d of 120")

    def test_a_game_that_stands_still_on_a_console_is_too_slow(self):
        burn = """
            let mut burnt: fix = 0.0;
            let mut played: u16 = 0;
            system burn if mode == Mode::Play {
                played += 1;
                if played > 60 { for i in 0..30000 { burnt = burnt / 1.5 + 2.0; } }
            }"""
        with tempfile.TemporaryDirectory() as name:
            folder = pathlib.Path(name) / "game"
            shutil.copytree(repo.START, folder)
            fakes.write(folder, {"src/burn.rv": burn})
            problems = rivet.Rivet().check(folder, folder / "shots").problems
            self.assertEqual([line[:20] for line in problems],
                             ["md: the picture stan", "snes: the picture st"])

    def test_the_example_game_passes_all_checks(self):
        with tempfile.TemporaryDirectory() as name:
            folder = pathlib.Path(name) / "game"
            fakes.write(folder, fakes.game())
            report = rivet.Rivet().check(folder, pathlib.Path(name) / "shots")
            self.assertEqual(report.problems, [])
            self.assertEqual(len(report.shots), 6)

    def test_the_examples_for_sound_pictures_and_levels_are_right(self):
        with tempfile.TemporaryDirectory() as name:
            folder = pathlib.Path(name)
            fakes.write(folder, {
                "rivet.toml": 'title = "T"\n',
                "art/main.pal": PALETTE,
                "art/hero.px": fakes.example("rivet-art", "px"),
                "art/land.px": "size 16 16\ntiles\npalette main\nframe grass\n> fill g\n",
                "art/level1.lay": fakes.example("rivet-art", "lay"),
                "src/sound.snd": fakes.example("rivet-sound", "snd program"),
                "src/main.rv": """
                    let HERO = image("gfx/hero.png", 16, 16);
                    let LAND = tiles("gfx/land.png");
                    let LEVEL = map("maps/level1.map");
                    @place fn coin(x: i16, y: i16) { screen.draw(HERO, 0, x, y, 0); }
                    @place fn foe(x: i16, y: i16, speed: i16) { screen.draw(HERO, 1, x + speed, y, 0); }
                    on start { back.map(0, 0, LEVEL, LAND); things.open(LEVEL); play_music(WALK); }
                    system s { things.look(0, 0); if pad.a { play(JUMP); play(HURT); } }""",
            })
            px = subprocess.run([sys.executable, "-P", str(settings.HERE / "art" / "px.py")],
                                cwd=folder, capture_output=True, text=True, check=False)
            self.assertEqual(px.returncode, 0, px.stdout + px.stderr)
            code, said = rivet.Rivet().run(folder, "check", ".")
            self.assertEqual((code, said.strip()), (0, "no problems"))


if __name__ == "__main__":
    unittest.main()
