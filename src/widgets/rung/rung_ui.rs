//! Renderização egui + drag-and-drop do `RungWidget`.
//!
//! Reutiliza os pictogramas de `widgets::symbol`. Toda posição sem bloco é
//! preenchida pela `WIRE` (linha contínua); o quadrado pequeno sobre a linha
//! aparece só durante um drag, marcando onde o item pode ser solto.
//! As condições ficam sempre à esquerda das coils, e `END_RUNG` junto à margem.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, InnerResponse, Rect, Sense, Ui, pos2,
};
use logic_core::model::{LadderElementKind, Operand, Tag};

use crate::core::project::ProjectFunction;
use crate::widgets::symbol::symbol;

use super::rung::{DragPayload, RungWidget, Selection, SlotRef, Zone};

/// Largura da margem esquerda do rung reservada aos quadrados de inserção.
const GUTTER: f32 = 18.0;
const INSERT_SQUARE: f32 = 8.0;
/// Faixa superior (comentário do rung) e altura de cada linha do comentário do item.
const RUNG_COMMENT_H: f32 = 26.0;
const ITEM_COMMENT_LINE_H: f32 = 13.5;
/// Fonte dos comentários: monoespaçada (Hack, a fonte de código do egui), maior que o texto padrão.
const COMMENT_FONT_SIZE: f32 = 12.5;
const ITEM_COMMENT_MAX_LINES: usize = 3;

/// Ação produzida pela interação com um rung.
#[derive(Debug, Clone, Copy, Default)]
pub struct RungUiAction {
    pub drop: Option<(SlotRef, DragPayload)>,
    pub select: Option<Selection>,
    /// Índice onde uma nova rung deve ser inserida (acima ou abaixo desta).
    pub insert_rung: Option<usize>,
    /// Reordenação de rung: `(origem, destino)`.
    pub move_rung: Option<(usize, usize)>,
}

