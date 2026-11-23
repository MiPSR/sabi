#!/run/current-system/sw/bin/bash
set -euo pipefail

cargo fmt --check
cargo check --workspace
cargo build -p loader --target x86_64-unknown-uefi --release
cargo build -p kernel --target x86_64-unknown-none --release
cargo check -p userland --lib
