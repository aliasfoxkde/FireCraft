#!/usr/bin/env bash
# Run FireCraft's canonical root plus standalone-app coverage ratchet.
#
# This entry point is used by the shared harness `cargo-coverage` profile.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

case "${1:-gate}" in
  gate)
    exec cargo run --offline -p xtask -- coverage
    ;;
  *)
    echo "usage: scripts/coverage-gate.sh [gate]" >&2
    exit 2
    ;;
esac
