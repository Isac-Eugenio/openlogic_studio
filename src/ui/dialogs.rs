//! Janelas de diálogo do menu Arquivo > Novo (seguindo o estilo dos painéis).

use egui::{Align2, FontId, RichText, Ui, vec2};
use logic_core::model::Language;

use crate::ui::app::app::StudioApp;

const NEW_PROJECT_DRAFT: &str = "new_project_draft";
const NEW_FUNCTION_DRAFT: &str = "new_function_draft";

#[derive(Debug, Clone)]
struct NewProjectDraft {
    name: String,
    language: Language,
}

fn language_label(language: Language) -> &'static str {
    match language {
        Language::Ladder => "Ladder",
    }
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.strong(title);
    ui.separator();
}

fn next_function_name(names: &[String]) -> String {
    let mut n = 1;
    loop {
        let name = format!("funcao_{n}");
        if names
            .iter()
            .all(|existing| !existing.eq_ignore_ascii_case(&name))
        {
            return name;
        }
        n += 1;
    }
}

pub fn open_new_project_dialog(ctx: &egui::Context, app: &StudioApp) {
    let id = egui::Id::unique(NEW_PROJECT_DRAFT);
    let default_name = if app.project().name.trim().is_empty() {
        "Projeto".to_owned()
    } else {
        format!("{} (novo)", app.project().name)
    };
    let draft = NewProjectDraft {
        name: default_name,
        language: app.project().language,
    };
    ctx.data_mut(|d| d.insert_temp(id, Some(draft)));
}

pub fn open_new_function_dialog(ctx: &egui::Context, app: &StudioApp) {
    let names: Vec<String> = app
        .functions()
        .iter()
        .map(|file| file.name.to_ascii_lowercase())
        .collect();
    let id = egui::Id::unique(NEW_FUNCTION_DRAFT);
    ctx.data_mut(|d| d.insert_temp(id, Some(next_function_name(&names))));
}

pub fn show_new_project_dialog(ctx: &egui::Context, app: &mut StudioApp) {
    let id = egui::Id::unique(NEW_PROJECT_DRAFT);
    let draft = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Option<NewProjectDraft>>(id)
            .clone()
    });
    let Some(mut draft) = draft else {
        return;
    };

    let mut window_open = true;
    let mut create = false;
    let mut cancel = false;

    egui::Window::new("Novo projeto")
        .collapsible(false)
        .resizable(false)
        .default_width(340.0)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .open(&mut window_open)
        .show(ctx, |ui| {
            section(ui, "Projeto");
            egui::Grid::new("new_project_form")
                .num_columns(2)
                .spacing(vec2(8.0, 3.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Nome").weak());
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.name)
                            .font(FontId::monospace(12.5))
                            .hint_text("nome do projeto")
                            .desired_width(220.0),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Linguagem").weak());
                    egui::ComboBox::from_id_salt("new_project_language")
                        .selected_text(language_label(draft.language))
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut draft.language,
                                Language::Ladder,
                                language_label(Language::Ladder),
                            );
                        });
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Cria um projeto com a função main em ladder e a tabela de variáveis padrão.",
                )
                .weak()
                .small(),
            );
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Cancelar").clicked() {
                    cancel = true;
                }
                let valid = !draft.name.trim().is_empty();
                if ui
                    .add_enabled(valid, egui::Button::new("Criar projeto"))
                    .clicked()
                {
                    create = true;
                }
            });
        });

    if create {
        app.new_project(&draft.name, draft.language);
    }
    if create || cancel || !window_open {
        ctx.data_mut(|d| d.insert_temp(id, None::<NewProjectDraft>));
    } else {
        ctx.data_mut(|d| d.insert_temp(id, Some(draft)));
    }
}

pub fn show_new_function_dialog(ctx: &egui::Context, app: &mut StudioApp) {
    let id = egui::Id::unique(NEW_FUNCTION_DRAFT);
    let draft = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Option<String>>(id)
            .clone()
    });
    let Some(mut name) = draft else {
        return;
    };

    let names: Vec<String> = app
        .functions()
        .iter()
        .map(|file| file.name.to_ascii_lowercase())
        .collect();

    let mut window_open = true;
    let mut create = false;
    let mut cancel = false;

    egui::Window::new("Nova função")
        .collapsible(false)
        .resizable(false)
        .default_width(340.0)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .open(&mut window_open)
        .show(ctx, |ui| {
            section(ui, "Função");
            egui::Grid::new("new_function_form")
                .num_columns(2)
                .spacing(vec2(8.0, 3.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Nome").weak());
                    ui.add(
                        egui::TextEdit::singleline(&mut name)
                            .font(FontId::monospace(12.5))
                            .hint_text("nome da função")
                            .desired_width(220.0),
                    );
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                RichText::new("A linguagem da função acompanha o projeto (Ladder) por enquanto.")
                    .weak()
                    .small(),
            );

            let trimmed = name.trim();
            let error = if trimmed.is_empty() {
                Some("Informe o nome da função.")
            } else if names
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(trimmed))
            {
                Some("Já existe uma função com esse nome.")
            } else {
                None
            };

            if let Some(message) = error {
                ui.add_space(4.0);
                ui.colored_label(ui.visuals().error_fg_color, message);
            }

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Cancelar").clicked() {
                    cancel = true;
                }
                if ui
                    .add_enabled(error.is_none(), egui::Button::new("Criar função"))
                    .clicked()
                {
                    create = true;
                }
            });
        });

    if create {
        if let Ok(file_id) = app.add_function(name.trim()) {
            app.open_function(file_id);
            ctx.data_mut(|d| d.insert_temp(id, None::<String>));
            return;
        }
    }
    if cancel || !window_open {
        ctx.data_mut(|d| d.insert_temp(id, None::<String>));
    } else {
        ctx.data_mut(|d| d.insert_temp(id, Some(name)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_new_project_and_new_function_dialogs() {
        let ctx = egui::Context::default();
        let mut app = StudioApp::new();
        open_new_project_dialog(&ctx, &app);
        open_new_function_dialog(&ctx, &app);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            show_new_project_dialog(ctx, &mut app);
            show_new_function_dialog(ctx, &mut app);
        });
        output.textures_delta.clear();
        assert_eq!(app.functions().len(), 1);
    }
}
