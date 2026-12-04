//! User-facing product labels. Keep branding accurate and test the copy as a shared contract.

pub const PRODUCT_TAGLINE: &str = "Open Source Raster and Vector Graphics Editor";
pub const SHOWCASE_SUBTITLE: &str =
    "Open Source Raster & Vector Graphics Editor · Fireworks-inspired workflow";
pub const SHOWCASE_FILTERS_HEADING: &str = "Live Filters";
pub const ABOUT_VERSION_LABEL: &str = "Open Source Raster and Vector Graphics Editor";
pub const WELCOME_WINDOW_TITLE: &str = "Welcome to FireCraft";
pub const WELCOME_BANNER_LINE: &str = "Fireworks-inspired graphics workflow · FireCraft";

pub fn cli_version_line(version: &str) -> String {
    format!("FireCraft {version} — {PRODUCT_TAGLINE}")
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
}
