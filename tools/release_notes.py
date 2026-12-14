#!/usr/bin/env python3
"""Release text: every CHANGELOG.md section since the last release, newest first.

    python tools/release_notes.py VERSION [LAST_RELEASED]

Prints the sections newer than LAST_RELEASED up to VERSION (without LAST_RELEASED: VERSION
alone). "Coming next" appears once, from the newest section that has it.
"""

import re
import sys
from pathlib import Path


def number(version):
    return tuple(int(p) for p in version.lstrip("v").split("."))


def notes(changelog, version, last=None):
    top = number(version)
    low = number(last) if last else None
    out, planned = [], False
    for section in re.split(r"(?m)^(?=## )", changelog):
        head = re.match(r"## \[([\d.]+)\]", section)
        if not head:
            continue
        v = number(head.group(1))
        if not (low < v <= top if low else v == top):
            continue
        parts = re.split(r"(?m)^(?=### )", section.rstrip())
        kept = []
        for part in parts:
            if part.startswith("### Coming next"):
                if planned:
                    continue
                planned = True
            kept.append(part.rstrip())
        out.append("\n\n".join(kept))
    return "\n\n".join(out)


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    log = (Path(__file__).resolve().parent.parent / "CHANGELOG.md").read_text(encoding="utf-8")
    text = notes(log, sys.argv[1], sys.argv[2] if len(sys.argv) == 3 and sys.argv[2] else None)
    if not text:
        sys.exit(f"no CHANGELOG.md section for {sys.argv[1]}")
    sys.stdout.reconfigure(encoding="utf-8")
    print(text)