/// Desenha um rung e devolve drops, seleção e inserção para o chamador aplicar.
pub fn ui(
    ui: &mut Ui,
    widget: &RungWidget,
    rung_index: usize,
    tags: &[Tag],
    functions: &[ProjectFunction],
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
        let strong = ui.visuals().strong_text_color();
        let weak = ui.visuals().weak_text_color();
        let highlight = ui.visuals().selection.stroke.color;
        let error = ui.visuals().error_fg_color;

        let dragging_rung: Option<usize> = match egui::DragAndDrop::payload::<DragPayload>(ui.ctx())
            .as_deref()
        {
            Some(DragPayload::Rung { from }) => Some(*from),
            _ => None,
        };

        // Número do rung: clique seleciona, arrastar reordena o rung inteiro.
        let number_response = ui.add(
            egui::Label::new(format!("{:>2}", widget.id()))
                .sense(Sense::click_and_drag()),
        );
        let number_rect = number_response.rect;
        if number_response.clicked() {
            action.select = Some(Selection::Rung(rung_index));
        }
        number_response.dnd_set_drag_payload(DragPayload::Rung { from: rung_index });
        if number_response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        number_response.on_hover_text("Arraste para mover o degrau");

        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());

        // Dois quadrados pequenos na extremidade esquerda: inserir rung acima/abaixo.
        let sq_x = rect.min.x + GUTTER * 0.5;

        let dragging_new_rung = matches!(
            egui::DragAndDrop::payload::<DragPayload>(ui.ctx()).as_deref(),
            Some(DragPayload::NewRung)
        );

        // Os pontos de encaixe só aparecem enquanto "New Rung" está sendo arrastado.
        if dragging_new_rung {
            for (y, insert_at, hint) in [
                (
                    rect.min.y + 13.0,
                    rung_index,
                    "Inserir degrau anterior (acima)",
                ),
                (
                    rect.min.y + height - symbol::LABEL_BAND * 0.5,
                    rung_index + 1,
                    "Inserir degrau posterior (abaixo)",
                ),
            ] {
                let size = INSERT_SQUARE + 4.0;
                let sq_rect = Rect::from_center_size(pos2(sq_x, y), egui::vec2(size, size));
                let response = ui.allocate_rect(sq_rect, Sense::click());
                let hovered = response.dnd_hover_payload::<DragPayload>().is_some();
                let color = highlight;
                if hovered || response.hovered() {
                    ui.painter()
                        .rect_filled(sq_rect, 1.0, highlight.gamma_multiply(0.35));
                }
                ui.painter().rect_stroke(
                    sq_rect,
                    1.0,
                    egui::Stroke::new(1.6, color),
                    egui::StrokeKind::Outside,
                );
                if matches!(
                    response.dnd_release_payload::<DragPayload>().as_deref(),
                    Some(DragPayload::NewRung)
                ) {
                    action.insert_rung = Some(insert_at);
                }
                response.on_hover_text(hint);
            }
        }

        // Comentário do rung: texto discreto sem caixa, quebra de linha automática.
        let comment_rect = Rect::from_min_size(
            pos2(rect.min.x + GUTTER, rect.min.y),
            egui::vec2(width - GUTTER, RUNG_COMMENT_H),
        );
        let comment_response = ui.put(
            comment_rect,
            egui::TextEdit::multiline(comment)
                .frame(egui::Frame::new())
                .font(FontId::monospace(COMMENT_FONT_SIZE))
                .hint_text("sem comentários"),
        );
        if comment_response.hovered() || comment_response.has_focus() {
            ui.painter().hline(
                comment_rect.x_range(),
                comment_rect.max.y,
                egui::Stroke::new(1.0, highlight.gamma_multiply(0.7)),
            );
        }

        let symbol_y = rect.min.y + symbol::COMMENT_BAND;
        let rail_y = symbol_y + symbol::RAIL_ROWS[0] as f32 * scale;
        let line_y = rail_y + scale * 0.5;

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
        let start_response = ui.allocate_rect(start_rect, Sense::click() | Sense::drag());
        if start_response.clicked() {
            action.select = Some(Selection::Rung(rung_index));
        }
        start_response.dnd_set_drag_payload(DragPayload::Rung { from: rung_index });
        if start_response.hovered() && dragging_rung.is_none() {
            start_response.on_hover_text("Arraste para mover o degrau");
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
            egui::DragAndDrop::payload::<DragPayload>(ui.ctx()).and_then(|payload| match *payload {
                DragPayload::Palette { kind } | DragPayload::Block { kind, .. } => Some(kind),
                DragPayload::NewRung | DragPayload::NewFile | DragPayload::Rung { .. } => None,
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
            let hover_payload = response.dnd_hover_payload::<DragPayload>();
            let hovered = hover_payload.is_some();
            // Soltar um item da paleta sobre um bloco da mesma zona troca o tipo
            // preservando a configuração (modo substituir).
            let replace_mode = matches!(
                hover_payload.as_deref(),
                Some(DragPayload::Palette { kind }) if Zone::from_kind(*kind) == Some(slot.zone)
            );

            match element {
                Some(el) => {
                    let selected = selection
                        == (Selection::Element {
                            rung: rung_index,
                            slot,
                        });
                    let is_compare = matches!(
                        el.kind,
                        LadderElementKind::Equal | LadderElementKind::NotEqual
                    );
                    let is_function = el.kind == LadderElementKind::Function;
                    let missing_var = if is_function {
                        el.function.is_none()
                    } else {
                        el.operand.is_none() || (is_compare && el.rhs.is_none())
                    };
                    let dragging_this = egui::DragAndDrop::payload::<DragPayload>(ui.ctx())
                        .as_deref()
                        == Some(&DragPayload::Block {
                            rung: widget.id(),
                            from: slot,
                            kind: el.kind,
                        });
                    if missing_var {
                        // Endereço nulo: destaca o item até uma tag ser escolhida.
                        ui.painter().rect_filled(
                            slot_rect.shrink(2.0),
                            2.0,
                            error.gamma_multiply(0.14),
                        );
                    }
                    let color = if selected {
                        highlight
                    } else if missing_var {
                        error
                    } else if dragging_this {
                        weak
                    } else {
                        strong
                    };
                    if replace_mode {
                        // Pré-visualização do modo substituir: fundo + contorno.
                        ui.painter().rect_filled(
                            slot_rect.shrink(2.0),
                            3.0,
                            highlight.gamma_multiply(0.18),
                        );
                    }
                    symbol::paint_cell(ui, symbol::symbol_for(el.kind), origin, scale, color);
                    if replace_mode {
                        ui.painter().rect_stroke(
                            slot_rect.shrink(2.0),
                            3.0,
                            egui::Stroke::new(1.5, highlight),
                            egui::StrokeKind::Inside,
                        );
                    }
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

                    // Comentário do item: preenche de cima para baixo, sem subir
                    // sobre o comentário do rung.
                    if let Some(item_comment) = widget.element_comment(slot) {
                        if !item_comment.trim().is_empty() {
                            let font = FontId::monospace(COMMENT_FONT_SIZE);
                            let lines = wrap_comment(
                                ui,
                                item_comment,
                                cell * 1.7,
                                font.clone(),
                                ITEM_COMMENT_MAX_LINES,
                            );
                            let first_y = rect.min.y + RUNG_COMMENT_H + 2.0;
                            for (i, line) in lines.iter().enumerate() {
                                ui.painter().text(
                                    pos2(cx, first_y + i as f32 * ITEM_COMMENT_LINE_H),
                                    Align2::CENTER_TOP,
                                    line,
                                    font.clone(),
                                    if selected { highlight } else { weak },
                                );
                            }
                        }
                    }

                    // Estilo TIA Portal: IN1 acima do bloco, IN2 abaixo.
                    let label_font = FontId::proportional(12.0);
                    if is_compare {
                        ui.painter().text(
                            pos2(cx, symbol_y - 3.0),
                            Align2::CENTER_BOTTOM,
                            operand_label(el.operand, tags),
                            label_font.clone(),
                            if el.operand.is_none() { error } else { strong },
                        );
                        ui.painter().text(
                            pos2(cx, symbol_y + cell + 4.0),
                            Align2::CENTER_TOP,
                            operand_label(el.rhs, tags),
                            label_font,
                            if el.rhs.is_none() { error } else { strong },
                        );
                    } else if is_function {
                        let label = el
                            .function
                            .and_then(|id| functions.iter().find(|f| f.id == id))
                            .map(|f| f.name.clone())
                            .unwrap_or_else(|| "sem função".to_owned());
                        ui.painter().text(
                            pos2(cx, symbol_y + cell + 4.0),
                            Align2::CENTER_TOP,
                            label,
                            label_font,
                            if el.function.is_none() { error } else { strong },
                        );
                    } else {
                        let label_y = symbol_y + cell + 4.0;
                        ui.painter().text(
                            pos2(cx, label_y),
                            Align2::CENTER_TOP,
                            operand_label(el.operand, tags),
                            label_font,
                            if el.operand.is_none() { error } else { strong },
                        );
                        if el.operand.is_none() {
                            ui.painter().text(
                                pos2(cx, label_y + 15.0),
                                Align2::CENTER_TOP,
                                "sem variável",
                                FontId::proportional(10.0),
                                error,
                            );
                        }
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

            // Durante o arraste de um rung inteiro o payload pertence à
            // reordenação de rungs, não ao slot.
            if dragging_rung.is_none() {
                if let Some(payload) = response.dnd_release_payload::<DragPayload>() {
                    action.drop = Some((slot, *payload));
                }
            }
        }

        // Alvo de soltura do arraste de rung: metade superior = antes deste
        // rung, metade inferior = depois. A linha indica a posição de inserção.
        if let Some(from) = dragging_rung {
            let row_rect = number_rect.union(rect);
            if ui.rect_contains_pointer(row_rect) {
                let pointer_y = ui
                    .ctx()
                    .input(|i| i.pointer.interact_pos())
                    .map_or(row_rect.center().y, |p| p.y);
                let insert_at = if pointer_y < row_rect.center().y {
                    rung_index
                } else {
                    rung_index + 1
                };
                let dst = if from < insert_at { insert_at - 1 } else { insert_at };
                if dst != from {
                    let y = if insert_at == rung_index {
                        row_rect.min.y
                    } else {
                        row_rect.max.y
                    };
                    ui.painter()
                        .hline(row_rect.x_range(), y, egui::Stroke::new(3.0, highlight));
                    if ui.ctx().input(|i| i.pointer.any_released()) {
                        action.move_rung = Some((from, insert_at));
                    }
                }
            }
        }

        action
    })
}

/// Ponto central de soltura quando o programa ainda não tem nenhum rung.
/// Aceita o drop (ou clique) de "New Rung" para criar a primeira rung.
pub fn empty_program_ui(ui: &mut Ui) -> Option<usize> {
    let height = ui.available_height().clamp(140.0, 360.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    let center = rect.center();
    let dragging_new_rung = matches!(
        egui::DragAndDrop::payload::<DragPayload>(ui.ctx()).as_deref(),
        Some(DragPayload::NewRung)
    );

    let size = if dragging_new_rung { 14.0 } else { 10.0 };
    let sq_rect = Rect::from_center_size(center, egui::vec2(size, size));
    let response = ui.allocate_rect(sq_rect, Sense::click());
    let hovered = response.dnd_hover_payload::<DragPayload>().is_some();
    let active = dragging_new_rung || hovered || response.hovered();
    let highlight = ui.visuals().selection.stroke.color;
    let weak = ui.visuals().weak_text_color();
    let color = if active { highlight } else { weak };

    if active {
        ui.painter()
            .rect_filled(sq_rect, 1.0, highlight.gamma_multiply(0.3));
    }
    ui.painter().rect_stroke(
        sq_rect,
        1.0,
        egui::Stroke::new(if active { 1.6 } else { 1.0 }, color),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(center.x, sq_rect.max.y + 10.0),
        Align2::CENTER_TOP,
        "Solte 'Novo degrau' aqui para criar o primeiro degrau",
        FontId::proportional(12.0),
        color,
    );

    if response.clicked()
        || matches!(
            response.dnd_release_payload::<DragPayload>().as_deref(),
            Some(DragPayload::NewRung)
        )
    {
        Some(0)
    } else {
        None
    }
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

/// Nome da variável ou valor literal; o id da tag é interno.
fn operand_label(operand: Option<Operand>, tags: &[Tag]) -> String {
    match operand {
        Some(Operand::Tag(id)) => tags
            .iter()
            .find(|tag| tag.id == id)
            .map(|tag| tag.name.clone())
            .unwrap_or_else(|| "?".to_owned()),
        Some(Operand::Literal(value)) => match value {
            logic_core::model::Value::Bool(v) => v.to_string(),
            logic_core::model::Value::Int(v) => v.to_string(),
            logic_core::model::Value::Real(v) => v.to_string(),
            logic_core::model::Value::Time(v) => format!("{v} ms"),
        },
        None => "?".to_owned(),
    }
}

/// Quebra o comentário em linhas que caibam em `max_width`, até `max_lines`.
fn wrap_comment(
    ui: &Ui,
    text: &str,
    max_width: f32,
    font: FontId,
    max_lines: usize,
) -> Vec<String> {
    let measure = |s: &str| {
        ui.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
    };

    // Quebra um parágrafo em linhas que caibam em `max_width`, adicionando-as
    // de cima para baixo (primeira linha no topo, próximas abaixo).
    let wrap_paragraph = |paragraph: &str, out: &mut Vec<String>| {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if measure(&candidate) <= max_width {
                current = candidate;
                continue;
            }
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            if measure(word) <= max_width {
                current = word.to_owned();
            } else {
                for ch in word.chars() {
                    let next = format!("{current}{ch}");
                    if !current.is_empty() && measure(&next) > max_width {
                        out.push(std::mem::take(&mut current));
                    }
                    current = next;
                }
            }
        }
        out.push(current);
    };

    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.lines() {
        wrap_paragraph(paragraph, &mut lines);
        if lines.len() >= max_lines {
            break;
        }
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            while !last.is_empty() && measure(&format!("{last}…")) > max_width {
                last.pop();
            }
            last.push('…');
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::app::app::StudioApp;

    #[test]
    fn item_comment_wraps_downward_and_keeps_explicit_lines() {
        let ctx = egui::Context::default();
        let mut wrapped = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::Area::new(egui::Id::unique("wrap_probe")).show(ctx, |ui| {
                wrapped = wrap_comment(
                    ui,
                    "linha um\ncomentário bem longo que precisa quebrar em mais de uma linha",
                    60.0,
                    FontId::proportional(10.5),
                    3,
                );
            });
        });
        output.textures_delta.clear();

        assert_eq!(wrapped.first().map(String::as_str), Some("linha um"));
        assert!(wrapped.len() >= 3);
        assert!(wrapped.last().unwrap().ends_with('…'));

        // Sem quebra explícita, continua preenchendo linhas de cima para baixo.
        let mut wrapped2 = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::Area::new(egui::Id::unique("wrap_probe2")).show(ctx, |ui| {
                wrapped2 = wrap_comment(
                    ui,
                    "palavra1 palavra2 palavra3 palavra4 palavra5",
                    60.0,
                    FontId::proportional(10.5),
                    3,
                );
            });
        });
        output.textures_delta.clear();
        assert!(wrapped2.len() > 1);
    }

    #[test]
    fn rung_insertion_squares_are_hidden_without_new_rung_drag() {
        let ctx = egui::Context::default();
        let mut app = StudioApp::default();
        app.add_new_rung().unwrap();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let (tags, rungs, comments) = app.ui_parts_mut();
                let comment = comments.entry(0).or_default();
                let _ = super::ui(
                    ui,
                    &rungs[0],
                    0,
                    tags,
                    &[],
                    comment,
                    2.5,
                    Selection::None,
                );
            });
        });
        let square_size = INSERT_SQUARE + 4.0;
        let squares = output
            .shapes
            .iter()
            .filter(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) => {
                    (r.rect.width() - square_size).abs() < 0.5
                        && (r.rect.height() - square_size).abs() < 0.5
                }
                _ => false,
            })
            .count();
        assert_eq!(squares, 0);
        output.textures_delta.clear();
    }
}
