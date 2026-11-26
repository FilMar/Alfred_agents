#!/usr/bin/env bash
# desc: draw a diagram on filcloud from a Mermaid file (.mmd) or a command script (.jsonl), then copy <name>.png and <name>.drafftink into $DIAGRAM_DIR
# usage: draw.sh <source.mmd|source.jsonl> <name>
set -euo pipefail

die() { echo "draw.sh: $*" >&2; exit 2; }

(($# == 2)) || die "usage: draw.sh <source.mmd|source.jsonl> <name>"
src=$1
name=$2
[[ -f $src ]] || die "no such file: $src"
[[ $name =~ ^[a-z0-9_]+$ ]] || die "name must be snake_case, lowercase: $name"

readonly host=filcloud
# A plain `ssh host cmd` does not put ~/.local/bin on PATH.
readonly bin='~/.local/bin/drafftink-headless'
out_dir=${DIAGRAM_DIR:-$HOME/git_projects/essays/_temp}
[[ -d $out_dir ]] || die "no such folder: $out_dir (set DIAGRAM_DIR)"

case $src in
    *.mmd) build="$bin convert src out.drafftink --from mermaid" ;;
    *.jsonl) build="$bin run src --batch --seed 1 --out out.drafftink" ;;
    *) die "source must end in .mmd or .jsonl: $src" ;;
esac

remote=$(ssh "$host" mktemp -d)
trap 'ssh "$host" rm -rf "$remote"' EXIT

scp -q "$src" "$host:$remote/src"
# The step results and the refusals go to stderr, so the caller sees them.
ssh "$host" "cd $remote && $build >&2 && $bin convert out.drafftink out.png >&2"
scp -q "$host:$remote/out.drafftink" "$out_dir/$name.drafftink"
scp -q "$host:$remote/out.png" "$out_dir/$name.png"
echo "$out_dir/$name.png"
echo "$out_dir/$name.drafftink"
