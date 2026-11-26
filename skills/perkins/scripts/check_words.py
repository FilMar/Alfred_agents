#!/usr/bin/env python3
# desc: Compare a chapter before and after a review pass and list every word that changed.
# usage: check_words.py <before.md> <after.md>
"""Guard for the reviewer: the author's words must stay the same.

Review notes, accents, apostrophes, capitals, quotes, punctuation and line
breaks are ignored. Every other difference is printed.

Exit: 0 no word changed, 1 words changed, 2 bad arguments.
"""
import difflib
import re
import sys
import unicodedata
from pathlib import Path

NOTE_LINE = re.compile(r"^\s*<!-- [SA]: .*-->\s*$")
CONTEXT = 3


def words(path: Path) -> list[str]:
    lines = [ln for ln in path.read_text().splitlines() if not NOTE_LINE.match(ln)]
    text = unicodedata.normalize("NFD", "\n".join(lines).lower())
    text = "".join(ch for ch in text if not unicodedata.combining(ch))
    return re.findall(r"[a-z0-9]+", text)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: check_words.py <before.md> <after.md>", file=sys.stderr)
        return 2
    before, after = (Path(arg) for arg in sys.argv[1:])
    for path in (before, after):
        if not path.is_file():
            print(f"not a file: {path}", file=sys.stderr)
            return 2

    old, new = words(before), words(after)
    changes = [
        op for op in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes()
        if op[0] != "equal"
    ]
    if not changes:
        print("no word changed")
        return 0
    for _, i1, i2, j1, j2 in changes:
        lead = " ".join(old[max(0, i1 - CONTEXT):i1])
        print(f"...{lead} [{' '.join(old[i1:i2])}] -> [{' '.join(new[j1:j2])}]")
    print(f"{len(changes)} change(s)")
    return 1


if __name__ == "__main__":
    sys.exit(main())
