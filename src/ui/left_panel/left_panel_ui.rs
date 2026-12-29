use egui::{CursorIcon, FontId, InnerResponse, RichText, Sense, Stroke, Ui, vec2};
use logic_core::model::{DataType, Language, Tag, Value};
use logic_protocol::{EspChip, MODULES, chip_for_module};

use crate::{
    core::project::{TagTable, TagTableId},
    ui::{app::app::StudioApp, dialogs},
};

const CHIPS: [EspChip; 11] = [
    EspChip::Esp32,
    EspChip::Esp32c2,
    EspChip::Esp32c3,
    EspChip::Esp32c5,
    EspChip::Esp32c6,
    EspChip::Esp32c61,
    EspChip::Esp32h2,
    EspChip::Esp32s2,
    EspChip::Esp32s3,
    EspChip::Esp32s31,
    EspChip::Esp32p4,
];

fn language_label(language: Language) -> &'static str {
    match language {
        Language::Ladder => "Ladder",
    }
}

fn type_label(data_type: DataType) -> &'static str {
    match data_type {
        DataType::Bool => "Bool",
        DataType::Int => "Int",
        DataType::Real => "Real",
        DataType::Time => "Tempo",
    }
}

fn default_literal(data_type: Option<DataType>) -> Value {
    match data_type {
        Some(DataType::Bool) => Value::Bool(false),
        Some(DataType::Real) => Value::Real(0.0),
        Some(DataType::Time) => Value::Time(0),
        Some(DataType::Int) | None => Value::Int(0),
    }
}

/// Cabeçalho de seção no mesmo estilo do painel de propriedades do right_panel.
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.strong(title);
    ui.separator();
}

fn next_table_name(tables: &[TagTable]) -> String {
    let mut n = 1;
    loop {
        let name = format!("Tabela {n}");
        if tables
            .iter()
            .all(|table| !table.name.eq_ignore_ascii_case(&name))
        {
            return name;
        }
        n += 1;
    }
}

fn collapsed_flag(ui: &Ui, id: &str, default: bool) -> bool {
    let id = egui::Id::unique(id);
    ui.data_mut(|d| *d.get_temp_mut_or::<bool>(id, default))
}

fn store_collapsed_flag(ui: &Ui, id: &str, value: bool) {
    let id = egui::Id::unique(id);
    ui.data_mut(|d| d.insert_temp(id, value));
}

const SPLITTER_H: f32 = 6.0;
const MIN_SECTION_H: f32 = 64.0;

/// Divisor arrastável entre as seções, igual ao splitter do right_panel.
fn splitter(ui: &mut Ui) -> f32 {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), SPLITTER_H),
        Sense::drag(),
    );
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    let color = if response.dragged() || response.hovered() {
        ui.visuals().widgets.active.bg_fill
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke.color
    };
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, color));
    if response.dragged() {
        response.drag_delta().y
    } else {
        0.0
    }
}

pub struct LeftPanelUi<'a> {
    studio_app: &'a mut StudioApp,
}

impl<'a> LeftPanelUi<'a> {
    pub fn new(studio: &'a mut StudioApp) -> Self {
        Self { studio_app: studio }
    }

    pub fn ui(&mut self, ui: &mut Ui) -> InnerResponse<()> {
        egui::Panel::left("left_panel")
            .resizable(true)
            .default_size(380.0)
            .min_size(340.0)
            .show(ui, |ui| {
                let total = ui.available_height().max(180.0);
                let config_h_key = egui::Id::unique("left_config_height");
                let functions_h_key = egui::Id::unique("left_functions_height");

                // Janela 1: Configuração
                let mut show_config = collapsed_flag(ui, "left_show_config", true);
                StudioApp::pane_title_bar(ui, "Configuração", &mut show_config);
                store_collapsed_flag(ui, "left_show_config", show_config);
                if show_config {
                    let stored = ui
                        .data_mut(|d| *d.get_temp_mut_or::<f32>(config_h_key, 235.0));
                    let max_h = (total * 0.55).max(MIN_SECTION_H);
                    let mut config_h = stored.clamp(MIN_SECTION_H, max_h);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), config_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("config_scroll")
                                .show(ui, |ui| self.config_ui(ui));
                        },
                    );
                    config_h += splitter(ui);
                    let config_h = config_h.clamp(MIN_SECTION_H, max_h);
                    ui.data_mut(|d| d.insert_temp(config_h_key, config_h));
                }

