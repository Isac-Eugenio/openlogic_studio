//! Renderização egui + drag-and-drop do `RungWidget`.
//!
//! Reutiliza os pictogramas de `widgets::symbol`. Toda posição sem bloco é
//! preenchida pela `WIRE` (linha contínua); o quadrado pequeno sobre a linha
//! aparece só durante um drag, marcando onde o item pode ser solto.
//! As condições ficam sempre à esquerda das coils, e `END_RUNG` junto à margem.

use eframe::egui::{self, Align2, Color32, FontId, InnerResponse, Rect, Sense, Ui, pos2};
use logic_core::model::{LadderElementKind, Operand, Tag};

use crate::widgets::symbol::symbol;

use super::rung::{DragPayload, RungWidget, Selection, SlotRef};

/// Ação produzida pela interação com um rung.
#[derive(Debug, Clone, Copy, Default)]
pub struct RungUiAction {
    pub drop: Option<(SlotRef, DragPayload)>,
    pub select: Option<Selection>,
}

/// Desenha um rung e devolve drops e seleção para o chamador aplicar.
pub fn ui(
    ui: &mut Ui,
    widget: &RungWidget,
    rung_index: usize,
    tags: &[Tag],
    comment: &mut String,
    scale: f32,
    selection: Selection,
) -> InnerResponse<RungUiAction> {
    let cell = symbol::cell_size(scale);
    let height = symbol::annotated_rung_height(scale);
    let min_cells = widget.columns() + 2; // START + colunas + END
    let available_cells = (ui.available_width() / cell).floor() as usize;
    let total_cells = available_cells.max(min_cells);
    let width = total_cells as f32 * cell;

    ui.horizontal(|ui| {
        let mut action = RungUiAction::default();
        ui.label(format!("{:>2}", widget.id()));
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());

        // Comentário do rung (faixa acima, independente do pictograma).
        let comment_rect = Rect::from_min_size(
            rect.min,
            egui::vec2(width, symbol::COMMENT_BAND - 2.0),
        );
        ui.put(
            comment_rect,
            egui::TextEdit::singleline(comment).hint_text("comentário do rung"),
        );

        let symbol_y = rect.min.y + symbol::COMMENT_BAND;
        let rail_y = symbol_y + symbol::RAIL_ROWS[0] as f32 * scale;
        let line_y = rail_y + scale * 0.5;
        let strong = ui.visuals().strong_text_color();
        let weak = ui.visuals().weak_text_color();
        let highlight = ui.visuals().selection.stroke.color;

        let cell_origin = |index: usize| pos2(rect.min.x + index as f32 * cell, symbol_y);

        let rung_selected = selection == Selection::Rung(rung_index)
            || matches!(selection, Selection::Element { rung, .. } if rung == rung_index);
        let line_color = if rung_selected { highlight } else { strong };

        // Destaque da linha quando o rung ou um de seus elementos está selecionado.
        if rung_selected {
            let band = Rect::from_min_max(
                pos2(rect.min.x, rail_y - scale * 0.6),
                pos2(rect.max.x, rail_y + scale * 1.6),
            );
            ui.painter()
                .rect_filled(band, 2.0, highlight.gamma_multiply(0.22));
        }

        // Trilhos fixos: START_RUNG na margem esquerda (seleciona o rung inteiro)
        // e END_RUNG na margem direita.
        let start_rect = Rect::from_min_size(cell_origin(0), egui::vec2(cell, cell));
        let start_response = ui.allocate_rect(start_rect, Sense::click());
        if start_response.clicked() {
            action.select = Some(Selection::Rung(rung_index));
        }
        symbol::paint_cell(
            ui,
            &symbol::START_RUNG,
            cell_origin(0),
            scale,
            if selection == Selection::Rung(rung_index) {
                highlight
            } else {
                line_color
            },
        );
        symbol::paint_cell(
            ui,
            &symbol::END_RUNG,
            cell_origin(total_cells - 1),
            scale,
            line_color,
        );

        let dragged: Option<LadderElementKind> =
            egui::DragAndDrop::payload::<DragPayload>(ui.ctx()).map(|payload| match *payload {
                DragPayload::Palette { kind } | DragPayload::Block { kind, .. } => kind,
            });

        // Linha preenche TODOS os espaços vazios (gaps, wire central e fio até a margem).
        let occupied_cols: Vec<u16> = widget.rung().elements.iter().map(|el| el.col).collect();
        for cell_index in 1..total_cells - 1 {
            let col = (cell_index - symbol::ELEMENT_OFFSET as usize) as u16;
            if !occupied_cols.contains(&col) {
                symbol::paint_cell(ui, &symbol::WIRE, cell_origin(cell_index), scale, line_color);
            }
        }

        for (slot, col, element) in widget.slots() {
            let cell_index = col as usize + symbol::ELEMENT_OFFSET as usize;
            let origin = cell_origin(cell_index);
            let slot_rect = Rect::from_min_size(origin, egui::vec2(cell, cell));
            let cx = origin.x + cell * 0.5;

            let response = ui.allocate_rect(slot_rect, Sense::click() | Sense::drag());
            let hovered = response.dnd_hover_payload::<DragPayload>().is_some();

            match element {
                Some(el) => {
                    let selected = selection
                        == (Selection::Element {
                            rung: rung_index,
                            slot,
                        });
                    let dragging_this = egui::DragAndDrop::payload::<DragPayload>(ui.ctx())
                        .as_deref()
                        == Some(&DragPayload::Block {
                            rung: widget.id(),
                            from: slot,
                            kind: el.kind,
                        });
                    let color = if selected {
                        highlight
                    } else if dragging_this {
                        weak
                    } else {
                        strong
                    };
                    symbol::paint_cell(ui, symbol::symbol_for(el.kind), origin, scale, color);
                    response.dnd_set_drag_payload(DragPayload::Block {
                        rung: widget.id(),
                        from: slot,
                        kind: el.kind,
                    });
                    if response.clicked() {
                        action.select = Some(Selection::Element {
                            rung: rung_index,
                            slot,
                        });
                    }
                    if dragged.is_some() {
                        paint_anchor(
                            ui,
                            cx,
                            line_y,
                            cell,
                            highlight,
                            hovered,
                            if hovered { 2.0 } else { 1.0 },
                        );
                    }
                }
                None => {
                    // Posição livre: a linha já foi desenhada; quadrado pequeno só no drag.
                    if dragged.is_some() {
                        paint_anchor(
                            ui,
                            cx,
                            line_y,
                            cell,
                            if hovered { highlight } else { weak },
                            hovered,
                            if hovered { 2.0 } else { 1.0 },
                        );
                    } else if response.clicked() {
                        action.select = Some(Selection::None);
                    }
                }
            }

            if let Some(payload) = response.dnd_release_payload::<DragPayload>() {
                action.drop = Some((slot, *payload));
            }

            if let Some(el) = element {
                let label_y = symbol_y + cell + 2.0;
                let (name, address) = label_for(el.operand, tags);
                ui.painter().text(
                    pos2(cx, label_y),
                    Align2::CENTER_TOP,
                    name,
                    FontId::proportional(12.0),
                    strong,
                );
                if !address.is_empty() {
                    ui.painter().text(
                        pos2(cx, label_y + 15.0),
                        Align2::CENTER_TOP,
                        address,
                        FontId::proportional(10.0),
                        weak,
                    );
                }
            }
        }

        action
    })
}

