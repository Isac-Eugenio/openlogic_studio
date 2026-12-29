use egui::{Align2, CursorIcon, FontId, InnerResponse, Pos2, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use logic_core::model::{DataType, LadderElementKind, Operand, Tag, TagId, Value};

use crate::{
    ui::{
        app::app::{StudioApp, is_bool_only, operand_data_type},
        dialogs,
    },
    widgets::{
        rung::rung::{DragPayload, Selection, SlotRef},
        symbol::symbol,
    },
};

const CONDITION_ITEMS: [(&str, LadderElementKind); 4] = [
    ("Contato NA", LadderElementKind::NormalOpen),
    ("Contato NF", LadderElementKind::NormalClosed),
    ("Equal", LadderElementKind::Equal),
    ("NotEqual", LadderElementKind::NotEqual),
];

const COIL_ITEMS: [(&str, LadderElementKind); 3] = [
    ("Bobina", LadderElementKind::Coil),
    ("Set", LadderElementKind::SetBool),
    ("Reset", LadderElementKind::ResetBool),
];

const TILE_HEIGHT: f32 = 62.0;
const TILE_SPACING: f32 = 6.0;
const ICON_SCALE: f32 = 0.9;

fn kind_label(kind: LadderElementKind) -> &'static str {
    match kind {
        LadderElementKind::NormalOpen => "Contato NA",
        LadderElementKind::NormalClosed => "Contato NF",
        LadderElementKind::Equal => "Equal",
        LadderElementKind::NotEqual => "NotEqual",
        LadderElementKind::Coil => "Bobina",
        LadderElementKind::SetBool => "Set",
        LadderElementKind::ResetBool => "Reset",
        LadderElementKind::Function => "Função",
    }
}

fn kind_zone(kind: LadderElementKind) -> &'static str {
    match kind {
        LadderElementKind::NormalOpen
        | LadderElementKind::NormalClosed
        | LadderElementKind::Equal
        | LadderElementKind::NotEqual
        | LadderElementKind::Function => "Estrutura",
        LadderElementKind::Coil
        | LadderElementKind::SetBool
        | LadderElementKind::ResetBool => "Bobina",
    }
}

fn kind_description(kind: LadderElementKind) -> &'static str {
    match kind {
        LadderElementKind::NormalOpen => {
            "Contato normalmente aberto: deixa passar a lógica quando a variável está verdadeira."
        }
        LadderElementKind::NormalClosed => {
            "Contato normalmente fechado: deixa passar a lógica quando a variável está falsa."
        }
        LadderElementKind::Equal => {
            "Comparação de igualdade: deixa passar quando IN1 e IN2 são iguais."
        }
        LadderElementKind::NotEqual => {
            "Comparação de diferença: deixa passar quando IN1 e IN2 são diferentes."
        }
        LadderElementKind::Coil => "Bobina: grava o resultado da linha na variável.",
        LadderElementKind::SetBool => "Bobina de set: coloca a variável em verdadeiro.",
        LadderElementKind::ResetBool => "Bobina de reset: coloca a variável em falso.",
        LadderElementKind::Function => {
            "Chamada de função: executa uma função do projeto na linha e une as rungs dela ao programa principal."
        }
    }
}

fn value_text(value: Value) -> String {
    match value {
        Value::Bool(v) => v.to_string(),
        Value::Int(v) => v.to_string(),
        Value::Real(v) => v.to_string(),
        Value::Time(v) => format!("{v} ms"),
    }
}

