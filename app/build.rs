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
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/tags");

    let total = git(&["rev-list", "--count", "HEAD"]).unwrap_or_else(|| "0".to_string());
    let patch = git(&["describe", "--tags", "--abbrev=0"])
        .and_then(|tag| git(&["rev-list", "--count", &format!("{tag}..HEAD")]))
        .unwrap_or(total);
    println!("cargo:rustc-env=FIRECRAFT_PATCH={patch}");
}
