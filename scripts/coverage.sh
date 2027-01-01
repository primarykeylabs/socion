#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

# Instrument once and reuse the same profiles for both package reports.
cargo llvm-cov --workspace --locked --summary-only --fail-under-lines 90
cargo llvm-cov report -p socion --summary-only --fail-under-lines 95
cargo llvm-cov report -p socion-host --summary-only --fail-under-lines 85
