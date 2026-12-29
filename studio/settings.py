"""What can be set, and where things are on this computer."""

import dataclasses
import os
import pathlib
import shutil
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent


class SettingsError(Exception):
    """A setting, or a program that is needed, is missing or wrong."""


@dataclasses.dataclass(frozen=True)
class Limits:
    """How much a game may take. `studio.toml` says what each means."""

    workers: int
    all_agents: int
    rounds: int
    playtests: int
    tasks: int
    turn_minutes: float
    silent_seconds: float
    budget_dollars: float


@dataclasses.dataclass(frozen=True)
class Settings:
    """Everything the studio needs to know about its surroundings."""

    games: pathlib.Path
    models: dict
    limits: Limits
    efforts: dict = dataclasses.field(default_factory=dict)
    unlisted: dict = dataclasses.field(default_factory=dict)

    def model(self, role: str) -> str:
        """The model that works in a role."""
        return self.models.get(role, self.models["default"])


def games_folder() -> pathlib.Path:
    """Where games are made. Never in the repository, whose tests build every example."""
    chosen = os.environ.get("STUDIO_GAMES")
    return pathlib.Path(chosen).resolve() if chosen else pathlib.Path.home() / "BitStudio games"


def load(games: pathlib.Path | None = None) -> Settings:
    """Reads `studio.toml`, and over it the file that STUDIO_CONFIG names."""
    data = _read(HERE / "studio.toml")
    if other := os.environ.get("STUDIO_CONFIG"):
        for part, values in _read(pathlib.Path(other)).items():
            if part not in data or not isinstance(values, dict):
                raise SettingsError(f"{other}: there is no part [{part}]")
            data[part].update(values)
    return Settings(games or games_folder(), _models(data["models"]), _limits(data["limits"]),
                    _efforts(data["efforts"]), _unlisted(data["unlisted"]))


def _read(path: pathlib.Path) -> dict:
    try:
        return tomllib.loads(path.read_text("utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise SettingsError(f"cannot read {path}: {error}") from error


def _models(values: dict) -> dict:
    if not all(isinstance(name, str) and name for name in values.values()):
        raise SettingsError("[models] holds names of models")
    return values


def _efforts(values: dict) -> dict:
    if set(values) != {"talk", "work", "make"} or not all(isinstance(v, str) for v in values.values()):
        raise SettingsError("[efforts] has the texts `talk`, `work` and `make`")
    return values


def _unlisted(values: dict) -> dict:
    for name, facts in values.items():
        numbers = isinstance(facts, dict) and set(facts) == {"input", "cached", "output", "context"}
        if "/" not in name or not numbers or not all(
                type(number) in (int, float) and number >= 0 for number in facts.values()):
            raise SettingsError(f"[unlisted] {name}: PROVIDER/MODEL needs the numbers input, "
                                "cached, output and context")
    return values


def _limits(values: dict) -> Limits:
    names = {field.name for field in dataclasses.fields(Limits)}
    if unknown := set(values) - names:
        raise SettingsError(f"[limits] has no setting {', '.join(sorted(unknown))}")
    for name, value in values.items():
        if isinstance(value, bool) or not isinstance(value, (int, float)) or value <= 0:
            raise SettingsError(f"[limits] {name} is a number above 0")
    return Limits(**values)


def rivet_program() -> pathlib.Path:
    """The `rivet` that goes with this repository. One from elsewhere may speak an older
    language than the documents that the workers read."""
    name = "rivet.exe" if os.name == "nt" else "rivet"
    chosen = os.environ.get("STUDIO_RIVET")
    places = [pathlib.Path(chosen)] if chosen else [
        ROOT / "target" / profile / name for profile in ("release", "debug")]
    for place in places:
        if place.is_file():
            return place.resolve()
    raise SettingsError("there is no rivet: cargo build --release -p rivet-cli -p rivet-player")


def opencode_program() -> str:
    """Where OpenCode is."""
    found = shutil.which("opencode")
    if not found:
        raise SettingsError("OpenCode is not installed: https://opencode.ai/docs")
    return found
