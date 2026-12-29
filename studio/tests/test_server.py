"""The page answers this computer, and nobody who only pretends to be it."""

import http.client
import io
import json
import pathlib
import tempfile
import threading
import unittest
import zipfile

from studio import pipeline, repo, rivet, server, settings
from studio.tests import fakes


class Served(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        chosen = settings.Settings(self.folder, {"default": "m"}, fakes.LIMITS)
        workers = fakes.Workers({"designer": [{"design/brief.md": "# Brief\n"}] * 3})
        self.studio = pipeline.Studio(chosen, workers, None)
        self.server = server.Server(0, self.studio)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)

    def ask(self, method, path, body=None, **headers):
        line = http.client.HTTPConnection("127.0.0.1", self.server.server_port, timeout=20)
        self.addCleanup(line.close)
        named = {name.replace("_", "-"): value for name, value in headers.items()}
        if body is not None:
            named.setdefault("Content-Type", "application/json")
        line.request(method, path, body, named)
        answer = line.getresponse()
        return answer.status, answer.read(), answer.headers

    def created(self):
        code, body, _ = self.ask("POST", "/api/games", '{"text": "A game"}')
        self.assertEqual(code, 200)
        name = json.loads(body)["name"]
        self.studio.wait(name)
        return name

    def test_a_game_is_made_and_seen(self):
        name = self.created()
        state = json.loads(self.ask("GET", f"/api/games/{name}")[1])
        self.assertEqual([line["who"] for line in state["chat"]], ["you", "designer"])
        self.assertEqual(state["pages"], ["brief.md"])
        self.assertNotIn("sessions", state)
        self.assertEqual(self.ask("GET", f"/games/{name}/design/brief.md")[1], b"# Brief\n")
        self.assertEqual(self.ask("GET", "/")[0], 200)
        self.assertEqual(self.ask("GET", "/page/app.js")[0], 200)

    def test_a_port_is_for_one_studio(self):
        with self.assertRaises(OSError):
            server.Server(self.server.server_port, self.studio)

    def test_games_run_in_a_box(self):
        name = self.created()
        fakes.write(self.folder / name / "release", {"play.html": "<script></script>"})
        policy = self.ask("GET", f"/games/{name}/release/play.html")[2]["Content-Security-Policy"]
        self.assertIn("sandbox", policy)
        self.assertNotIn("allow-same-origin", policy)

    def test_the_project_can_be_taken_home(self):
        name = self.created()
        self.assertEqual(self.ask("GET", f"/games/{name}/project.zip")[0], 404)
        game = self.studio.store.game(name)
        self.assertEqual(rivet.Rivet().check(game.repo, self.folder / "shots").problems, [])
        repo.commit(game.repo, "Pictures")
        fakes.write(game.repo, {"src/half.rv": "not finished"})
        with game.change() as state:
            state |= {"title": 'One "Beam"\r\n: Zürich', "release": ["one-beam.md"]}
        code, body, headers = self.ask("GET", f"/games/{name}/project.zip")
        self.assertEqual((code, headers["Content-Type"]), (200, "application/zip"))
        self.assertEqual(headers["Content-Disposition"], 'attachment; filename="one-beam-z-rich.zip"')
        with zipfile.ZipFile(io.BytesIO(body)) as packed, tempfile.TemporaryDirectory() as folder:
            names = packed.namelist()
            self.assertIn("one-beam-z-rich/design/brief.md", names)
            self.assertFalse([each for each in names if "/reference/" in each or "/.git/" in each])
            packed.extractall(folder)
            home = pathlib.Path(folder) / "one-beam-z-rich"
            self.assertEqual(rivet.Rivet().run(home, "check", "."), (0, "no problems\n"))
        self.assertEqual(self.ask("GET", "/games/nobody/project.zip")[0], 404)

    def test_other_sites_are_refused(self):
        name = self.created()
        port = self.server.server_port
        self.assertEqual(self.ask("GET", "/api/games", Host=f"evil.example:{port}")[0], 403)
        say = f"/api/games/{name}/say"
        self.assertEqual(self.ask("POST", say, '{"text": "x"}', Origin="http://evil.example")[0], 400)
        self.assertEqual(self.ask("POST", say, '{"text": "x"}', Origin="null")[0], 400)
        self.assertEqual(self.ask("POST", say, '{"text": "x"}', Content_Type="text/plain")[0], 400)

    def test_no_path_leads_outside(self):
        name = self.created()
        for path in ("/page/../server.py", "/page/..%2fserver.py", f"/games/{name}/shots/../state.json",
                     f"/games/{name}/shots/%2e%2e/state.json", f"/games/{name}/shots/C:/Windows/win.ini",
                     f"/games/{name}/release/..%5cstate.json", f"/games/{name}/design/..%2f.gitignore",
                     "/games/../x/design/README.md", "/api/games/nobody", "/nowhere"):
            self.assertEqual(self.ask("GET", path)[0], 404, path)

    def test_a_refused_body_is_no_request(self):
        port = self.server.server_address[1]
        line = http.client.HTTPConnection("127.0.0.1", port, timeout=20)
        self.addCleanup(line.close)
        inner = f"GET /api/games HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
        codes = []
        for kind in ("text/plain", "application/json"):
            line.request("POST", "/api/games/x/say", inner, {"Content-Type": kind})
            answer = line.getresponse()
            answer.read()
            codes.append(answer.status)
        line.request("GET", "/nothing")
        self.assertEqual([*codes, line.getresponse().status], [400, 400, 404])

    def test_nonsense_is_refused(self):
        name = self.created()
        say = f"/api/games/{name}/say"
        for body in ("{", '{"text": 3}', "\u00ff".encode("latin-1")):
            self.assertEqual(self.ask("POST", say, body)[0], 400, body)
        self.assertEqual(self.ask("POST", say, '{"text": "  "}')[0], 409)
        self.assertEqual(self.ask("POST", say, "x" * (server.MOST_BODY + 1))[0], 400)


if __name__ == "__main__":
    unittest.main()
