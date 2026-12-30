#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    printf 'Usage: %s <wasm-bindgen-output.wasm>\n' "$0" >&2
    exit 2
fi

wasm_file="$1"
if [[ ! -s "$wasm_file" ]]; then
    printf 'WASM input is missing or empty: %s\n' "$wasm_file" >&2
    exit 1
fi

binaryen_version=133
temp_dir="$(mktemp -d "${TMPDIR:-/tmp}/firecraft-binaryen.XXXXXX")"
output_file="${wasm_file}.optimized"
cleanup() {
    rm -rf -- "$temp_dir"
    rm -f -- "$output_file"
}
trap cleanup EXIT

if [[ "$(uname -s)" == "Linux" && "$(uname -m)" == "x86_64" ]]; then
    archive_sha256=2dc9c7813f5375db93d96ead4b78222fcc3e2677bbb832297af4797782a37489
    archive_url="https://github.com/WebAssembly/binaryen/releases/download/version_${binaryen_version}/binaryen-version_${binaryen_version}-x86_64-linux.tar.gz"
    archive_file="$temp_dir/binaryen-linux.tar.gz"
    curl --fail --location --silent --show-error --retry 3 --retry-delay 1 \
        --retry-all-errors "$archive_url" --output "$archive_file"
    printf '%s  %s\n' "$archive_sha256" "$archive_file" | sha256sum --check --status
    tar --extract --gzip --no-same-owner --file "$archive_file" --directory "$temp_dir"

    wasm_opt="$temp_dir/binaryen-version_${binaryen_version}/bin/wasm-opt"
    version_output="$("$wasm_opt" --version)"
    if [[ "$version_output" != "wasm-opt version ${binaryen_version} (version_${binaryen_version})" ]]; then
        printf 'Unexpected Binaryen version: %s\n' "$version_output" >&2
        exit 1
    fi

    "$wasm_opt" -Oz --enable-bulk-memory --enable-bulk-memory-opt \
        --enable-nontrapping-float-to-int "$wasm_file" --output "$output_file"
else
    archive_sha256=3507aedecef25c46f2889530a7da304677e97122869274125f782b586cb508ab
    archive_url="https://github.com/WebAssembly/binaryen/releases/download/version_${binaryen_version}/binaryen-version_${binaryen_version}-node.tar.gz"
    archive_file="$temp_dir/binaryen-node.tar.gz"
    curl --fail --location --silent --show-error --retry 3 --retry-delay 1 \
        --retry-all-errors "$archive_url" --output "$archive_file"
    printf '%s  %s\n' "$archive_sha256" "$archive_file" | sha256sum --check --status
    tar --extract --gzip --no-same-owner --file "$archive_file" --directory "$temp_dir"

    wasm_opt="$temp_dir/binaryen-version_${binaryen_version}/wasm-opt.js"
    version_output="$(node "$wasm_opt" --version)"
    if [[ "$version_output" != "wasm-opt version ${binaryen_version} (version_${binaryen_version})" ]]; then
        printf 'Unexpected Binaryen version: %s\n' "$version_output" >&2
        exit 1
    fi

    node "$wasm_opt" -Oz --enable-bulk-memory --enable-bulk-memory-opt \
        --enable-nontrapping-float-to-int "$wasm_file" --output "$output_file"
fi
if [[ ! -s "$output_file" ]]; then
    printf 'Binaryen produced an empty WASM output\n' >&2
    exit 1
fi
mv -- "$output_file" "$wasm_file"
