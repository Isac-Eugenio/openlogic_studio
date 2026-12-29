use egui::{InnerResponse, Panel, Ui};

use crate::ui::{app::app::StudioApp, dialogs};

pub struct MenuBarUi<'a> {
    studio_app: &'a mut StudioApp,
}

impl<'a> MenuBarUi<'a> {
    pub fn new(studio: &'a mut StudioApp) -> Self {
        Self { studio_app: studio }
    }

    pub fn ui(&mut self, ui: &mut Ui) -> InnerResponse<()> {
        Panel::top("menu_bar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("Arquivo", |ui| {
                    ui.menu_button("Novo", |ui| {
                        if ui.button("Novo projeto").clicked() {
                            dialogs::open_new_project_dialog(ui.ctx(), self.studio_app);
                            ui.close();
                        }
                        if ui.button("Nova função").clicked() {
                            dialogs::open_new_function_dialog(ui.ctx(), self.studio_app);
                            ui.close();
                        }
                    });
                    if ui.button("Abrir").clicked() {
                        // TODO: carregar programa e chamar self.studio_app.sync_repo();
                        ui.close();
                    }
                    if ui.button("Salvar").clicked() {
                        self.studio_app.sync_repo();
                        ui.close();
                    }
                });
                ui.menu_button("Editar", |_ui| {});
                ui.menu_button("Ferramentas", |ui| {
                    if ui.button("Build").clicked() {
                        self.studio_app.sync_repo();
                        println!("{:#?}", self.studio_app.project().program);
                        ui.close();
                    }
                });
                ui.menu_button("Exibir", |ui| {
                    ui.checkbox(self.studio_app.get_show_items_mut(), "Itens");
                    ui.checkbox(self.studio_app.get_show_properties_mut(), "Propriedades");
                    ui.checkbox(self.studio_app.get_show_project_mut(), "Projeto");
                    ui.checkbox(self.studio_app.get_show_program_mut(), "Programa");
                });
            });
        })
    }
}