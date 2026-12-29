use egui::{Align2, CursorIcon, FontId, InnerResponse, Pos2, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use logic_core::model::{LadderElementKind, Operand};

use crate::{
    ui::app::app::StudioApp,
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
            .default_size(260.0)
            .min_size(200.0)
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
                    for (label, kind) in PALETTE_ITEMS {
                        let _ = tile(
                            ui,
                            label,
                            symbol::symbol_for(kind),
                            DragPayload::Palette { kind },
                            "Solte em qualquer posição do rung (condições antes das coils)",
                            tile_w,
                        );
                        ui.end_row();
                    }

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
                            self.studio_app.set_selection(Selection::Rung(id as usize));
                        }
                    }
                    ui.end_row();
                });
        });
    }

    fn properties_ui(&mut self, ui: &mut Ui, selection: Selection) {
        match selection {
            Selection::Element { rung, slot } => {
                if let Some(el) = self.studio_app.get_element(rung, slot).copied() {
                    ui.strong(kind_label(el.kind));
                    ui.label(format!(
                        "Endereço: rung {} · col {} · row {}",
                        el.rung, el.col, el.row
                    ));
                    ui.separator();
                    let current = match el.operand {
                        Some(Operand::Tag(id)) => Some(id),
                        _ => None,
                    };
                    let current_label = match current {
                        Some(id) => self
                            .studio_app
                            .get_tags()
                            .iter()
                            .find(|tag| tag.id == id)
                            .map(|tag| format!("{} (#{})", tag.name, tag.id))
                            .unwrap_or_else(|| format!("#{id}")),
                        None => "(nulo)".to_owned(),
                    };
                    let mut chosen = current;
                    egui::ComboBox::from_label("Variável")
                        .selected_text(current_label)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut chosen, None, "(nulo)");
                            for tag in self.studio_app.get_tags() {
                                ui.selectable_value(
                                    &mut chosen,
                                    Some(tag.id),
                                    format!("{} (#{}: {:?})", tag.name, tag.id, tag.value),
                                );
                            }
                        });
                    if chosen != current {
                        self.studio_app.set_element_tag(rung, slot, chosen);
                    }
                    if current.is_none() {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            "Sem variável: escolha uma tag existente",
                        );
                    }
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Delete remove o item selecionado").weak().small());
                }
            }
            Selection::Rung(index) => {
                ui.strong(format!("Rung {index}"));
                if let Some(comment) = self.studio_app.get_comment(index) {
                    if !comment.is_empty() {
                        ui.label(format!("Comentário: {comment}"));
                    }
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Delete remove a rung inteira.").weak().small());
            }
            Selection::None => {
                ui.label("Selecione um item para escolher sua variável.");
                ui.label(egui::RichText::new("Arraste 'New Rung' para inserir rungs.")
                    .weak()
                    .small());
            }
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
