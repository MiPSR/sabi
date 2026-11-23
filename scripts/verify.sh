#!/run/current-system/sw/bin/bash
set -e

echo "Verifying build..."
cargo build --target x86_64-unknown-none

echo "Verifying lint..."
cargo fmt --check

echo "Verifying types..."
cargo check --target x86_64-unknown-none

echo "Verification complete."
