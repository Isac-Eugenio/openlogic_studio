use std::collections::BTreeMap;

use eframe::egui;
use egui::MenuBar;
use logic_core::model::{Element, LadderElementKind, Operand, Program, Rung, Tag, Value};
use logic_protocol::{EspChip::Esp32c3, TargetSetup};
use openlogic_studio::symbols;

struct StudioApp {
    repo: openlogic_studio::CoreRepository,
    comments: BTreeMap<usize, String>,
    show_items: bool,
    show_properties: bool,
    show_project: bool,
    show_program: bool,
    items_height: f32,
}

impl StudioApp {
    fn new() -> Self {
        let mut repo = openlogic_studio::CoreRepository::new();
        let pg = Program {
            target: TargetSetup::new(Esp32c3),
            tags: vec![
                Tag::new(1, "name", Value::Bool(false)),
                Tag::new(2, "Bomba", Value::Bool(false)),
                Tag::new(3, "variavel", Value::Bool(false)),
            ],
            rungs: vec![
                Rung {
                    id: 0,
                    elements: vec![
                        Element {
                            col: 0,
                            rung: 0,
                            row: 0,
                            operand: Some(Operand::Tag(1)),
                            kind: LadderElementKind::NormalOpen,
                            rhs: None,
                        },
                        Element {
                            col: 2,
                            rung: 0,
                            row: 0,
                            operand: Some(Operand::Tag(2)),
                            kind: LadderElementKind::Coil,
                            rhs: None,
                        },
                    ],
                },
                Rung {
                    id: 0,
                    elements: vec![
                        Element {
                            col: 0,
                            rung: 0,
                            row: 0,
                            operand: Some(Operand::Tag(1)),
                            kind: LadderElementKind::NormalClosed,
                            rhs: None,
                        },
                        Element {
                            col: 2,
                            rung: 0,
                            row: 0,
                            operand: Some(Operand::Tag(2)),
                            kind: LadderElementKind::SetBool,
                            rhs: None,
                        },
                    ],
                },
                Rung {
                    id: 0,
                    elements: vec![
                        Element {
                            col: 0,
                            rung: 0,
                            row: 0,
                            operand: Some(Operand::Tag(1)),
                            kind: LadderElementKind::Equal,
                            rhs: Some(Operand::Literal(Value::Bool(false))),
                        },
                        Element {
                            col: 2,
                            rung: 0,
                            row: 0,
                            operand: Some(Operand::Tag(2)),
                            kind: LadderElementKind::ResetBool,
                            rhs: None,
                        },
                    ],
                },
            ],
        };
        repo.replace_program(pg);
        let _ = repo.compile();
        let _ = repo.load();

        Self {
            repo,
            comments: BTreeMap::new(),
            show_items: true,
            show_properties: true,
            show_project: true,
            show_program: true,
            items_height: 400.0,
        }
    }

