"""What happens to a game, from the wish to the cartridge, and who decides it: the person at
three places, the checks at all others.

    interview --(the person: write it)--> design --> approval --(the person: build it)--> build --> done
"""

import concurrent.futures
import sys
import threading
import traceback
from collections.abc import Callable

from . import design, plan, prompts, repo, store
from .settings import Settings, SettingsError
from .team import Blocked, Team

MOST_TEXT = 8000


class NotNow(Exception):
    """Something that the person cannot do at this moment."""


class Studio:
    """All that a person can do here. Each method answers at once, and the work goes on beside
    it."""

    def __init__(self, chosen: Settings, workers, rivet):
        self.settings = chosen
        self.store = store.Store(chosen.games)
        self.workers = workers
        self.rivet = rivet
        self._threads: dict[str, threading.Thread] = {}

    def create(self, request: str) -> store.Game:
        """A new game, and the designer's first answer."""
        game = self.store.create(_text(request))
        repo.create(game.repo)
        self._begin(game, "The designer thinks about your wish",
                    lambda: self._talk(game, request, prompts.INTERVIEW.format(text=request)))
        return game

    def say(self, name: str, text: str) -> None:
        """Something for the designer: in the interview, or about the finished design."""
        game, text = self.store.game(name), _text(text)
        stage = game.get("stage")
        if stage == "interview":
            self._begin(game, "The designer answers", lambda: self._talk(game, text, text))
        elif stage == "approval":
            self._begin(game, "The designer changes the design",
                        lambda: self._comment(game, text))
        else:
            raise NotNow("The designer listens during the interview, and once the design is there.")

    def go_on(self, name: str) -> None:
        """The next step: write the design, build it, or try again what has stopped."""
        game = self.store.game(name)
        stage = game.get("stage")
        if stage == "interview":
            if not (game.repo / "design" / "brief.md").is_file():
                raise NotNow("The designer has not written a brief yet. Answer a little more, or "
                             "say \"go\".")
            self._begin(game, "The designer writes the design", lambda: self._design(game))
        elif stage == "design":
            self._begin(game, "The designer writes the design", lambda: self._design(game))
        elif stage in ("approval", "build"):
            self._begin(game, "The team builds the game", lambda: self._build(game))
        else:
            raise NotNow("The game is done.")

    def stop(self, name: str) -> None:
        """Ends what is going on. What was finished stays."""
        self.store.game(name).stop.set()

    def wait(self, name: str) -> None:
        """Until nothing goes on any more."""
        if thread := self._threads.get(name):
            thread.join()

    def _begin(self, game: store.Game, doing: str, work: Callable[[], None]) -> None:
        with game.change() as state:
            if state["busy"]:
                raise NotNow("The studio still works on this game.")
            state |= {"busy": True, "doing": doing, "problem": ""}
        game.stop.clear()
        thread = threading.Thread(target=self._guarded, args=(game, work), daemon=True)
        self._threads[game.get("name")] = thread
        thread.start()

    def _guarded(self, game: store.Game, work: Callable[[], None]) -> None:
        problem = ""
        try:
            work()
        except (Blocked, repo.GitError, SettingsError, OSError) as error:
            problem = str(error)
        except Exception as error:  # the page has to say so, whatever it was
            traceback.print_exc(file=sys.stderr)
            problem = f"A mistake in the studio itself: {type(error).__name__}: {error}"
        with game.change() as state:
            state |= {"busy": False, "doing": "", "problem": problem[:2000]}

    def _team(self, game: store.Game) -> Team:
        return Team(game, self.settings, self.workers, self.rivet)

    def _talk(self, game: store.Game, said: str, prompt: str) -> None:
        with game.change() as state:
            state["chat"].append({"who": "you", "text": said})
        turn = self._team(game).turn("designer", "designer", prompt, game.repo,
                                     ["design/brief.md"], kind="talk")
        if turn.problem:
            raise Blocked(f"The designer did not answer: {turn.problem}")
        with game.change() as state:
            state["chat"].append({"who": "designer", "text": turn.text})
        repo.commit(game.repo, "Brief")

    def _design(self, game: store.Game) -> None:
        """Goes on wherever the design stands."""
        team, folder = self._team(game), game.repo / "design"
        with game.change() as state:
            state["stage"] = "design"
        if design.problems(folder, reviewed=False):
            team.settle("designer", "designer", prompts.DESIGN, ["design/*.md"],
                        lambda: design.problems(folder, reviewed=False))
        repo.commit(game.repo, "Design")
        with game.change() as state:
            state |= {"title": design.title(folder) or state["title"],
                      "doing": "Two reviewers read the design"}
        self._review(game, team)
        with game.change() as state:
            state["doing"] = "The designer goes through the reviews"
        said = team.settle("designer", "designer", prompts.REVISE, ["design/*.md"],
                           lambda: design.problems(folder, reviewed=True))
        self._designed(game, said)

    def _review(self, game: store.Game, team: Team) -> None:
        """Two at once, who do not know of each other."""
        def one(role: str, letter: str, file: str) -> None:
            path = game.repo / "design" / file
            if path.is_file():
                return
            team.settle(role, role, prompts.REVIEW.format(letter=letter, file=file),
                        [f"design/{file}"],
                        lambda: [] if path.is_file() else [f"design/{file} is not there"])
            team.dismiss(role)

        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            for future in [pool.submit(one, "rules-reviewer", "R", "review_rules.md"),
                           pool.submit(one, "play-reviewer", "P", "review_play.md")]:
                future.result()

    def _comment(self, game: store.Game, text: str) -> None:
        with game.change() as state:
            state["chat"].append({"who": "you", "text": text})
        said = self._team(game).settle(
            "designer", "designer", prompts.COMMENT.format(text=text), ["design/*.md"],
            lambda: design.problems(game.repo / "design", reviewed=True))
        self._designed(game, said)

    def _designed(self, game: store.Game, said: str) -> None:
        repo.commit(game.repo, "Design, revised")
        with game.change() as state:
            state["title"] = design.title(game.repo / "design") or state["title"]
            state["stage"] = "approval"
            state["chat"].append({"who": "designer", "text": said})

    def _build(self, game: store.Game) -> None:
        """Goes on wherever the build stands."""
        team = self._team(game)
        with game.change() as state:
            state["stage"] = "build"
            for task in state["tasks"]:
                if task["status"] == "blocked":
                    task["status"] = "waiting"
        if not game.get("tasks"):
            self._plan(game, team)
        while True:
            _doing(game, "The team builds the game")
            team.build()
            number = game.get("playtests") + 1
            if number > self.settings.limits.playtests:
                break
            _doing(game, f"Playtest {number}")
            fixes = team.playtest(number)
            with game.change() as state:
                state["playtests"] = number
                state["tasks"] += fixes
            if not fixes:
                break
        report = team.check(game.repo, "The finished game")
        if report.problems:
            raise Blocked(f"The finished game fails a check: {report.problems[0]}")
        try:
            team.publish(game.repo)
        except ValueError as error:
            raise Blocked(f"The finished game does not build: {error}") from error
        team.dismiss("designer")
        with game.change() as state:
            state["stage"] = "done"

    def _plan(self, game: store.Game, team: Team) -> None:
        _doing(game, "The planner divides the work")
        path, most = game.repo / "plan" / "tasks.json", self.settings.limits.tasks
        tasks: list[dict] = []

        def wrong() -> list[str]:
            tasks.clear()
            try:
                tasks.extend(plan.read(path, most))
            except plan.PlanError as error:
                return [str(error)]
            return []

        team.settle("planner", "planner", prompts.PLAN.format(most=most), ["plan/tasks.json"],
                    wrong)
        team.dismiss("planner")
        repo.commit(game.repo, "Plan")
        with game.change() as state:
            state["tasks"] = tasks


def _doing(game: store.Game, what: str) -> None:
    with game.change() as state:
        state["doing"] = what


def _text(text: str) -> str:
    text = text.strip()
    if not text or len(text) > MOST_TEXT:
        raise NotNow(f"Write something, up to {MOST_TEXT} letters.")
    return text