fn operand_text(operand: Option<Operand>, tags: &[Tag]) -> String {
    match operand {
        Some(Operand::Tag(id)) => tags
            .iter()
            .find(|tag| tag.id == id)
            .map(|tag| format!("{}", tag.name))
            .unwrap_or_else(|| format!("#{id}")),
        Some(Operand::Literal(value)) => format!("literal {}", value_text(value)),
        None => "vazio".to_owned(),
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

/// Cabeçalho de seção do painel de propriedades, no mesmo estilo dos painéis.
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.strong(title);
    ui.separator();
}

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
        let rungs_count = self.studio_app.rungs_len();
        let selection = self.studio_app.selection();
        
        egui::Panel::right("right_panel")
            .resizable(true)
            .default_size(300.0)
            .min_size(250.0)
            .show(ui, |ui| {
                let total = ui.available_height().max(120.0);
                let min_props = 80.0;
                let min_items = 80.0;
                let splitter_h = 6.0;

                // Itens (topo)
                StudioApp::pane_title_bar(ui, "Itens", self.studio_app.get_show_items_mut());
                let items_h = if self.studio_app.get_show_items() {
                    let max_items = (total - min_props - splitter_h - 40.0).max(min_items);
                    self.studio_app.get_items_height().clamp(min_items, max_items)
                } else {
                    0.0
                };

                if self.studio_app.get_show_items() {
                    egui::ScrollArea::vertical()
                        .id_salt("items_scroll")
                        .max_height(items_h)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Arraste para o programa").weak().small());
                            ui.add_space(4.0);
                            self.palette_grid(ui);
                        });

                    // splitter entre Itens e Propriedades
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), splitter_h),
                        Sense::drag(),
                    );
                    if response.dragged() {
                        let delta_y = response.drag_delta().y;
                        *self.studio_app.get_items_height_mut() += delta_y;
                    }
                    if response.hovered() || response.dragged() {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                    }
                    let color = if response.dragged() || response.hovered() {
                        ui.visuals().widgets.active.bg_fill
                    } else {
                        ui.visuals().widgets.noninteractive.bg_stroke.color
                    };
                    ui.painter().hline(
                        rect.x_range(),
                        rect.center().y,
                        Stroke::new(1.0, color),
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
                            self.properties_ui(ui, selection);
                            ui.separator();
                            ui.label(format!("Tags: {tags_count}"));
                            ui.label(format!("Degraus: {rungs_count}"));
                            ui.label(format!("Target: {target_chip:?}"));
                        });
                }
            })
    }

    /// Paleta em subseções: Condição, Bobinas e Configuração.
    fn palette_grid(&mut self, ui: &mut Ui) {
        let cols = ((ui.available_width() + TILE_SPACING) / (72.0 + TILE_SPACING))
            .floor()
            .clamp(2.0, 4.0) as usize;
        let tile_w = ((ui.available_width() - TILE_SPACING * (cols - 1) as f32) / cols as f32)
            .min(96.0);
        let used_w = tile_w * cols as f32 + TILE_SPACING * (cols - 1) as f32;

        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - used_w) * 0.5).max(0.0));
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Condição").weak().small());
                self.palette_items_grid(ui, "items_grid_condition", &CONDITION_ITEMS, cols, tile_w);
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Bobinas").weak().small());
                self.palette_items_grid(ui, "items_grid_coil", &COIL_ITEMS, cols, tile_w);
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Configuração").weak().small());
                egui::Grid::new("items_grid_config")
                    .num_columns(cols)
                    .spacing(vec2(TILE_SPACING, TILE_SPACING))
                    .show(ui, |ui| {
                        let new_block = tile(
                            ui,
                            "Novo bloco",
                            &symbol::NEW_BLOCK,
                            DragPayload::NewFile,
                            "Criar uma nova função do projeto",
                            tile_w,
                        );
                        if new_block.clicked() {
                            dialogs::open_new_function_dialog(ui.ctx(), self.studio_app);
                        }
                        if cols <= 1 {
                            ui.end_row();
                        }
                        let _ = tile(
                            ui,
                            "Função",
                            &symbol::FUNCTION,
                            DragPayload::Palette {
                                kind: LadderElementKind::Function,
                            },
                            "Solte no degrau para chamar uma função do projeto",
                            tile_w,
                        );
                        if cols <= 2 {
                            ui.end_row();
                        }
                        let new_rung = tile(
                            ui,
                            "Novo degrau",
                            &symbol::NEW_RUNG,
                            DragPayload::NewRung,
                            "Arraste até as extremidades (acima = anterior, abaixo = posterior) ou ao centro quando não houver degraus",
                            tile_w,
                        );
                        if new_rung.clicked() {
                            if let Ok(id) = self.studio_app.add_new_rung() {
                                self.studio_app.set_selection(Selection::Rung(id as usize));
                            }
                        }
                        ui.end_row();
                    });
            });
        });
    }

    fn palette_items_grid(
        &mut self,
        ui: &mut Ui,
        id_salt: &str,
        items: &[(&str, LadderElementKind)],
        cols: usize,
        tile_w: f32,
    ) {
        egui::Grid::new(id_salt)
            .num_columns(cols)
            .spacing(vec2(TILE_SPACING, TILE_SPACING))
            .show(ui, |ui| {
                for (index, &(label, kind)) in items.iter().enumerate() {
                    let _ = tile(
                        ui,
                        label,
                        symbol::symbol_for(kind),
                        DragPayload::Palette { kind },
                        "Solte em qualquer posição do degrau (condições antes das bobinas)",
                        tile_w,
                    );
                    if (index + 1) % cols == 0 || index + 1 == items.len() {
                        ui.end_row();
                    }
                }
            });
    }

    fn properties_ui(&mut self, ui: &mut Ui, selection: Selection) {
        match selection {
            Selection::Element { rung, slot } => {
                let Some(el) = self.studio_app.get_element(rung, slot).copied() else {
                    ui.label("Item não encontrado.");
                    return;
                };
                let is_compare = matches!(
                    el.kind,
                    LadderElementKind::Equal | LadderElementKind::NotEqual
                );
                let bool_only = is_bool_only(el.kind);

                section(ui, "Nome do item");
                ui.strong(kind_label(el.kind));
                ui.label(
                    egui::RichText::new(format!("Zona: {}", kind_zone(el.kind)))
                        .weak()
                        .small(),
                );

                section(ui, "Detalhes");
                ui.label(egui::RichText::new(kind_description(el.kind)).weak());
                ui.add_space(4.0);
                egui::Grid::new("item_location")
                    .num_columns(2)
                    .spacing(vec2(8.0, 3.0))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Degrau").weak());
                        ui.label(format!("{rung}"));
                        ui.end_row();
                        ui.label(egui::RichText::new("Linha").weak());
                        ui.label(format!("{}", el.row));
                        ui.end_row();
                        ui.label(egui::RichText::new("Coluna").weak());
                        ui.label(format!("{}", el.col));
                        ui.end_row();
                    });

                section(ui, "Comentário");
                if let Some(comment) = self.studio_app.element_comment_mut(rung, slot) {
                    ui.add(
                        egui::TextEdit::multiline(comment)
                            .hint_text("comentário no item")
                            .font(FontId::monospace(12.5))
                            .desired_rows(1)
                            .desired_width(f32::INFINITY),
                    );
                }
                ui.label(
                    egui::RichText::new("O comentário aparece acima do item no degrau.")
                        .weak()
                        .small(),
                );

                if el.kind == LadderElementKind::Function {
                    section(ui, "Função");
                    let functions: Vec<_> = self
                        .studio_app
                        .functions()
                        .iter()
                        .filter(|function| function.name != "main")
                        .cloned()
                        .collect();
                    let current = el
                        .function
                        .filter(|id| functions.iter().any(|function| function.id == *id));
                    let selected_name = current
                        .and_then(|id| functions.iter().find(|function| function.id == id))
                        .map(|function| function.name.clone());
                    let mut chosen = current;
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Função").weak());
                        egui::ComboBox::from_id_salt(format!(
                            "function_call_select_{rung}_{}_{:?}",
                            slot.index, slot.zone
                        ))
                            .selected_text(selected_name.unwrap_or_else(|| "(nenhuma)".to_owned()))
                            .width(180.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut chosen, None, "(nenhuma)");
                                for function in &functions {
                                    ui.selectable_value(
                                        &mut chosen,
                                        Some(function.id),
                                        function.name.clone(),
                                    );
                                }
                            });
                    });
                    if chosen != current {
                        self.studio_app.set_element_function(rung, slot, chosen);
                    }
                    if el.function.is_none() {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "Sem função: escolha a função que este bloco vai chamar",
                        );
                    } else {
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(
                                "As rungs da função escolhida serão unidas ao programa principal.",
                            )
                            .weak()
                            .small(),
                        );
                    }
                } else {
                    section(ui, "Variáveis");
                    if is_compare {
                        self.compare_operand_ui(ui, "IN1", rung, slot, true);
                        self.compare_operand_ui(ui, "IN2", rung, slot, false);
                    } else {
                    let selected = operand_text(el.operand, self.studio_app.get_tags());
                    let current = match el.operand {
                        Some(Operand::Tag(id)) => Some(id),
                        _ => None,
                    };
                    if let Some(chosen) =
                        self.tag_selector(ui, "value_tag", "Valor", selected, current, bool_only)
                    {
                        self.studio_app.set_element_tag(rung, slot, chosen);
                    }
                    if el.operand.is_none() {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "Sem variável: escolha uma tag existente",
                        );
                    }
                    }
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Delete remove o item selecionado").weak().small());
            }
            Selection::Rung(index) => {
                let (conditions, coils) = self
                    .studio_app
                    .get_rung_widgets_mut()
                    .get(index)
                    .map(|w| (w.conditions_len(), w.coils_len()))
                    .unwrap_or((0, 0));

                section(ui, "Nome do item");
                ui.strong(format!("Degrau {index}"));
                ui.label(
                    egui::RichText::new("Zona: Degrau do ladder")
                        .weak()
                        .small(),
                );

                section(ui, "Detalhes");
                ui.label(
                    egui::RichText::new(
                        "Agrupa as condições e bobinas de um degrau do programa.",
                    )
                    .weak(),
                );
                ui.add_space(4.0);
                egui::Grid::new("rung_details")
                    .num_columns(2)
                    .spacing(vec2(8.0, 3.0))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Posição").weak());
                        ui.label(format!("{index}"));
                        ui.end_row();
                        ui.label(egui::RichText::new("Condições").weak());
                        ui.label(format!("{conditions}"));
                        ui.end_row();
                        ui.label(egui::RichText::new("Bobinas").weak());
                        ui.label(format!("{coils}"));
                        ui.end_row();
                    });

                section(ui, "Comentário");
                let mut comment = self.studio_app.get_comment(index).unwrap_or("").to_owned();
                let response = ui.add(
                    egui::TextEdit::multiline(&mut comment)
                        .hint_text("comentário na network")
                        .font(FontId::monospace(12.5))
                        .desired_rows(1)
                        .desired_width(f32::INFINITY),
                );
                if response.changed() {
                    self.studio_app.set_comment(index, comment);
                }
                ui.label(
                    egui::RichText::new("O comentário aparece acima do degrau.")
                        .weak()
                        .small(),
                );
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Delete remove o degrau inteiro.").weak().small());
            }
            Selection::None => {
                ui.label("Selecione um item para ver detalhes, comentário e variáveis.");
                ui.label(
                    egui::RichText::new("Arraste 'Novo degrau' para inserir degraus.")
                        .weak()
                        .small(),
                );
            }
        }
    }

    /// Combo de escolha de tag. Retorna `Some(novo)` quando o usuário muda a seleção.
    fn tag_selector(
        &mut self,
        ui: &mut Ui,
        id: &str,
        label: &str,
        selected_text: String,
        current: Option<TagId>,
        bool_only: bool,
    ) -> Option<Option<TagId>> {
        let mut chosen = current;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(label).weak());
            egui::ComboBox::from_id_salt(id)
                .selected_text(selected_text)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut chosen, None, "vazio");
                    for tag in self.studio_app.get_tags() {
                        if bool_only && tag.data_type != DataType::Bool {
                            continue;
                        }
                        ui.selectable_value(&mut chosen, Some(tag.id), format!("{}", tag.name));
                    }
                });
        });
        if chosen != current {
            Some(chosen)
        } else {
            None
        }
    }

    /// Edita um operando de comparação, permitindo escolher entre uma tag
    /// existente ou um valor literal (Bool, Int, Real ou Tempo).
    fn compare_operand_ui(
        &mut self,
        ui: &mut Ui,
        label: &str,
        rung: usize,
        slot: SlotRef,
        is_lhs: bool,
    ) {
        let Some(el) = self.studio_app.get_element(rung, slot).copied() else {
            return;
        };
        let operand = if is_lhs { el.operand } else { el.rhs };
        let other = if is_lhs { el.rhs } else { el.operand };
        let tags = self.studio_app.get_tags().to_vec();

        ui.add_space(4.0);
        let mut literal_mode = matches!(operand, Some(Operand::Literal(_)));
        ui.horizontal(|ui| {
            ui.strong(label);
            egui::ComboBox::from_id_salt(format!("{label}_mode"))
                .selected_text(if literal_mode { "Literal" } else { "Variável" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut literal_mode, false, "Variável");
                    ui.selectable_value(&mut literal_mode, true, "Literal");
                });
        });

        let current_is_literal = matches!(operand, Some(Operand::Literal(_)));
        if literal_mode != current_is_literal {
            let new_operand = if literal_mode {
                let ty = match operand {
                    Some(Operand::Tag(id)) => {
                        tags.iter().find(|t| t.id == id).map(|t| t.data_type)
                    }
                    _ => None,
                }
                .or_else(|| operand_data_type(other, &tags));
                Some(Operand::Literal(default_literal(ty)))
            } else {
                None
            };
            let _ = self.set_compare_operand(rung, slot, is_lhs, new_operand);
        }

        // Relê o elemento para refletir a troca de modo imediatamente.
        let Some(el) = self.studio_app.get_element(rung, slot).copied() else {
            return;
        };
        let operand = if is_lhs { el.operand } else { el.rhs };

        match operand {
            Some(Operand::Literal(value)) => {
                let current_type = value.data_type();
                let mut chosen_type = current_type;
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Tipo").weak());
                    egui::ComboBox::from_id_salt(format!("{label}_type"))
                        .selected_text(type_label(current_type))
                        .show_ui(ui, |ui| {
                            for ty in [
                                DataType::Bool,
                                DataType::Int,
                                DataType::Real,
                                DataType::Time,
                            ] {
                                ui.selectable_value(&mut chosen_type, ty, type_label(ty));
                            }
                        });
                });
                if chosen_type != current_type {
                    let new_value = default_literal(Some(chosen_type));
                    if !self.set_compare_operand(
                        rung,
                        slot,
                        is_lhs,
                        Some(Operand::Literal(new_value)),
                    ) {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "Tipo incompatível com o outro operando",
                        );
                    }
                } else {
                    let mut value = value;
                    let changed = ui
                        .horizontal(|ui| {
                            ui.label(egui::RichText::new("Valor").weak());
                            match &mut value {
                                Value::Bool(v) => {
                                    let before = *v;
                                    egui::ComboBox::from_id_salt(format!(
                                        "{label}_bool_value"
                                    ))
                                    .selected_text(if *v { "true" } else { "false" })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(v, true, "true");
                                        ui.selectable_value(v, false, "false");
                                    });
                                    *v != before
                                }
                                Value::Int(v) => ui.add(egui::DragValue::new(v)).changed(),
                                Value::Real(v) => {
                                    ui.add(egui::DragValue::new(v).speed(0.1)).changed()
                                }
                                Value::Time(v) => {
                                    ui.add(egui::DragValue::new(v).suffix(" ms")).changed()
                                }
                            }
                        })
                        .inner;
                    if changed {
                        let _ = self.set_compare_operand(
                            rung,
                            slot,
                            is_lhs,
                            Some(Operand::Literal(value)),
                        );
                    }
                }
            }
            _ => {
                let selected = operand_text(operand, &tags);
                let current = match operand {
                    Some(Operand::Tag(id)) => Some(id),
                    _ => None,
                };
                if let Some(chosen) = self.tag_selector(
                    ui,
                    &format!("{label}_tag"),
                    "Tag",
                    selected,
                    current,
                    false,
                ) {
                    if !self.set_compare_operand(rung, slot, is_lhs, chosen.map(Operand::Tag)) {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "Tipo incompatível com o outro operando",
                        );
                    }
                }
                if operand.is_none() {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        "Sem valor: escolha uma tag ou literal",
                    );
                }
            }
        }
    }

    /// Atualiza IN1 ou IN2 de uma comparação validando o par de operandos.
    fn set_compare_operand(
        &mut self,
        rung: usize,
        slot: SlotRef,
        is_lhs: bool,
        new: Option<Operand>,
    ) -> bool {
        let Some(el) = self.studio_app.get_element(rung, slot).copied() else {
            return false;
        };
        let (lhs, rhs) = if is_lhs {
            (new, el.rhs)
        } else {
            (el.operand, new)
        };
        self.studio_app.set_compare_operands(rung, slot, lhs, rhs)
    }
}