/// Quadrado pequeno centrado sobre a linha do rung (indicador de soltura).
fn paint_anchor(
    ui: &Ui,
    cx: f32,
    line_y: f32,
    cell: f32,
    color: Color32,
    filled: bool,
    stroke_width: f32,
) {
    let anchor = Rect::from_center_size(pos2(cx, line_y), egui::vec2(cell * 0.16, cell * 0.16));
    if filled {
        ui.painter().rect_filled(anchor, 2.0, color);
    } else {
        ui.painter().rect_stroke(
            anchor,
            2.0,
            egui::Stroke::new(stroke_width, color),
            egui::StrokeKind::Outside,
        );
    }
}

pub fn rung_width(widget: &RungWidget, scale: f32) -> f32 {
    (widget.columns() as f32 + 2.0) * symbol::cell_size(scale)
}

fn label_for(operand: Option<Operand>, tags: &[Tag]) -> (String, String) {
    match operand {
        Some(Operand::Tag(id)) => {
            let name = tags
                .iter()
                .find(|tag| tag.id == id)
                .map(|tag| tag.name.as_str())
                .unwrap_or("?");
            (name.to_owned(), format!("#{id}"))
        }
        Some(Operand::Literal(value)) => ("literal".to_owned(), format!("{value:?}")),
        None => ("—".to_owned(), String::new()),
    }
}
