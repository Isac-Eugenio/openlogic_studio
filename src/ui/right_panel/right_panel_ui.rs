use egui::{InnerResponse, Ui};

use crate::ui::app::app::StudioApp;

pub struct RightPanelUi<'a> {
    studio_app: &'a mut StudioApp,
}

impl<'a> RightPanelUi<'a> {
    pub fn new(studio: &'a mut StudioApp) -> Self {
        Self { studio_app: studio }
    }

    pub fn ui(&mut self, ui: &mut Ui) -> InnerResponse<()> {
        let target_chip = self.studio_app.get_target().chip;
        let tags_count = self.studio_app.get_tags().len();
        let rungs_count = self.studio_app.get_rungs().len();

        egui::Panel::right("left_panel")
            .resizable(true)
            .default_size(260.0)
            .min_size(180.0)
            .show(ui, |ui| {
                let total = ui.available_height().max(120.0);
                let min_props = 80.0;
                let min_items = 80.0;
                let splitter_h = 6.0;

                // Items (topo)
                StudioApp::pane_title_bar(ui, "Itens", self.studio_app.get_show_items_mut());
                let items_h = if self.studio_app.get_show_items() {
                    self.studio_app
                        .get_items_height()
                        .clamp(min_items, total - min_props - splitter_h - 40.0)
                } else {
                    0.0
                };

                if self.studio_app.get_show_items() {
                    egui::ScrollArea::vertical()
                        .id_salt("items_scroll")
                        .max_height(items_h)
                        .show(ui, |ui| {
                            ui.label("• Contato NA");
                            ui.label("• Contato NF");
                            ui.label("• Bobina");
                            ui.label("• Set");
                            ui.label("• Reset");
                            ui.label("• Equal");
                            ui.label("• NotEqual");
                        });

                    // splitter
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), splitter_h),
                        egui::Sense::drag(),
                    );
                    if response.dragged() {
                        let delta_y = response.drag_delta().y;
                        *self.studio_app.get_items_height_mut() += delta_y;
                    }
                    if response.hovered() || response.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    }
                    let color = if response.dragged() || response.hovered() {
                        ui.visuals().widgets.active.bg_fill
                    } else {
                        ui.visuals().widgets.noninteractive.bg_stroke.color
                    };
                    ui.painter().hline(
                        rect.x_range(),
                        rect.center().y,
                        egui::Stroke::new(1.0, color),
                    );
                }

                // Propriedades (fundo)
                StudioApp::pane_title_bar(
                    ui,
                    "Propriedades",
                    self.studio_app.get_show_properties_mut(),
                );
                if self.studio_app.get_show_properties() {
                    egui::ScrollArea::vertical()
                        .id_salt("props_scroll")
                        .show(ui, |ui| {
                            ui.label("Selecione um elemento para ver suas propriedades.");
                            ui.separator();
                            ui.label(format!("Tags: {tags_count}"));
                            ui.label(format!("Rungs: {rungs_count}"));
                            ui.label(format!("Target: {target_chip:?}"));
                        });
                }
            })
    }
}
