#!/usr/bin/env bash
set -euo pipefail

browser_data="${XDG_DATA_HOME:-$HOME/.local/share}/firecraft-browser"
browser_cache="${XDG_CACHE_HOME:-$HOME/.cache}/firecraft-browser"
browser_bin="$browser_cache/firefox-1572/firefox/firefox"
install_dir="${browser_data}/agent-browser"
script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
lightpanda_download="${browser_data}/lightpanda-x86_64-linux.download"
lightpanda_bin="${HOME}/.local/bin/lightpanda"

command -v npm >/dev/null 2>&1 || { echo "npm is required" >&2; exit 1; }
command -v npx >/dev/null 2>&1 || { echo "npx is required" >&2; exit 1; }

mkdir -p "$install_dir" "$browser_cache" "${HOME}/.local/bin"
npm install --prefix "$install_dir" --no-save --no-package-lock agent-browser@0.45.1

if [[ ! -x "$browser_bin" ]]; then
  PLAYWRIGHT_BROWSERS_PATH="$browser_cache" \
    npx --yes playwright@1.65.2 install firefox
fi

curl --fail --location --retry 2 \
  https://github.com/lightpanda-io/browser/releases/download/1.0.10/lightpanda-x86_64-linux \
  --output "$lightpanda_download"
printf '%s  %s\n' \
  72b2d02b9deddbd168e9aef5ee57636fd016585413d26f6d5846d48944343e82 \
  "$lightpanda_download" | sha256sum --check --status
install -m 755 "$lightpanda_download" "$lightpanda_bin"
rm -f "$lightpanda_download"

install -m 755 "$script_dir/firecraft-firefox-webgl" "${HOME}/.local/bin/firecraft-firefox-webgl"
install -m 755 "$script_dir/firecraft-browser" "${HOME}/.local/bin/firecraft-browser"

echo "Installed firecraft-browser at ${HOME}/.local/bin/firecraft-browser"
echo "Firefox capture backend: ${browser_bin}"
echo "Lightpanda semantic backend: ${lightpanda_bin}"
echo "Add ${HOME}/.local/bin to PATH if it is not already present."
