use super::*;

pub(super) fn img2svg_controls(ui: &mut Ui, app: &mut FireCraft) {
    if !app
        .code_workspace
        .extension_enabled("org.firecraft.img2svg")
    {
        return;
    }
    ui.horizontal(|ui| {
        if ui
            .small_button("img2svg Studio…")
            .on_hover_text("Open the interactive img2svg Raster-to-Vector vectorizer window")
            .clicked()
        {
            app.show_img2svg_studio = true;
        }
        if ui
            .small_button("Quick Trace")
            .on_hover_text("Immediately trace this bitmap with current img2svg settings")
            .clicked()
        {
            let opts = app.img2svg_options;
            app.trace_selected_bitmap_to_vector(opts);
        }
    });
}
