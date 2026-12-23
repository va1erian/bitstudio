"""Fails when a tracked source file reaches the 500-line limit.

`vendor/` holds unmodified third-party code and is exempt.
"""

import subprocess
import sys

LIMIT = 500
SUFFIXES = (".rs", ".py", ".rv", ".s")


def main() -> int:
    listed = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard"],
        capture_output=True, text=True, check=True,
    ).stdout.splitlines()
    too_long = []
    for path in listed:
        if path.startswith("vendor/") or not path.endswith(SUFFIXES):
            continue
        try:
            with open(path, encoding="utf-8") as source:
                lines = sum(1 for _ in source)
        except FileNotFoundError:
            continue  # deleted but not committed yet
        if lines >= LIMIT:
            too_long.append(f"{path}: {lines} lines")
    print("\n".join(too_long) or "file lengths ok")
    return 1 if too_long else 0


if __name__ == "__main__":
    sys.exit(main())
