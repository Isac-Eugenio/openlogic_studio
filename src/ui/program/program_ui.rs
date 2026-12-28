use egui::{InnerResponse, Ui};
use logic_core::model::Operand;

use crate::{models::symbols, ui::app::app::StudioApp};

pub struct ProgramUi<'a> {
    studio_app: &'a mut StudioApp,
}

impl<'a> ProgramUi<'a> {
    pub fn new(studio: &'a mut StudioApp) -> Self {
        Self { studio_app: studio }
    }

    pub fn ui(&mut self, ui: &mut Ui) -> InnerResponse<()> {
        let rungs: std::vec::Vec<_> = self.studio_app.get_rungs().to_vec();
        let tags: std::vec::Vec<_> = self.studio_app.get_tags().to_vec();

        egui::CentralPanel::default().show(ui, |ui| {
            StudioApp::pane_title_bar(ui, "Programa", self.studio_app.get_show_program_mut());
            egui::ScrollArea::both()
                .id_salt("program_scroll")
                .show(ui, |ui| {
                    const SCALE: f32 = 2.5;
                    let color = ui.visuals().strong_text_color();

                    if rungs.is_empty() {
                        ui.label("Nenhum rung. Adicione elementos para começar.");
                    }

                    for (index, rung) in rungs.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("{:>2}", rung.id));
                            let width = symbols::rung_width(rung, SCALE);
                            let height = symbols::annotated_rung_height(SCALE);
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(width, height),
                                egui::Sense::hover(),
                            );

                            // Comentário do rung: texto livre, independente do símbolo.
                            let mut comment = self
                                .studio_app
                                .get_comment(index)
                                .map(str::to_owned)
                                .unwrap_or_default();
                            let comment_rect = egui::Rect::from_min_size(
                                rect.min,
                                egui::vec2(width, symbols::COMMENT_BAND - 2.0),
                            );
                            let response = ui.put(
                                comment_rect,
                                egui::TextEdit::singleline(&mut comment)
                                    .hint_text("comentário do rung"),
                            );
                            if response.changed() {
                                self.studio_app.set_comment(index, comment);
                            }

                            // Símbolos + nome/endereço da tag, na mesma coluna.
                            symbols::paint_annotated_rung(ui, rung, rect.min, SCALE, color, |el| {
                                match el.operand {
                                    Some(Operand::Tag(id)) => {
                                        let name = tags
                                            .iter()
                                            .find(|tag| tag.id == id)
                                            .map(|tag| tag.name.as_str())
                                            .unwrap_or("?");
                                        (name.to_owned(), format!("#{id}"))
                                    }
                                    Some(Operand::Literal(value)) => {
                                        ("literal".to_owned(), format!("{value:?}"))
                                    }
                                    None => ("—".to_owned(), String::new()),
                                }
                            });
                        });
                        ui.add_space(16.0);
                    }

                    // Placeholder da próxima rung (`|-*`), base para a rung como objeto.
                    ui.horizontal(|ui| {
                        ui.label(" +");
                        let width = symbols::new_rung_width(SCALE);
                        let height = symbols::annotated_rung_height(SCALE);
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                        let symbol_y = rect.min.y + symbols::COMMENT_BAND;
                        symbols::paint_new_rung(
                            ui,
                            egui::pos2(rect.min.x, symbol_y),
                            SCALE,
                            ui.visuals().weak_text_color(),
                        );
                    });
                });
        })
    }
}