#!/usr/bin/env bash
# Unified quality gate for rune-components (see docs/maintenance-plan.md §6).
# Usage: bash scripts/check.sh   (works from any directory; requires cargo, node, Git Bash / POSIX shell)
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n== %s ==\n' "$1"; }

step "1/6 cargo test --workspace"
cargo test --workspace

step "2/6 cargo check -p rune-tokens --features kit"
cargo check -p rune-tokens --features kit

step "3/6 cargo check --workspace --all-targets"
cargo check --workspace --all-targets

step "4/6 cargo build -p rune-gallery"
cargo build -p rune-gallery

step "5/6 gallery interaction regression (examples/gallery/check.mjs)"
node examples/gallery/check.mjs

step "6/6 website checks (cargo test -p rune-website + headless scene)"
cargo test -p rune-website
cargo run -p rune-website -- --scene components --tree target/snaps/website-components.json

printf '\nAll checks passed.\n'
