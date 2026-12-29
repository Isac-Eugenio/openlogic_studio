use egui::Ui;

use crate::{
    ui::app::app::StudioApp,
    widgets::rung::{rung::Selection, rung_ui},
};

const SCALE: f32 = 2.5;

pub struct ProgramUi<'a> {
    studio_app: &'a mut StudioApp,
}

impl<'a> ProgramUi<'a> {
    pub fn new(studio: &'a mut StudioApp) -> Self {
        Self { studio_app: studio }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let mut pending_drop: Option<(usize, rung_ui::RungUiAction)> = None;
        let mut pending_empty_insert = false;

        egui::CentralPanel::default().show(ui, |ui| {
            StudioApp::pane_title_bar(ui, "Programa", self.studio_app.get_show_program_mut());
            egui::ScrollArea::both()
                .id_salt("program_scroll")
                .show(ui, |ui| {
                    let selection = self.studio_app.selection();
                    let (tags, rungs, comments) = self.studio_app.ui_parts_mut();

                    if rungs.is_empty() {
                        pending_empty_insert = rung_ui::empty_program_ui(ui).is_some();
                    }

                    for (index, widget) in rungs.iter_mut().enumerate() {
                        let comment = comments.entry(index).or_default();
                        let action = rung_ui::ui(
                            ui,
                            widget,
                            index,
                            tags,
                            comment,
                            SCALE,
                            selection,
                        )
                        .inner;
                        if action.drop.is_some()
                            || action.select.is_some()
                            || action.insert_rung.is_some()
                            || action.move_rung.is_some()
                        {
                            pending_drop = Some((index, action));
                        }
                        ui.add_space(16.0);
                    }
                });

            if ui.input(|i| i.key_pressed(egui::Key::Delete)) {
                self.studio_app.delete_selected();
            }
        });

        if let Some((index, action)) = pending_drop {
            if let Some(selection) = action.select {
                self.studio_app.set_selection(selection);
            }
            if let Some((slot, payload)) = action.drop {
                let placed = self.studio_app.apply_drop(index, slot, payload);
                if let Some((rung, slot)) = placed {
                    self.studio_app.set_selection(Selection::Element { rung, slot });
                }
            }
            if let Some(at) = action.insert_rung {
                if self.studio_app.insert_new_rung(at).is_ok() {
                    self.studio_app.set_selection(Selection::Rung(at));
                }
            }
            if let Some((from, to)) = action.move_rung {
                self.studio_app.move_rung(from, to);
            }
        } else if pending_empty_insert {
            if self.studio_app.insert_new_rung(0).is_ok() {
                self.studio_app.set_selection(Selection::Rung(0));
            }
        }
    }
}
