#!/usr/bin/env python3
# desc: recolor a .drafftink file in place to the dark theme of the notes site (Catppuccin Mocha)
# usage: dark.py <file.drafftink>
# drafftink-headless style.set does not reach the labels bound to shapes, so this edits the JSON.
import json
import sys

BACKGROUND = "#1e1e2e"
TEXT = "#cdd6f4"
ARROW = "#94e2d5"
NODE = ("#89b4fa", "#313244")  # stroke, fill of a shape with a label
FRAME = ("#6c7086", "#181825")  # stroke, fill of a shape without a label


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: dark.py <file.drafftink>")
    path = sys.argv[1]
    with open(path) as f:
        doc = json.load(f)
    doc["background"] = BACKGROUND
    elements = doc["elements"]
    labelled = {e["kind"].get("container_id") for e in elements if e["kind"]["type"] == "text"}
    for e in elements:
        kind, style = e["kind"]["type"], e["style"]
        if kind == "text":
            style["stroke_color"] = TEXT
        elif kind in ("arrow", "line"):
            style["stroke_color"] = ARROW
        else:
            style["stroke_color"], style["fill_color"] = NODE if e["id"] in labelled else FRAME
    with open(path, "w") as f:
        json.dump(doc, f, indent=1)


if __name__ == "__main__":
    main()
