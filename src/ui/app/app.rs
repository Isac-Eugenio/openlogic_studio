use std::collections::BTreeMap;

use heapless::Vec;
use logic_core::model::{Element, LadderElementKind, Operand, Program, Rung, Tag, Value};
use logic_protocol::{EspChip::Esp32c3, TargetSetup};

use crate::core::repository::CoreRepository;

const MAX_TAGS: usize = 64;
const MAX_RUNGS: usize = 64;

pub struct StudioApp {
    repo: CoreRepository,
    comments: BTreeMap<usize, String>,
    show_items: bool,
    show_properties: bool,
    show_project: bool,
    show_program: bool,
    items_height: f32,

    target: TargetSetup,
    tags: Vec<Tag, MAX_TAGS>,
    rungs: Vec<Rung, MAX_RUNGS>,
}

impl Default for StudioApp {
    fn default() -> Self {
        Self {
            repo: CoreRepository::new(),
            comments: BTreeMap::new(),
            show_items: true,
            show_properties: true,
            show_project: true,
            show_program: true,
            items_height: 400.0,
            target: TargetSetup::new(Esp32c3),
            tags: Vec::new(),
            rungs: Vec::new(),
        }
    }
}

impl StudioApp {
    pub fn new() -> Self {
        let mut app = Self::default();

        let _ = app.add_tag(Tag::new(1, "name", Value::Bool(false)));
        let _ = app.add_tag(Tag::new(2, "Bomba", Value::Bool(false)));
        let _ = app.add_tag(Tag::new(3, "variavel", Value::Bool(false)));

        let _ = app.add_rung(Rung {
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
        });

        let _ = app.add_rung(Rung {
            id: 1,
            elements: vec![
                Element {
                    col: 0,
                    rung: 1,
                    row: 0,
                    operand: Some(Operand::Tag(1)),
                    kind: LadderElementKind::NormalClosed,
                    rhs: None,
                },
                Element {
                    col: 2,
                    rung: 1,
                    row: 0,
                    operand: Some(Operand::Tag(2)),
                    kind: LadderElementKind::SetBool,
                    rhs: None,
                },
            ],
        });

        let _ = app.add_rung(Rung {
            id: 2,
            elements: vec![
                Element {
                    col: 0,
                    rung: 2,
                    row: 0,
                    operand: Some(Operand::Tag(1)),
                    kind: LadderElementKind::Equal,
                    rhs: Some(Operand::Literal(Value::Bool(false))),
                },
                Element {
                    col: 2,
                    rung: 2,
                    row: 0,
                    operand: Some(Operand::Tag(2)),
                    kind: LadderElementKind::ResetBool,
                    rhs: None,
                },
            ],
        });

        app.sync_repo();
        app
    }

    // --- Target ---
    pub fn get_target(&self) -> &TargetSetup {
        &self.target
    }

    pub fn set_target(&mut self, target: TargetSetup) {
        self.target = target;
    }

    // --- Tags ---
    pub fn get_tags(&self) -> &[Tag] {
        self.tags.as_slice()
    }

    pub fn set_tags(&mut self, tags: Vec<Tag, MAX_TAGS>) {
        self.tags = tags;
    }

    pub fn add_tag(&mut self, tag: Tag) -> Result<(), Tag> {
        self.tags.push(tag)
    }

    // --- Rungs ---
    pub fn get_rungs(&self) -> &[Rung] {
        self.rungs.as_slice()
    }

    pub fn set_rungs(&mut self, rungs: Vec<Rung, MAX_RUNGS>) {
        self.rungs = rungs;
    }

    pub fn add_rung(&mut self, rung: Rung) -> Result<(), Rung> {
        self.rungs.push(rung)
    }

    // --- Repo ---
    pub fn get_repo(&mut self) -> &mut CoreRepository {
        &mut self.repo
    }

    // --- Comments ---
    pub fn get_comments(&self) -> &BTreeMap<usize, String> {
        &self.comments
    }

    pub fn get_comments_mut(&mut self) -> &mut BTreeMap<usize, String> {
        &mut self.comments
    }

    pub fn get_comment(&self, rung_index: usize) -> Option<&str> {
        self.comments.get(&rung_index).map(String::as_str)
    }

    pub fn set_comments(&mut self, comments: BTreeMap<usize, String>) {
        self.comments = comments;
    }

    pub fn set_comment(&mut self, rung_index: usize, comment: impl Into<String>) {
        self.comments.insert(rung_index, comment.into());
    }

    pub fn add_comment(&mut self, rung_index: usize, comment: impl Into<String>) {
        self.set_comment(rung_index, comment);
    }

    // --- Flags de visibilidade (show_*) ---
    pub fn get_show_items(&self) -> bool {
        self.show_items
    }

    pub fn get_show_items_mut(&mut self) -> &mut bool {
        &mut self.show_items
    }

    pub fn set_show_items(&mut self, show: bool) {
        self.show_items = show;
    }

    pub fn get_show_properties(&self) -> bool {
        self.show_properties
    }

    pub fn get_show_properties_mut(&mut self) -> &mut bool {
        &mut self.show_properties
    }

    pub fn set_show_properties(&mut self, show: bool) {
        self.show_properties = show;
    }

    pub fn get_show_project(&self) -> bool {
        self.show_project
    }

    pub fn get_show_project_mut(&mut self) -> &mut bool {
        &mut self.show_project
    }

    pub fn set_show_project(&mut self, show: bool) {
        self.show_project = show;
    }

    pub fn get_show_program(&self) -> bool {
        self.show_program
    }

    pub fn get_show_program_mut(&mut self) -> &mut bool {
        &mut self.show_program
    }

    pub fn set_show_program(&mut self, show: bool) {
        self.show_program = show;
    }

    // --- Altura do painel de itens ---
    pub fn get_items_height(&self) -> f32 {
        self.items_height
    }

    pub fn get_items_height_mut(&mut self) -> &mut f32 {
        &mut self.items_height
    }

    pub fn set_items_height(&mut self, height: f32) {
        self.items_height = height;
    }

    // --- Sincronização explícita com o repositório ---
    pub fn sync_repo(&mut self) {
        let pg = Program {
            target: self.target.clone(),
            tags: self.tags.iter().cloned().collect(),
            rungs: self.rungs.iter().cloned().collect(),
        };
        self.repo.replace_program(pg);
        let _ = self.repo.compile();
        let _ = self.repo.load();
    }

    pub(crate) fn pane_title_bar(ui: &mut egui::Ui, title: &str, open: &mut bool) {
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