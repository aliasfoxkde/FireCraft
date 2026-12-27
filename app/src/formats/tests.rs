use super::*;
use crate::doc::GradientKind;
use eframe::egui::Color32;

/// Golden-file comparison. Normalization is limited to line endings and trailing whitespace,
/// so real output changes still fail. Regenerate intentionally with `UPDATE_GOLDEN=1 cargo test`.
pub fn normalized(text: &str) -> String {
    let mut out: String = text
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    out.push('\n');
    out
}

pub fn golden_doc() -> Document {
    let mut doc = Document::new(64.0, 48.0);
    let rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(4.0, 4.0),
            max: Vec2::new(60.0, 44.0),
            corner_radius: 3.0,
            filled: true,
        },
        Some(Color32::from_rgb(232, 163, 61)),
        Some(Color32::from_rgb(20, 20, 20)),
    );
    doc.page_mut().layers[0].objects.push(rect);
    doc
}

pub fn assert_golden(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, normalized(actual)).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "golden {} unreadable ({e}); set UPDATE_GOLDEN=1",
            path.display()
        )
    });
    assert_eq!(
        normalized(actual),
        normalized(&expected),
        "{} drifted",
        path.display()
    );
}

