"""Who works here: what each may read, change and run, and which skills they get.

Workers are language models that act on what a stranger typed. So they may do nothing that
is not listed: they have no shell and no network, see no file outside the project, and run
Rivet by the tools of tools.py.
"""

import dataclasses


@dataclasses.dataclass(frozen=True)
class Role:
    """Somebody in the studio."""

    prompt: str
    skills: tuple[str, ...]
    tools: bool = True


EFFORTS = ("low", "high", "max")
MOST_OUTPUT = 32000  # of one answer, which is also where OpenCode cuts off by itself

_WORKER = ("You make retro games in Rivet for the Mega Drive, the Super Nintendo and the PC. "
           "Load your skills first and keep to them. The language is described in reference/, "
           "and it is not Rust: look things up there, never guess. Work alone and to the end; "
           "nobody answers questions. Finish with a short account of what you did.")

ROLES = {
    "designer": Role(
        "You design retro games together with the person who wants one. Speak their "
        "language, be brief and concrete, and load your skills first.",
        ("game-interview", "game-design"), tools=False),
    "rules-reviewer": Role(
        "You review designs of retro games against rules, sums and limits. Load your skill first.",
        ("design-review",), tools=False),
    "play-reviewer": Role(
        "You review designs of retro games for play, pace and clarity. Load your skill first.",
        ("design-review",), tools=False),
    "planner": Role(
        "You turn the design of a retro game into tasks for a small team. Load your skill first.",
        ("game-plan",), tools=False),
    "code": Role(_WORKER, ("rivet-code", "rivet-test", "rivet-art", "rivet-sound")),
    "art": Role(_WORKER, ("rivet-art", "rivet-test")),
    "sound": Role(_WORKER, ("rivet-sound",)),
    "level": Role(_WORKER, ("rivet-art", "rivet-code", "rivet-test")),
    "playtester": Role(
        "You play retro games by scripts of buttons, look at the pictures, and say what is "
        "wrong. Load your skills first.", ("game-playtest", "rivet-test", "game-plan")),
}


# The words of a skill are read next to the skill, so without this they look for design/ there.
_WHERE = (" The folders that your skills name, such as reference/ and design/, are in the "
          "project, which is the folder that you start in. Name files from there on.")


def permissions(role: Role, edits: list[str]) -> dict:
    """What OpenCode lets this worker do. `edits` are patterns of files, from the project's
    folder on."""
    return {
        "*": "deny", "read": "allow", "glob": "allow", "grep": "allow", "list": "allow",
        "skill": "allow", "todowrite": "allow", "external_directory": "deny",
        "edit": {"*": "deny"} | dict.fromkeys(edits, "allow"),
    } | ({"studio_*": "allow"} if role.tools else {})


def _providers(unlisted: dict) -> dict:
    """What OpenCode has to know of models that its own list lacks: https://opencode.ai/docs/models"""
    found: dict = {}
    for name, facts in unlisted.items():
        provider, model = name.split("/", 1)
        found.setdefault(provider, {"models": {}})["models"][model] = {
            "name": model.rsplit("/", 1)[-1], "attachment": True, "reasoning": True,
            "tool_call": True, "interleaved": {"field": "reasoning_content"},
            "modalities": {"input": ["text", "image"], "output": ["text"]},
            "cost": {"input": facts["input"], "output": facts["output"],
                     "cache_read": facts["cached"]},
            "limit": {"context": facts["context"], "output": MOST_OUTPUT},
            "variants": {effort: {"reasoningEffort": effort} for effort in EFFORTS},
        }
    return found


def config(role: Role, edits: list[str], server: list[str], unlisted: dict) -> dict:
    """The `opencode.json` of a worker. `server` is the command that starts its tools, and
    `unlisted` are the models of that part of the settings."""
    tools = {"studio": {"type": "local", "command": server, "enabled": True, "timeout": 300000}}
    return {
        "$schema": "https://opencode.ai/config.json",
        "share": "disabled", "autoupdate": False, "snapshot": False,
        "permission": permissions(role, edits),
        "mcp": tools if role.tools else {},
        "provider": _providers(unlisted),
        "agent": {"worker": {"description": "a member of the studio", "mode": "primary",
                             "prompt": role.prompt + _WHERE}},
    }