/// Um tile da paleta: pictograma centrado + nome abaixo.
fn tile(
    ui: &mut Ui,
    label: &str,
    symbol: &symbol::Symbol,
    payload: DragPayload,
    tooltip: &str,
    width: f32,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, TILE_HEIGHT), Sense::click_and_drag());

    let highlight = ui.visuals().selection.stroke.color;
    let weak = ui.visuals().weak_text_color();
    let strong = ui.visuals().strong_text_color();
    let hovered = response.hovered();
    let color = if hovered { highlight } else { strong };

    let bg = if hovered {
        highlight.gamma_multiply(0.22)
    } else {
        ui.visuals().faint_bg_color
    };
    let border = if hovered {
        highlight
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke.color
    };
    ui.painter().rect_filled(rect, 3.0, bg);
    ui.painter()
        .rect_stroke(rect, 3.0, Stroke::new(1.0, border), StrokeKind::Inside);

    let icon_size = symbol::cell_size(ICON_SCALE);
    let icon_origin: Pos2 = pos2(rect.center().x - icon_size * 0.5, rect.min.y + 8.0);
    symbol::paint_cell(ui, symbol, icon_origin, ICON_SCALE, color);

    ui.painter().text(
        pos2(rect.center().x, icon_origin.y + icon_size + 6.0),
        Align2::CENTER_TOP,
        label,
        FontId::proportional(11.5),
        if hovered { highlight } else { weak },
    );

    response.dnd_set_drag_payload(payload);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    response.on_hover_text(tooltip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::program::program_ui::ProgramUi;

    #[test]
    fn renders_palette_and_program_without_rungs() {
        let ctx = egui::Context::default();
        let mut app = StudioApp::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = RightPanelUi::new(&mut app).ui(ui);
                ProgramUi::new(&mut app).ui(ui);
            });
        });
        output.textures_delta.clear();
        assert_eq!(app.rungs_len(), 0);
    }

    #[test]
    fn renders_palette_and_program_with_rungs() {
        let ctx = egui::Context::default();
        let mut app = StudioApp::default();
        app.add_new_rung().unwrap();
        app.add_new_rung().unwrap();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = RightPanelUi::new(&mut app).ui(ui);
                ProgramUi::new(&mut app).ui(ui);
            });
        });
        output.textures_delta.clear();
        assert_eq!(app.rungs_len(), 2);
    }
}