                // Janela 2: Funções
                let mut show_files = collapsed_flag(ui, "left_show_functions", true);
                StudioApp::pane_title_bar(ui, "Funções", &mut show_files);
                store_collapsed_flag(ui, "left_show_functions", show_files);
                if show_files {
                    let summary = ui
                        .data_mut(|d| *d.get_temp_mut_or::<f32>(functions_h_key, 150.0));
                    let max_h = (total * 0.50).max(MIN_SECTION_H);
                    let mut files_h = summary.clamp(MIN_SECTION_H, max_h);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), files_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("functions_scroll")
                                .show(ui, |ui| self.functions_ui(ui));
                        },
                    );
                    files_h += splitter(ui);
                    let files_h = files_h.clamp(MIN_SECTION_H, max_h);
                    ui.data_mut(|d| d.insert_temp(functions_h_key, files_h));
                }

                // Janela 3: Tags (ocupa o restante do painel)
                let mut show_tags = collapsed_flag(ui, "left_show_tags", true);
                StudioApp::pane_title_bar(ui, "Tags", &mut show_tags);
                store_collapsed_flag(ui, "left_show_tags", show_tags);
                if show_tags {
                    egui::ScrollArea::vertical()
                        .id_salt("tags_scroll")
                        .show(ui, |ui| self.tags_ui(ui));
                }
            })
    }

    /// Configuração: dados do projeto/IDE e do dispositivo.
    fn config_ui(&mut self, ui: &mut Ui) {
        let project_name = self.studio_app.project().name.clone();
        let project_language = self.studio_app.project().language;
        let mut target = self.studio_app.get_target().clone();
        let mut target_changed = false;

        section(ui, &project_name);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Nome").weak());
            let mut name = project_name;
            if ui
                .add(
                    egui::TextEdit::singleline(&mut name)
                        .font(FontId::monospace(12.5))
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                self.studio_app.project_mut().name = name;
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Linguagem").weak());
            let mut language = project_language;
            egui::ComboBox::from_id_salt("project_language_select")
                .selected_text(language_label(project_language))
                .width(160.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut language,
                        Language::Ladder,
                        language_label(Language::Ladder),
                    );
                });
            if language != project_language {
                self.studio_app.project_mut().language = language;
            }
        });

        section(ui, "Dispositivo");
        ui.label(
            RichText::new("Escolha a placa e o chip do alvo (Device Configuration).")
                .weak()
                .small(),
        );
        ui.add_space(4.0);
        egui::Grid::new("device_config_grid")
            .num_columns(2)
            .spacing(vec2(8.0, 4.0))
            .show(ui, |ui| {
                ui.label(RichText::new("Chip").weak());
                let original_chip = target.chip;
                egui::ComboBox::from_id_salt("device_chip_select")
                    .selected_text(target.chip.as_str())
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        for chip in CHIPS {
                            ui.selectable_value(&mut target.chip, chip, chip.as_str());
                        }
                    });
                if target.chip != original_chip {
                    if chip_for_module(target.module.as_str()) != Some(target.chip) {
                        target.module = Default::default();
                    }
                    target_changed = true;
                }
                ui.end_row();

                ui.label(RichText::new("Placa").weak());
                let mut selected_module = MODULES
                    .iter()
                    .find(|(name, _)| *name == target.module.as_str())
                    .map(|(name, _)| *name);
                let original_module = selected_module;
                egui::ComboBox::from_id_salt("device_module_select")
                    .selected_text(selected_module.unwrap_or("(somente chip)"))
                    .width(170.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut selected_module, None, "(somente chip)");
                        for (name, chip) in MODULES {
                            if *chip == target.chip {
                                ui.selectable_value(&mut selected_module, Some(*name), *name);
                            }
                        }
                    });
                if selected_module != original_module {
                    target.module = selected_module
                        .and_then(|name| heapless::String::try_from(name).ok())
                        .unwrap_or_default();
                    target_changed = true;
                }
                ui.end_row();
            });

        if target_changed {
            self.studio_app.set_target(target.clone());
            self.studio_app.sync_repo();
        }

        section(ui, "Opções");
        ui.label(
            RichText::new("Wi-Fi, Bluetooth e periféricos serão configurados aqui no futuro.")
                .weak()
                .small(),
        );
        let options = if target.options.is_empty() {
            "(padrão)".to_owned()
        } else {
            target
                .options
                .iter()
                .map(|option| option.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        ui.label(
            RichText::new(format!("Opções atuais: {options}"))
                .weak()
                .small(),
        );
    }

    /// Funções do projeto (a main é o programa principal).
    fn functions_ui(&mut self, ui: &mut Ui) {
        let files = self.studio_app.functions().to_vec();
        ui.label(
            RichText::new(
                "A função main é a principal: seus degraus são carregados ao compilar.",
            )
            .weak()
            .small(),
        );
        ui.add_space(4.0);

        let active = self.studio_app.active_function();
        let mut delete_id = None;
        let mut open_id = None;
        for file in &files {
            ui.horizontal(|ui| {
                let selected = active == Some(file.id);
                let label = ui
                    .selectable_label(selected, RichText::new(&file.name).strong())
                    .on_hover_text("Abrir função no editor");
                if label.clicked() {
                    open_id = Some(file.id);
                }
                if file.name != "main" {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text("Excluir função")
                            .clicked()
                        {
                            delete_id = Some(file.id);
                        }
                    });
                }
            });
        }
        if let Some(id) = open_id {
            self.studio_app.open_function(id);
        }
        if let Some(id) = delete_id {
            self.studio_app.delete_function(id);
        }

        ui.add_space(4.0);
        if ui
            .button("+ Função")
            .on_hover_text("Criar nova função")
            .clicked()
        {
            dialogs::open_new_function_dialog(ui.ctx(), self.studio_app);
        }
    }

    /// Tags: tabelas de variáveis (organização visual do `Program.tags`).
    fn tags_ui(&mut self, ui: &mut Ui) {
        ui.style_mut().override_font_id = Some(FontId::proportional(14.0));
        let tables = self.studio_app.tag_tables().to_vec();
        let Some(first_table) = tables.first() else {
            ui.label("Nenhuma tabela de variáveis.");
            return;
        };

        let selected_key = egui::Id::unique("left_panel_selected_tag_table");
        let mut selected: Option<TagTableId> =
            ui.data_mut(|d| *d.get_temp_mut_or_default(selected_key));
        if selected.is_none_or(|id| tables.iter().all(|table| table.id != id)) {
            selected = Some(
                tables
                    .iter()
                    .find(|table| table.is_default)
                    .unwrap_or(first_table)
                    .id,
            );
        }
        let selected_id = selected.unwrap_or(first_table.id);

        section(ui, "Tabela");
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tabela").weak());
            let current_name = tables
                .iter()
                .find(|table| table.id == selected_id)
                .map(|table| table.name.clone())
                .unwrap_or_default();
            egui::ComboBox::from_id_salt("tag_table_select")
                .selected_text(current_name)
                .width(150.0)
                .show_ui(ui, |ui| {
                    for table in &tables {
                        ui.selectable_value(
                            &mut selected,
                            Some(table.id),
                            format!("{} ({})", table.name, table.tag_ids.len()),
                        );
                    }
                });
            if ui
                .small_button("+ Tabela")
                .on_hover_text("Criar nova tabela de variáveis")
                .clicked()
            {
                let name = next_table_name(&tables);
                if let Ok(id) = self.studio_app.add_tag_table(&name) {
                    selected = Some(id);
                }
            }
        });
        let selected_id = selected.unwrap_or(selected_id);
        ui.data_mut(|d| d.insert_temp(selected_key, selected));

        let Some(table) = tables.iter().find(|table| table.id == selected_id).cloned() else {
            return;
        };

        ui.horizontal(|ui| {
            ui.label(RichText::new("Nome").weak());
            let mut table_name = table.name.clone();
            let response = ui.add(
                egui::TextEdit::singleline(&mut table_name)
                    .font(FontId::monospace(14.0))
                    .desired_width(f32::INFINITY),
            );
            if response.changed() {
                let _ = self.studio_app.rename_tag_table(selected_id, &table_name);
            }
        });
        if !table.is_default
            && ui
                .small_button("Excluir tabela")
                .on_hover_text("As variáveis voltam para a tabela padrão")
                .clicked()
        {
            if self.studio_app.delete_tag_table(selected_id) {
                ui.data_mut(|d| d.insert_temp(selected_key, None::<TagTableId>));
            }
        }

        section(ui, "Variáveis");
        let tags = self.studio_app.tags_in_table(selected_id);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{} variável(is)", tags.len()))
                    .weak()
                    .small(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("+ Variável")
                    .on_hover_text("Adicionar variável nesta tabela")
                    .clicked()
                {
                    let id = self.studio_app.next_tag_id();
                    let tag = Tag::new(id, format!("tag_{id}"), Value::Bool(false));
                    let _ = self.studio_app.add_tag_to_table(selected_id, tag);
                }
            });
        });
        ui.add_space(4.0);

        egui::ScrollArea::vertical()
            .id_salt("tags_table_scroll")
            .show(ui, |ui| {
                egui::Grid::new("tags_table_grid")
                    .num_columns(6)
                    .spacing(vec2(6.0, 5.0))
                    .show(ui, |ui| {
                        let header = |ui: &mut Ui, text: &str| {
                            ui.label(RichText::new(text).weak().size(13.0));
                        };
                        header(ui, "ID");
                        header(ui, "Nome");
                        header(ui, "Tipo");
                        header(ui, "Valor inicial");
                        header(ui, "Constante");
                        ui.label("");
                        ui.end_row();

                        for tag in &tags {
                            let mut edited = tag.clone();
                            let mut changed = false;
                            let mut delete = false;
                            let mut constant = self.studio_app.is_tag_constant(tag.id);
                            let mut constant_changed = false;

                            ui.label(RichText::new(format!("{}", tag.id)).weak());
                            changed |= ui
                                .add(
                                    egui::TextEdit::singleline(&mut edited.name)
                                        .desired_width(84.0),
                                )
                                .changed();

                            let mut chosen_type = edited.data_type;
                            egui::ComboBox::from_id_salt(("tag_type", tag.id))
                                .selected_text(type_label(edited.data_type))
                                .width(62.0)
                                .show_ui(ui, |ui| {
                                    for ty in [
                                        DataType::Bool,
                                        DataType::Int,
                                        DataType::Real,
                                        DataType::Time,
                                    ] {
                                        ui.selectable_value(
                                            &mut chosen_type,
                                            ty,
                                            type_label(ty),
                                        );
                                    }
                                });
                            if chosen_type != edited.data_type {
                                edited.value = default_literal(Some(chosen_type));
                                edited.data_type = chosen_type;
                                changed = true;
                            }

                            match &mut edited.value {
                                Value::Bool(value) => {
                                    let before = *value;
                                    egui::ComboBox::from_id_salt(("tag_bool_value", tag.id))
                                        .selected_text(if *value { "true" } else { "false" })
                                        .width(62.0)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(value, true, "true");
                                            ui.selectable_value(value, false, "false");
                                        });
                                    changed |= *value != before;
                                }
                                Value::Int(value) => {
                                    changed |= ui
                                        .add_sized([62.0, 22.0], egui::DragValue::new(value))
                                        .changed();
                                }
                                Value::Real(value) => {
                                    changed |= ui
                                        .add_sized(
                                            [62.0, 22.0],
                                            egui::DragValue::new(value).speed(0.1),
                                        )
                                        .changed();
                                }
                                Value::Time(value) => {
                                    changed |= ui
                                        .add_sized(
                                            [62.0, 22.0],
                                            egui::DragValue::new(value).suffix(" ms"),
                                        )
                                        .changed();
                                }
                            }

                            let constant_label = if constant { "Sim" } else { "Não" };
                            constant_changed |= ui
                                .add_sized(
                                    [62.0, 22.0],
                                    egui::Checkbox::new(&mut constant, constant_label),
                                )
                                .changed();

                            if ui
                                .small_button("×")
                                .on_hover_text("Excluir variável")
                                .clicked()
                            {
                                delete = true;
                            }
                            ui.end_row();

                            if delete {
                                self.studio_app.delete_tag(tag.id);
                            } else {
                                if changed {
                                    self.studio_app.edit_tag(edited);
                                }
                                if constant_changed {
                                    self.studio_app.set_tag_constant(tag.id, constant);
                                }
                            }
                        }
                    });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::right_panel::right_panel_ui::RightPanelUi;

    #[test]
    fn renders_left_panel_sections() {
        let ctx = egui::Context::default();
        let mut app = StudioApp::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = LeftPanelUi::new(&mut app).ui(ui);
                let _ = RightPanelUi::new(&mut app).ui(ui);
            });
        });
        output.textures_delta.clear();
    }
}
