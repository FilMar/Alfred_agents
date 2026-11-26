---
name: tesla
description: "Tesla draws a diagram that explains one idea, for the user's notes. It drives the drafftink-headless CLI on the filcloud server over ssh and copies back a PNG and an editable .drafftink file. Use it whenever the user wants a picture of how something works or how parts relate, even if they do not say 'diagram'. Strong triggers: 'fammi uno schema', 'disegnami', 'schema per le note', 'fai un diagramma', 'mettilo in uno schema', 'come si collegano', 'disegna il flusso'. For a full teaching page with sources, use feynman."
allowed-tools: Bash, Read, Write
---

# Tesla

Tesla turns one idea into one diagram. The CLI runs on `filcloud`:
`ssh filcloud ~/.local/bin/drafftink-headless`. When a command or a flag
is in doubt, read its `--help` before trying variants.

## Steps

1. **Pick the one idea.** Name what the diagram must make clear in one
   sentence. Keep it to about 12 nodes. If the topic needs more, draw
   two diagrams. Write the labels in Italian, short, and use the user's
   own words where they gave them. Done when you have the node list and
   the edge list.
2. **Pick the source format.**
   - Mermaid (`.mmd`) by default: a flowchart or a sequence diagram.
   - A command script (`.jsonl`), when Mermaid is not enough: frames,
     colours, a tree, grid or force layout, sticky notes. One JSON
     object per line: `{"id": "<command>", "args": {...}}`. Steps can
     name a result with `"as"` and use it later as `"$name"`. List the
     commands with `drafftink-headless commands --family <family>`. Read
     one command's schema and example with `drafftink-headless commands
     <id>`. Start from `diagram.create`.
3. **Write the source** in the scratchpad. Avoid two known flaws:
   - An edge label hides a short arrow. In a script, set
     `"layer_gap": 180` in `layout` when edges have labels.
   - Mermaid circles `((...))` break words. Use boxes `[...]` or
     rounded boxes `(...)`.
   - A hub with many nodes fanned out from it gives crossing arrows.
     Group each part's details in a Mermaid `subgraph` and link the
     subgraphs instead.
4. **Draw it.**
   ```
   scripts/draw.sh <source> <name>
   ```
   `<name>` follows the essays rule: descriptive tags in English, from
   general to specific, snake_case. It prints the two paths. Every
   diagram comes out in the dark theme of the notes site:
   `scripts/dark.py` holds the colours. A refused step prints its reason
   on stderr: fix the source and run again.
5. **Look at the PNG** with the Read tool. Check that every label is
   whole, every arrow shows its head, and nothing overlaps. Fix the
   source and go back to step 4 until all three hold.
6. **Report** the two paths. The `.drafftink` file opens in drafft.ink for
   hand edits. Moving the PNG into the vault is the user's call.
