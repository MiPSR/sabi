#!/run/current-system/sw/bin/bash
set -euo pipefail

cargo fmt --check
cargo check --workspace

if [[ "${SABI_RUN_MIRI:-0}" == "1" ]] && command -v cargo-miri >/dev/null 2>&1; then
  cargo miri test --workspace
fi

if [[ "${SABI_RUN_KANI:-0}" == "1" ]] && command -v cargo-kani >/dev/null 2>&1; then
  cargo kani --workspace
fi
