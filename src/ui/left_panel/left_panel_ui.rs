use egui::{InnerResponse, Ui};

use crate::ui::app::app::StudioApp;

pub struct LeftPanelUi<'a> {
    studio_app: &'a mut StudioApp,
}

impl<'a> LeftPanelUi<'a> {
    pub fn new(studio: &'a mut StudioApp) -> Self {
        Self { studio_app: studio }
    }


     pub fn ui(&mut self, ui: &mut Ui) -> InnerResponse<()> {
        let tags: std::vec::Vec<_> = self.studio_app.get_tags().to_vec();

        egui::Panel::left("right_panel")
            .resizable(true)
            .default_size(220.0)
            .min_size(160.0)
            .show(ui, |ui| {
                StudioApp::pane_title_bar(ui, "Projeto", self.studio_app.get_show_project_mut());
                if self.studio_app.get_show_project() {
                    egui::ScrollArea::vertical()
                        .id_salt("project_scroll")
                        .show(ui, |ui| {
                            ui.collapsing("Projeto", |ui| {
                                ui.label("main (programa)");
                                ui.collapsing("Tags", |ui| {
                                    for tag in &tags {
                                        if ui.label(format!(
                                            "{}: {} ({:?})",
                                            tag.id, tag.name, tag.data_type
                                        )).clicked() {
                                            println!("{:?}", self.studio_app.get_rungs());
                                        }
                                    }
                                });
                            });
                        });
                }
            })
    }
}