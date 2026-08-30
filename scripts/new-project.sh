#!/usr/bin/env bash
# Scaffold a new chapter project. Writes no Rust.
# usage: ./scripts/new-project.sh <chapter-number> <project-name>
#    eg: ./scripts/new-project.sh 4 borrow-audit
set -euo pipefail

[ $# -eq 2 ] || { echo "usage: $0 <chapter-number> <project-name>" >&2; exit 1; }

CH="$1"
NAME="$2"
DIR="projects/$(printf '%02d' "$CH")-${NAME}"

[ -e "$DIR" ] && { echo "$DIR already exists" >&2; exit 1; }

mkdir -p "$DIR/src" "$DIR/tests"
: > "$DIR/src/lib.rs"
touch "$DIR/tests/.gitkeep"

sed "s/__CRATE__/${NAME}/" templates/Cargo.toml.tmpl > "$DIR/Cargo.toml"
sed "s/__CH__/${CH}/; s/__NAME__/${NAME}/" templates/project-README.md \
  > "$DIR/README.md"

echo "created $DIR   crate: ${NAME}"
echo "next: write the spec in $DIR/README.md, then update the index in README.md"
