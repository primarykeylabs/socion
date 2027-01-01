#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
find crates -type f -name '*.rs' -exec sh scripts/size.sh {} +
cargo fmt --all -- --check

# Integration tests get ten extra lines for arrangement and assertions.
cargo clippy --workspace --lib --bins --examples --locked -- -D warnings
config="$PWD/target/test-lints"
mkdir -p "$config"
sed 's/^too-many-lines-threshold = 40$/too-many-lines-threshold = 50/' clippy.toml > "$config/next.$$"
if cmp -s "$config/next.$$" "$config/clippy.toml"; then
    rm "$config/next.$$"
else
    mv "$config/next.$$" "$config/clippy.toml"
fi
CLIPPY_CONF_DIR="$config" cargo clippy --target-dir "$config" --workspace --tests --benches --locked -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --locked --no-deps
git diff --check
git diff --cached --check
