//! Stamps development builds with a patch number derived from git history so
//! the About dialog can show `v0.3.19.<commits since the last tag>` instead of
//! an ambiguous package version. Falls back to the total commit count (and then
//! to 0) when git or tags are unavailable.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout)
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn main() {
    // Always re-stamp: the commit count changes without .git/HEAD changing, so a
    // rerun-if-changed gate would keep serving a stale patch number.
    println!("cargo:rerun-if-changed=build.rs");

    // Total commit count is monotonic, unlike "commits since the last tag" which
    // can go down when a tagged release branch is merged in.
    let patch = git(&["rev-list", "--count", "HEAD"]).unwrap_or_else(|| "0".to_string());
    println!("cargo:rustc-env=FIRECRAFT_PATCH={patch}");

    // Embed the application icon into the Windows PE executable so Explorer,
    // the taskbar, and the installer show the FireCraft logo instead of the
    // generic Rust feather. Build scripts run on the HOST, so we check the
    // TARGET via CARGO_CFG_TARGET_OS at runtime.
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        println!("cargo:rerun-if-changed=assets/firecraft.rc");
        println!("cargo:rerun-if-changed=assets/firecraft.ico");
        let res = embed_resource::compile("assets/firecraft.rc", embed_resource::NONE);
        if let Err(err) = res.manifest_required() {
            panic!("failed to embed Windows icon resource assets/firecraft.rc: {err}");
        }
    }
}
