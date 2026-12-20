#!/usr/bin/env bash
set -euo pipefail

readonly trunk_version="0.22.2"
readonly trunk_archive="trunk-x86_64-unknown-linux-gnu.tar.gz"
readonly trunk_sha256="26fca8a9952e46cd7d8b8b9a2e2c1786c090fc14b8e10b6678ab4d0f9f1a385f"
readonly trunk_url="https://github.com/trunk-rs/trunk/releases/download/v${trunk_version}/${trunk_archive}"

if [[ "$(uname -s)" != "Linux" || "$(uname -m)" != "x86_64" ]]; then
  printf 'Unsupported platform for pinned Trunk installer: %s/%s\n' "$(uname -s)" "$(uname -m)" >&2
  exit 1
fi

cargo_home="${CARGO_HOME:-${HOME:?HOME must be set}/.cargo}"
install_dir="${cargo_home}/bin"
mkdir -p "$install_dir"
if [[ -x "${install_dir}/trunk" ]] && [[ "$("${install_dir}/trunk" --version)" == "trunk ${trunk_version}" ]]; then
  exit 0
fi

work_dir="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/firecraft-trunk.XXXXXX")"
trap 'rm -rf -- "$work_dir"' EXIT
archive_path="${work_dir}/${trunk_archive}"
curl --fail --location --retry 3 --retry-delay 2 --output "$archive_path" "$trunk_url"
printf '%s  %s\n' "$trunk_sha256" "$archive_path" | sha256sum --check --status
tar --extract --gzip --file "$archive_path" --directory "$work_dir"
actual_version="$("${work_dir}/trunk" --version)"
if [[ "$actual_version" != "trunk ${trunk_version}" ]]; then
  printf 'Expected trunk %s, got: %s\n' "$trunk_version" "$actual_version" >&2
  exit 1
fi
install --mode=0755 "${work_dir}/trunk" "${install_dir}/trunk"
"${install_dir}/trunk" --version
