//! User-facing product labels. Keep branding accurate and test the copy as a shared contract.

pub const PRODUCT_TAGLINE: &str = "Open Source Raster and Vector Graphics Editor";
pub const SHOWCASE_SUBTITLE: &str =
    "Open Source Raster & Vector Graphics Editor · Fireworks-inspired workflow";
pub const SHOWCASE_FILTERS_HEADING: &str = "Live Filters";
pub const ABOUT_VERSION_LABEL: &str = "Open Source Raster and Vector Graphics Editor";
pub const WELCOME_WINDOW_TITLE: &str = "Welcome to FireCraft";
pub const WELCOME_BANNER_LINE: &str = "Fireworks-inspired graphics workflow · FireCraft";

pub fn cli_version_line(version: &str) -> String {
    format!("FireCraft {version} - {PRODUCT_TAGLINE}")
}

/// Development build stamp: package version plus commits since the last tag,
/// e.g. `0.3.19.84`. The git-derived patch is stamped by `app/build.rs`.
pub fn display_version() -> String {
    format!("{}.{}", env!("CARGO_PKG_VERSION"), env!("FIRECRAFT_PATCH"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_labels_describe_fireworks_as_inspiration_not_complete_parity() {
        let labels = [
            PRODUCT_TAGLINE,
            SHOWCASE_SUBTITLE,
            SHOWCASE_FILTERS_HEADING,
            ABOUT_VERSION_LABEL,
            WELCOME_WINDOW_TITLE,
            WELCOME_BANNER_LINE,
        ];

        for label in labels {
            assert!(!label.to_ascii_lowercase().contains("parity"), "{label}");
            assert!(!label.contains("Adobe® Fireworks® CS6"), "{label}");
            assert!(!label.contains("FireCraft Studio"), "{label}");
            assert!(!label.contains("FireCraft CS6"), "{label}");
        }
        let version_line = cli_version_line(env!("CARGO_PKG_VERSION"));
        assert!(version_line.starts_with("FireCraft "));
        assert!(version_line.ends_with(PRODUCT_TAGLINE));
    }

    #[test]
    fn display_version_includes_the_git_patch_stamp() {
        let version = display_version();
        let package = env!("CARGO_PKG_VERSION");
        assert!(version.starts_with(package), "{version}");
        assert!(version.len() > package.len(), "{version}");
        assert!(version[package.len()..].starts_with('.'), "{version}");
    }
}
