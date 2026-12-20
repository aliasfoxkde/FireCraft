#!/usr/bin/env bash
# Verify every maintained Cargo workspace can resolve without changing its lockfile.
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
manifests=(
  "${repo_root}/Cargo.toml"
  "${repo_root}/app/Cargo.toml"
  "${repo_root}/fuzz/Cargo.toml"
)

for manifest in "${manifests[@]}"; do
  if [[ ! -f "${manifest}" ]]; then
    printf 'missing Cargo manifest: %s\n' "${manifest}" >&2
    exit 1
  fi
  lockfile="$(dirname -- "${manifest}")/Cargo.lock"
  if [[ ! -f "${lockfile}" ]]; then
    printf 'missing lockfile for %s: %s\n' "${manifest}" "${lockfile}" >&2
    exit 1
  fi
  printf 'Checking locked dependency resolution: %s\n' "${manifest#"${repo_root}/"}"
  cargo metadata --format-version 1 --manifest-path "${manifest}" --locked >/dev/null
done

printf 'All maintained Cargo lockfiles resolve without modification.\n'
