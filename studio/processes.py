"""Programs that the studio starts, and ends with all that they have started."""

import os
import pathlib
import signal
import site
import subprocess

# What a worker's program gets to see of this computer's environment.
PASSED_ON = ("SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "COMSPEC", "PATHEXT", "TEMP", "TMP", "TMPDIR",
             "LANG", "NUMBER_OF_PROCESSORS", "PROCESSOR_ARCHITECTURE", "PROGRAMFILES",
             "PROGRAMDATA", "FIREWORKS_API_KEY")


def environment(home: pathlib.Path) -> dict:
    """An environment with a home of its own.

    Two OpenCodes that begin in one home at once fail with "database is locked", and the
    sessions, skills and settings of whoever runs the studio are none of a worker's business.
    """
    passed = {name: os.environ[name] for name in PASSED_ON if name in os.environ}
    user = home / "user"
    user.mkdir(parents=True, exist_ok=True)
    return passed | {
        "PATH": os.environ.get("PATH", ""), "HOME": str(user), "USERPROFILE": str(user),
        "XDG_CONFIG_HOME": str(home / "config"), "XDG_DATA_HOME": str(home / "data"),
        "XDG_STATE_HOME": str(home / "state"), "XDG_CACHE_HOME": str(home / "cache"),
        # Where `pip install` puts Pillow if it may not write elsewhere. The tools need it.
        "PYTHONUTF8": "1", "PYTHONUSERBASE": site.getuserbase(),
    }


def start(command: list[str], folder: pathlib.Path, env: dict, errors) -> subprocess.Popen:
    """Starts a program that `end` can end."""
    group = {} if os.name == "nt" else {"start_new_session": True}
    return subprocess.Popen(command, cwd=folder, env=env, stdin=subprocess.PIPE,
                            stdout=subprocess.PIPE, stderr=errors, **group)


def end(process: subprocess.Popen) -> None:
    """Ends a program and its children."""
    if process.poll() is None:
        if os.name == "nt":
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)],
                           capture_output=True, check=False)
        else:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
    process.wait(timeout=30)


def agents() -> int:
    """How many `opencode run` there are on this computer, whoever started them. A shim and
    the program that it starts count as one."""
    found = _windows() if os.name == "nt" else _linux()
    return sum(1 for parent in found.values() if parent not in found)


def _windows() -> dict[int, int]:
    script = ("Get-CimInstance Win32_Process -Filter \"Name='opencode.exe'\" | "
              "Where-Object { $_.CommandLine -like '* run *' } | "
              "ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId)\" }")
    done = subprocess.run(["powershell", "-NoProfile", "-Command", script],
                          capture_output=True, text=True, check=False, timeout=60)
    pairs = [line.split() for line in done.stdout.splitlines() if line.strip()]
    return {int(own): int(parent) for own, parent in pairs}


def _linux() -> dict[int, int]:
    found = {}
    for folder in pathlib.Path("/proc").glob("[0-9]*"):
        try:
            words = (folder / "cmdline").read_bytes().split(b"\0")
            if any(b"opencode" in word for word in words[:2]) and b"run" in words:
                stat = (folder / "stat").read_text()
                found[int(folder.name)] = int(stat.rsplit(")", 1)[1].split()[1])
        except (OSError, IndexError, ValueError):
            continue  # it ended meanwhile
    return found