    fn pane_title_bar(ui: &mut egui::Ui, title: &str, open: &mut bool) {
        ui.horizontal(|ui| {
            ui.strong(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if *open { "—" } else { "□" };
                if ui
                    .small_button(label)
                    .on_hover_text(if *open { "Minimizar" } else { "Restaurar" })
                    .clicked()
                {
                    *open = !*open;
                }
            });
        });
        ui.separator();
    }
}

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("menu_bar").show(ui, |ui| {
            MenuBar::new().ui(ui, |ui| {
                ui.menu_button("Arquivo", |ui| {
                    let _ = ui.button("Novo");
                    let _ = ui.button("Abrir");
                    let _ = ui.button("Salvar");
                });
                ui.menu_button("Editar", |_ui| {});
                ui.menu_button("Exibir", |ui| {
                    ui.checkbox(&mut self.show_items, "Itens");
                    ui.checkbox(&mut self.show_properties, "Propriedades");
                    ui.checkbox(&mut self.show_project, "Projeto");
                    ui.checkbox(&mut self.show_program, "Programa");
                });
            });
        });

        egui::Panel::right("left_panel")
            .resizable(true)
            .default_size(260.0)
            .min_size(180.0)
            .show(ui, |ui| {
                let total = ui.available_height().max(120.0);
                let min_props = 80.0;
                let min_items = 80.0;
                let splitter_h = 6.0;

                // Items (topo)
                Self::pane_title_bar(ui, "Itens", &mut self.show_items);
                let items_h = if self.show_items {
                    self.items_height
                        .clamp(min_items, total - min_props - splitter_h - 40.0)
                } else {
                    0.0
                };
                if self.show_items {
                    egui::ScrollArea::vertical()
                        .id_salt("items_scroll")
                        .max_height(items_h)
                        .show(ui, |ui| {
                            ui.label("• Contato NA");
                            ui.label("• Contato NF");
                            ui.label("• Bobina");
                            ui.label("• Set");
                            ui.label("• Reset");
                            ui.label("• Equal");
                            ui.label("• NotEqual");
                        });
                    // splitter
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), splitter_h),
                        egui::Sense::drag(),
                    );
                    if response.dragged() {
                        self.items_height += response.drag_delta().y;
                    }
                    if response.hovered() || response.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    }
                    let color = if response.dragged() || response.hovered() {
                        ui.visuals().widgets.active.bg_fill
                    } else {
                        ui.visuals().widgets.noninteractive.bg_stroke.color
                    };
                    ui.painter().hline(
                        rect.x_range(),
                        rect.center().y,
                        egui::Stroke::new(1.0, color),
                    );
                }

                // Propriedades (fundo)
                Self::pane_title_bar(ui, "Propriedades", &mut self.show_properties);
                if self.show_properties {
                    egui::ScrollArea::vertical()
                        .id_salt("props_scroll")
                        .show(ui, |ui| {
                            ui.label("Selecione um elemento para ver suas propriedades.");
                            ui.separator();
                            ui.label(format!("Tags: {}", self.repo.program().tags.len()));
                            ui.label(format!("Rungs: {}", self.repo.program().rungs.len()));
                            ui.label(format!("Target: {:?}", self.repo.program().target.chip));
                        });
                }
            });

        egui::Panel::left("right_panel")
            .resizable(true)
            .default_size(220.0)
            .min_size(160.0)
            .show(ui, |ui| {
                Self::pane_title_bar(ui, "Projeto", &mut self.show_project);
                if self.show_project {
                    egui::ScrollArea::vertical()
                        .id_salt("project_scroll")
                        .show(ui, |ui| {
                            ui.collapsing("Projeto", |ui| {
                                ui.label("main (programa)");
                                ui.collapsing("Tags", |ui| {
                                    for tag in &self.repo.program().tags {
                                        ui.label(format!(
                                            "{}: {} ({:?})",
                                            tag.id, tag.name, tag.data_type
                                        ));
                                    }
                                });
                            });
                        });
                }
            });

        egui::CentralPanel::default().show(ui, |ui| {
            Self::pane_title_bar(ui, "Programa", &mut self.show_program);
            egui::ScrollArea::both()
                .id_salt("program_scroll")
                .show(ui, |ui| {
                    const SCALE: f32 = 2.5;
                    let color = ui.visuals().strong_text_color();
                    let program = self.repo.program();
                    if program.rungs.is_empty() {
                        ui.label("Nenhum rung. Adicione elementos para começar.");
                    }
                    for (index, rung) in program.rungs.iter().enumerate() {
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
                                .comments
                                .get(&index)
                                .cloned()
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
                                self.comments.insert(index, comment);
                            }

                            // Símbolos + nome/endereço da tag, na mesma coluna.
                            symbols::paint_annotated_rung(
                                ui,
                                rung,
                                rect.min,
                                SCALE,
                                color,
                                |el| match el.operand {
                                    Some(Operand::Tag(id)) => {
                                        let name = program
                                            .tag(id)
                                            .map(|tag| tag.name.as_str())
                                            .unwrap_or("?");
                                        (name.to_owned(), format!("#{id}"))
                                    }
                                    Some(Operand::Literal(value)) => {
                                        ("literal".to_owned(), format!("{value:?}"))
                                    }
                                    None => ("—".to_owned(), String::new()),
                                },
                            );
                        });
                        ui.add_space(16.0);
                    }

                    // Placeholder da próxima rung (`|-*`), base para a rung como objeto.
                    ui.horizontal(|ui| {
                        ui.label(" +");
                        let width = symbols::new_rung_width(SCALE);
                        let height = symbols::annotated_rung_height(SCALE);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(width, height),
                            egui::Sense::hover(),
                        );
                        let symbol_y = rect.min.y + symbols::COMMENT_BAND;
                        symbols::paint_new_rung(
                            ui,
                            egui::pos2(rect.min.x, symbol_y),
                            SCALE,
                            ui.visuals().weak_text_color(),
                        );
                    });
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "OpenLogic Studio",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(StudioApp::new()))),
    )
}
