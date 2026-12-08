#!/usr/bin/env bash
# FireCraft AppImage recipe (M12).
#
# This is a RECIPE, not a gate: `xtask dist --native` produces the
# tar.gz/deb set on the release fleet; the AppImage is assembled by
# whoever releases, on a host where linuxdeploy is present or
# downloadable (its AppImage needs FUSE or --appimage-extract-and-run).
# The repo carries the recipe — never an untested claim of a built
# artifact.
#
# Toolchain (docs/TOOLCHAINS.md): rustup stable, GNU tar,
# linuxdeploy-x86_64.AppImage (pin your download; see TOOLCHAINS.md).
# Run from the repository root.
set -euo pipefail

readonly LINUXDEPLOY="${LINUXDEPLOY:-linuxdeploy-x86_64.AppImage}"
readonly STAGE="dist/appimage-stage"

version() {
    # The workspace version is the single source of truth.
    #
    # The range form (`sed -n '/^\[workspace\.package\]/,/^\[/p'`) stops
    # at the first line of the range — the `[workspace.package]` header
    # itself — and quits before the `version =` line is ever printed, so
    # it yields an empty string and the artifact name below collapses to
    # `firecraft--linux-x86_64.AppImage`. Awk keeps scanning until it
    # sees the version key inside the section.
    awk '
      /^\[workspace\.package\]/ { in_pkg = 1; next }
      /^\[/ { in_pkg = 0 }
      in_pkg && /^version[ \t]*=/ { gsub(/[" ]/, "", $3); print $3; exit }
    ' Cargo.toml
}

readonly VERSION="$(version)"
readonly OUT="FireCraft-${VERSION}-x86_64.AppImage"

echo "==> preflight"
# The desktop entry and the icon are a pair: linuxdeploy resolves
# `Icon=` against the icon theme in the AppDir, and an entry whose
# icon is missing produces an image with no icon rather than an error.
# Checking both here turns a silent packaging defect into a failed
# recipe.
readonly DESKTOP_SOURCE="packaging/desktop/firecraft.desktop"
readonly ICON_SOURCE="assets/icons/hicolor/256x256/apps/firecraft.png"
[ -f "${DESKTOP_SOURCE}" ] || { echo "missing ${DESKTOP_SOURCE}" >&2; exit 1; }
[ -f "${ICON_SOURCE}" ] || { echo "missing ${ICON_SOURCE}" >&2; exit 1; }
grep -q '^Icon=' "${DESKTOP_SOURCE}" ||
    { echo "${DESKTOP_SOURCE} has no Icon= entry" >&2; exit 1; }

echo "==> building release binaries"
cargo build --release --locked -p app -p app-cli

echo "==> staging AppDir"
rm -rf "${STAGE}"
mkdir -p "${STAGE}/usr/bin" \
         "${STAGE}/usr/share/applications" \
         "${STAGE}/usr/share/doc/firecraft"
readonly TARGET_DIR="${CARGO_TARGET_DIR:-target}"
install -m 755 "${TARGET_DIR}/release/firecraft"     "${STAGE}/usr/bin/firecraft"
install -m 755 "${TARGET_DIR}/release/firecraft-cli" "${STAGE}/usr/bin/firecraft-cli"
install -m 644 "${DESKTOP_SOURCE}" \
    "${STAGE}/usr/share/applications/firecraft.desktop"
{
    echo "FireCraft ${VERSION} is licensed under the Apache License, Version 2.0."
    echo
    cat LICENSE
    echo
    cat NOTICE
} > "${STAGE}/usr/share/doc/firecraft/copyright"
mkdir -p "${STAGE}/usr/share/icons/hicolor/256x256/apps"
install -m 644 "${ICON_SOURCE}" \
    "${STAGE}/usr/share/icons/hicolor/256x256/apps/firecraft.png"

# Bundle dlopen'd windowing/XKB libraries that ldd does not see (fixes AppImageHub
# "Library libxkbcommon-x11.so could not be loaded" on minimal Linux/Xvfb hosts).
mkdir -p "${STAGE}/usr/lib"
bundle_dlopen_lib() {
    local soname="$1"
    local base="${soname%.so*}.so"
    local found
    found="$(ldconfig -p 2>/dev/null | awk -v n="${soname}" '$1 == n && $0 ~ /x86-64/ { print $NF; exit }')"
    if [ -z "${found}" ]; then
        found="$(ldconfig -p 2>/dev/null | awk -v n="${base}" '$1 ~ ("^" n) && $0 ~ /x86-64/ { print $NF; exit }')"
    fi
    if [ -n "${found}" ] && [ -f "${found}" ]; then
        cp -L "${found}" "${STAGE}/usr/lib/$(basename "${found}")"
        if [ "$(basename "${found}")" != "${base}" ] && [ ! -e "${STAGE}/usr/lib/${base}" ]; then
            ln -sf "$(basename "${found}")" "${STAGE}/usr/lib/${base}"
        fi
    fi
}
for lib in \
    libxkbcommon-x11.so.0 \
    libxkbcommon.so.0 \
    libwayland-client.so.0 \
    libwayland-egl.so.1 \
    libwayland-cursor.so.0 \
    libEGL.so.1; do
    bundle_dlopen_lib "${lib}"
done

# Ensure AppRun prepends usr/lib so dlopen("libxkbcommon-x11.so") resolves inside the AppImage.
cat > dist/AppRun.custom <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="${HERE}/usr/lib:${LD_LIBRARY_PATH:-}"
exec "${HERE}/usr/bin/firecraft" "$@"
EOF
chmod 755 dist/AppRun.custom

# Icon ships in-tree at assets/icons/hicolor/256x256/apps/firecraft.png —
# an original work drawn for this repo (see docs/ATTRIBUTION.md), not a
# copy from the reference install. linuxdeploy hard-requires an Icon=
# entry in the desktop file (continuous build, 2026-11-06: exits with
# "ERROR: Icon entry missing" and no output image), so the icon is part
# of the recipe contract, not optional decoration.

echo "==> linuxdeploy -> ${OUT}"
cd dist/appimage-stage
rm -f AppRun
"${LINUXDEPLOY}" \
    --appdir . \
    --desktop-file usr/share/applications/firecraft.desktop \
    --custom-apprun ../AppRun.custom \
    --output appimage
mv -f FireCraft-"${VERSION}"-x86_64.AppImage "../../${OUT}" 2>/dev/null || \
    mv -f FireCraft_"${VERSION}"-x86_64.AppImage "../../${OUT}" 2>/dev/null || \
    mv -f FireCraft*.AppImage "../../${OUT}"
cd ../..

echo "==> ${OUT}: $(sha256sum "${OUT}")"
