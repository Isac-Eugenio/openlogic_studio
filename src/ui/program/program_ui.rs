use egui::{RichText, Ui};

use crate::{
    core::project::FunctionId,
    ui::{app::app::StudioApp, dialogs},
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
        let mut open_new_function = false;
        let mut activate_request: Option<FunctionId> = None;
        let mut close_request: Option<FunctionId> = None;
        let mut minimize_request: Option<bool> = None;

        egui::CentralPanel::default().show(ui, |ui| {
            StudioApp::pane_title_bar(ui, "Programa", self.studio_app.get_show_program_mut());
            if !self.studio_app.get_show_program() {
                return;
            }

            // Barra de abas das funções abertas + botão "+" (nova função).
            self.function_tab_bar(
                ui,
                &mut open_new_function,
                &mut activate_request,
                &mut close_request,
                &mut minimize_request,
            );
            ui.separator();

            if self.studio_app.is_editor_minimized() {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Editor minimizado.")
                            .weak()
                            .small(),
                    );
                    if ui.small_button("Restaurar").clicked() {
                        minimize_request = Some(false);
                    }
                });
                return;
            }

            let active = self.studio_app.active_function();
            let file = active.and_then(|id| {
                self.studio_app
                    .functions()
                    .iter()
                    .find(|file| file.id == id)
                    .cloned()
            });

            match file {
                None => {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "Nenhuma função aberta. Use o \"+\" ou Arquivo > Novo > Nova função.",
                        )
                        .weak(),
                    );
                }
                Some(_) => {
                    let functions = self.studio_app.functions().to_vec();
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
                                    &functions,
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
                }
            }
        });

        if open_new_function {
            let ctx = ui.ctx().clone();
            dialogs::open_new_function_dialog(&ctx, self.studio_app);
        }
        if let Some(id) = activate_request {
            self.studio_app.activate_function(id);
        }
        if let Some(id) = close_request {
            self.studio_app.close_function(id);
        }
        if let Some(minimized) = minimize_request {
            self.studio_app.set_editor_minimized(minimized);
        }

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

    /// Abas das funções abertas, com fechar (×), minimizar/restaurar e "+".
    fn function_tab_bar(
        &mut self,
        ui: &mut Ui,
        open_new_function: &mut bool,
        activate_request: &mut Option<FunctionId>,
        close_request: &mut Option<FunctionId>,
        minimize_request: &mut Option<bool>,
    ) {
        let files = self.studio_app.functions().to_vec();
        let open_files = self.studio_app.open_functions().to_vec();
        let active = self.studio_app.active_function();
        let minimized = self.studio_app.is_editor_minimized();

        ui.horizontal_wrapped(|ui| {
            for id in &open_files {
                let Some(file) = files.iter().find(|file| file.id == *id) else {
                    continue;
                };
                let selected = active == Some(*id);
                if ui
                    .selectable_label(selected, RichText::new(&file.name).strong())
                    .on_hover_text("Abrir no editor")
                    .clicked()
                {
                    *activate_request = Some(file.id);
                }
                if ui
                    .small_button("×")
                    .on_hover_text("Fechar função")
                    .clicked()
                {
                    *close_request = Some(file.id);
                }
                ui.add_space(2.0);
            }

            if ui
                .button("+")
                .on_hover_text("Nova função")
                .clicked()
            {
                *open_new_function = true;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if minimized { "□" } else { "—" };
                if ui
                    .small_button(label)
                    .on_hover_text(if minimized {
                        "Restaurar editor"
                    } else {
                        "Minimizar editor"
                    })
                    .clicked()
                {
                    *minimize_request = Some(!minimized);
                }
            });
        });
    }
}

