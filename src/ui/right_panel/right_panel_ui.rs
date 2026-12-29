use egui::{Align2, CursorIcon, FontId, InnerResponse, Pos2, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use logic_core::model::{DataType, LadderElementKind, Operand, Tag, TagId, Value};

use crate::{
    ui::app::app::{StudioApp, is_bool_only},
    widgets::{
        rung::rung::{DragPayload, Selection},
        symbol::symbol,
    },
};

const PALETTE_ITEMS: [(&str, LadderElementKind); 7] = [
    ("Contato NA", LadderElementKind::NormalOpen),
    ("Contato NF", LadderElementKind::NormalClosed),
    ("Equal", LadderElementKind::Equal),
    ("NotEqual", LadderElementKind::NotEqual),
    ("Bobina", LadderElementKind::Coil),
    ("Set", LadderElementKind::SetBool),
    ("Reset", LadderElementKind::ResetBool),
];

const TILE_HEIGHT: f32 = 62.0;
const TILE_SPACING: f32 = 6.0;
const ICON_SCALE: f32 = 0.9;

fn kind_label(kind: LadderElementKind) -> &'static str {
    PALETTE_ITEMS
        .iter()
        .find(|(_, k)| *k == kind)
        .map(|(label, _)| *label)
        .unwrap_or("Item")
}

fn kind_zone(kind: LadderElementKind) -> &'static str {
    match kind {
        LadderElementKind::NormalOpen
        | LadderElementKind::NormalClosed
        | LadderElementKind::Equal
        | LadderElementKind::NotEqual => "Condição",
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
                            ui.label(format!("Rungs: {rungs_count}"));
                            ui.label(format!("Target: {target_chip:?}"));
                        });
                }
            })
    }

    /// Grade de ícones com rótulo (estilo FluidSIM), sem categorias.
    fn palette_grid(&mut self, ui: &mut Ui) {
        let cols = ((ui.available_width() + TILE_SPACING) / (72.0 + TILE_SPACING))
            .floor()
            .clamp(2.0, 4.0) as usize;
        let tile_w = ((ui.available_width() - TILE_SPACING * (cols - 1) as f32) / cols as f32)
            .min(96.0);
        let used_w = tile_w * cols as f32 + TILE_SPACING * (cols - 1) as f32;

        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - used_w) * 0.5).max(0.0));
            egui::Grid::new("items_grid")
                .num_columns(cols)
                .spacing(vec2(TILE_SPACING, TILE_SPACING))
                .show(ui, |ui| {
                    let total_items = PALETTE_ITEMS.len() + 1;
                    for i in 0..total_items {
                        if let Some(&(label, kind)) = PALETTE_ITEMS.get(i) {
                            let _ = tile(
                                ui,
                                label,
                                symbol::symbol_for(kind),
                                DragPayload::Palette { kind },
                                "Solte em qualquer posição do rung (condições antes das coils)",
                                tile_w,
                            );
                        } else {
                            let new_rung = tile(
                                ui,
                                "New Rung",
                                &symbol::NEW_RUNG,
                                DragPayload::NewRung,
                                "Arraste até as extremidades do START_RUNG (acima = anterior, abaixo = posterior) ou ao centro quando não houver rungs",
                                tile_w,
                            );
                            if new_rung.clicked() {
                                if let Ok(id) = self.studio_app.add_new_rung() {
                                    self.studio_app
                                        .set_selection(Selection::Rung(id as usize));
                                }
                            }
                        }
                        if (i + 1) % cols == 0 || i + 1 == total_items {
                            ui.end_row();
                        }
                    }
                });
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
                        ui.label(egui::RichText::new("Rung").weak());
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
                            .desired_rows(1)
                            .desired_width(f32::INFINITY),
                    );
                }
                ui.label(
                    egui::RichText::new("O comentário aparece acima do item no rung.")
                        .weak()
                        .small(),
                );

                section(ui, "Variáveis");
                let lhs_selected = operand_text(el.operand, self.studio_app.get_tags());
                let lhs_current = match el.operand {
                    Some(Operand::Tag(id)) => Some(id),
                    _ => None,
                };
                if let Some(chosen) = self.tag_selector(
                    ui,
                    if is_compare { "IN1" } else { "Valor" },
                    lhs_selected,
                    lhs_current,
                    bool_only,
                ) {
                    self.studio_app.set_element_tag(rung, slot, chosen);
                }
                if el.operand.is_none() {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        "Sem variável: escolha uma tag existente",
                    );
                }
                if is_compare {
                    let rhs_selected = operand_text(el.rhs, self.studio_app.get_tags());
                    let rhs_current = match el.rhs {
                        Some(Operand::Tag(id)) => Some(id),
                        _ => None,
                    };
                    if let Some(chosen) =
                        self.tag_selector(ui, "IN2", rhs_selected, rhs_current, false)
                    {
                        self.studio_app
                            .set_element_rhs(rung, slot, chosen.map(Operand::Tag));
                    }
                    if el.rhs.is_none() {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "Sem segundo operando: escolha outra variável",
                        );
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
                ui.strong(format!("Rung {index}"));
                ui.label(
                    egui::RichText::new("Zona: Rung (degrau do ladder)")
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
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
                if response.changed() {
                    self.studio_app.set_comment(index, comment);
                }
                ui.label(
                    egui::RichText::new("O comentário aparece acima do rung.")
                        .weak()
                        .small(),
                );
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Delete remove a rung inteira.").weak().small());
            }
            Selection::None => {
                ui.label("Selecione um item para ver detalhes, comentário e variáveis.");
                ui.label(
                    egui::RichText::new("Arraste 'New Rung' para inserir rungs.")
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
        label: &str,
        selected_text: String,
        current: Option<TagId>,
        bool_only: bool,
    ) -> Option<Option<TagId>> {
        let mut chosen = current;
        egui::ComboBox::from_label(label)
            .selected_text(selected_text)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, "vazio");
                for tag in self.studio_app.get_tags() {
                    if bool_only && tag.data_type != DataType::Bool {
                        continue;
                    }
                    ui.selectable_value(
                        &mut chosen,
                        Some(tag.id),
                        format!("{}", tag.name),
                    );
                }
            });
        if chosen != current {
            Some(chosen)
        } else {
            None
        }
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
