#!/usr/bin/env bash
# Self-test for the packaging helpers (CT-46) — version.sh, package-linux.sh,
# package-macos.sh and package-windows.sh.
#
# The packaging helpers are the last step before a release artifact ships, so
# two contracts must hold on every host:
#
#   1. One version source. Every helper reads the version from
#      scripts/version.sh, which reads app/Cargo.toml. No helper may carry
#      its own copy of the version.
#   2. Fail closed. A helper given a missing executable, or run on the wrong
#      platform, must refuse with a diagnosis rather than package something
#      wrong or silently succeed.
#
# The platform-gated helpers (macOS, Windows) cannot be fully exercised off
# their target platform, so this sweep tests the gates that fire first and the
# version contract, which are deterministic on any host.
#
# Usage: bash scripts/package-scripts-selftest.sh
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

failures=0
passed=0

ok() {
  printf 'ok   %s\n' "$1"
  passed=$((passed + 1))
}

bad() {
  printf 'FAIL %s\n' "$1" >&2
  shift
  for line in "$@"; do
    printf '     %s\n' "$line"
  done
  failures=$((failures + 1))
}

# --- 1. one version source ------------------------------------------------
# version.sh must print exactly the version in app/Cargo.toml, and every
# packaging helper must source it (no hardcoded version literals).
cargo_version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/app/Cargo.toml" | head -1)"
script_version="$(bash "$root/scripts/version.sh")"
if [ -n "$cargo_version" ] && [ "$script_version" = "$cargo_version" ]; then
  ok "version.sh prints the app/Cargo.toml version ($script_version)"
else
  bad "version.sh prints the app/Cargo.toml version" \
    "version.sh='$script_version' Cargo.toml='$cargo_version'"
fi

# No packaging helper may hardcode a version literal; they must call version.sh.
hardcoded=0
for helper in package-linux.sh package-macos.sh package-windows.sh; do
  if grep -qE 'version="[0-9]+\.[0-9]+\.[0-9]+' "$root/scripts/$helper"; then
    bad "$helper hardcodes a version literal" "expected it to call version.sh"
    hardcoded=$((hardcoded + 1))
  fi
done
if [ "$hardcoded" -eq 0 ]; then
  ok "no packaging helper hardcodes a version literal"
fi

# --- 2. fail closed: missing executable -----------------------------------
# A missing executable must be refused with a diagnosis, before any packaging.
expect_fail() {
  local script=$1 label=$2 needle=$3
  shift 3
  local out status
  out=$(bash "$script" "$@" 2>&1)
  status=$?
  if [ "$status" -eq 0 ]; then
    bad "$label" "exited 0, expected a refusal"
    return
  fi
  if ! printf '%s' "$out" | grep -q "$needle"; then
    bad "$label" "refused without '$needle'" "$out"
    return
  fi
  ok "$label"
}

expect_fail "$root/scripts/package-linux.sh" \
  "package-linux.sh refuses a missing executable" "missing executable" \
  "$root/definitely-not-a-real-firecraft-binary"
expect_fail "$root/scripts/package-windows.sh" \
  "package-windows.sh refuses a missing executable" "missing executable" \
  "$root/definitely-not-a-real-firecraft.exe"

# --- 3. fail closed: wrong platform ---------------------------------------
# package-macos.sh must refuse to run off macOS, before touching any tooling.
if [ "$(uname -s)" != "Darwin" ]; then
  expect_fail "$root/scripts/package-macos.sh" \
    "package-macos.sh refuses a non-macOS host" "must run on macOS" \
    "$root/README.md" "$root/app/dist"
else
  ok "package-macos.sh platform gate skipped (running on macOS)"
fi

if [ "$failures" -ne 0 ]; then
  printf '%s of %s self-test case(s) failed\n' "$failures" "$((passed + failures))" >&2
  exit 1
fi
printf 'all %s self-test cases passed\n' "$passed"
