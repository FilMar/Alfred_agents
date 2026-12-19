#!/usr/bin/env python3
# desc: count the lines added outside the agreed todo lines and compare them with the tetto in spec.json
# usage: check_budget.py [--spec <file>] [--agreed <file>]
"""Exit 1 when the work added more not-agreed lines than the tetto allows.
It reuses code_view.py: a row of kind "extra" is a line the user never saw."""
import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TETTO_DEFAULT = 50


def main() -> None:
    parser = argparse.ArgumentParser(allow_abbrev=False)
    parser.add_argument("--spec", type=Path, default=Path("spec.json"))
    parser.add_argument("--agreed", type=Path, default=Path("concordato.json"))
    args = parser.parse_args()
    view = subprocess.run(  # noqa: S603
        [str(HERE / "code_view.py"), "--spec", str(args.spec), "--agreed", str(args.agreed)],
        capture_output=True,
        text=True,
        check=True,
    )
    spec = json.loads(view.stdout)
    extra = sum(r.get("k") == "extra" for f in spec["vista"]["file"] for r in f["rows"])
    tetto = json.loads(args.spec.read_text()).get("tetto", TETTO_DEFAULT)
    print(f"check_budget: {extra} not-agreed lines, tetto {tetto}")
    if extra > tetto:
        print("check_budget: over the tetto: stop and show the user", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
