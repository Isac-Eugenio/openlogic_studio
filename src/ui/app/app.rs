use std::collections::BTreeMap;

use heapless::Vec;
use logic_core::model::{
    DataType, LadderElementKind, Operand, Program, Rung, RungId, Tag, Value,
};
use logic_protocol::{EspChip::Esp32c3, TargetSetup};

use crate::core::repository::CoreRepository;
use crate::widgets::rung::rung::{DragPayload, DropDefaults, RungWidget, Selection, SlotRef};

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
    rungs: Vec<RungWidget, MAX_RUNGS>,
    selection: Selection,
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
            selection: Selection::None,
        }
    }
}

impl StudioApp {
    pub fn new() -> Self {
        let mut app = Self::default();

        let _ = app.add_tag(Tag::new(0, "botão", Value::Bool(false)));
        let _ = app.add_tag(Tag::new(1, "bomba", Value::Bool(false)));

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
    /// Dados de domínio (`Rung`/`Element`) prontos para compilação.
    pub fn get_rungs(&self) -> std::vec::Vec<Rung> {
        self.rungs.iter().map(RungWidget::to_rung).collect()
    }

    pub fn rungs_len(&self) -> usize {
        self.rungs.len()
    }

    pub fn get_rung_widgets_mut(&mut self) -> &mut [RungWidget] {
        &mut self.rungs
    }

    /// Acesso disjunto para a UI (tags + rungs editáveis + comentários).
    pub fn ui_parts_mut(
        &mut self,
    ) -> (&[Tag], &mut [RungWidget], &mut BTreeMap<usize, String>) {
        (&self.tags, &mut self.rungs, &mut self.comments)
    }

    pub fn set_rungs(&mut self, rungs: Vec<Rung, MAX_RUNGS>) {
        self.rungs = rungs.into_iter().map(RungWidget::from_rung).collect();
    }

    pub fn add_rung(&mut self, rung: Rung) -> Result<(), Rung> {
        self.rungs.push(RungWidget::from_rung(rung)).map_err(|err| err.into_rung())
    }

    /// Adiciona uma rung vazia no padrão (START + [condição, jumper, coil] + END).
    pub fn add_new_rung(&mut self) -> Result<RungId, ()> {
        let next_id = self
            .rungs
            .iter()
            .map(RungWidget::id)
            .max()
            .map_or(0, |id| id + 1);
        self.rungs
            .push(RungWidget::new(next_id))
            .map_err(|_| ())?;
        Ok(next_id)
    }

    /// Operando/rhs padrão para um item recém-solto da paleta.
    fn drop_defaults(&self, kind: LadderElementKind) -> DropDefaults {
        let tag = self
            .tags
            .iter()
            .find(|tag| tag.data_type == DataType::Bool)
            .or_else(|| self.tags.first());
        let value = match tag.map(|tag| tag.data_type) {
            Some(DataType::Int) => Value::Int(0),
            Some(DataType::Real) => Value::Real(0.0),
            Some(DataType::Time) => Value::Time(0),
            _ => Value::Bool(false),
        };
        let is_compare = matches!(kind, LadderElementKind::Equal | LadderElementKind::NotEqual);
        DropDefaults {
            operand: tag.map(|tag| Operand::Tag(tag.id)),
            rhs: if is_compare { Some(Operand::Literal(value)) } else { None },
        }
    }

    /// Aplica um drop de item ou de outro slot, permitindo mover entre rungs.
    pub fn apply_drop(&mut self, rung_index: usize, to: SlotRef, payload: DragPayload) {
        let Some(target_id) = self.rungs.get(rung_index).map(RungWidget::id) else {
            return;
        };
        match payload {
            DragPayload::Palette { kind } => {
                let defaults = self.drop_defaults(kind);
                if let Some(widget) = self.rungs.get_mut(rung_index) {
                    let _ = widget.apply_drop(to, payload, defaults);
                }
            }
            DragPayload::Block { rung, .. } if rung == target_id => {
                if let Some(widget) = self.rungs.get_mut(rung_index) {
                    let _ = widget.apply_drop(to, payload, DropDefaults::default());
                }
            }
            DragPayload::Block { rung, from, .. } => {
                let Some(source_index) = self.rungs.iter().position(|w| w.id() == rung) else {
                    return;
                };
                if source_index == rung_index {
                    return;
                }
                // Split borrow entre os dois rungs.
                let (left, right) = if source_index < rung_index {
                    let (head, tail) = self.rungs.split_at_mut(rung_index);
                    (&mut head[source_index], &mut tail[0])
                } else {
                    let (head, tail) = self.rungs.split_at_mut(source_index);
                    (&mut tail[0], &mut head[rung_index])
                };
                let _ = RungWidget::move_element_between(left, from, right, to);
            }
        }
    }

    // --- Seleção e deleção ---
    pub fn selection(&self) -> Selection {
        self.selection
    }

    pub fn set_selection(&mut self, selection: Selection) {
        self.selection = selection;
    }

    /// Remove o bloco selecionado ou o rung inteiro (quando selecionado no início).
    pub fn delete_selected(&mut self) {
        match self.selection {
            Selection::None => {}
            Selection::Rung(index) => self.delete_rung(index),
            Selection::Element { rung, slot } => self.delete_element(rung, slot),
        }
        self.selection = Selection::None;
    }

    /// Remove um bloco de um rung.
    pub fn delete_element(&mut self, rung_index: usize, slot: SlotRef) {
        if let Some(widget) = self.rungs.get_mut(rung_index) {
            let _ = widget.delete_slot(slot);
        }
    }

    /// Remove um rung inteiro e reindexa os comentários.
    pub fn delete_rung(&mut self, rung_index: usize) {
        if rung_index >= self.rungs.len() {
            return;
        }
        let _ = self.rungs.remove(rung_index);
        self.comments = std::mem::take(&mut self.comments)
            .into_iter()
            .filter_map(|(index, comment)| {
                if index < rung_index {
                    Some((index, comment))
                } else if index > rung_index {
                    Some((index - 1, comment))
                } else {
                    None
                }
            })
            .collect();
        self.selection = Selection::None;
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
            rungs: self.rungs.iter().map(RungWidget::to_rung).collect(),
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

#[cfg(test)]
mod tests {
    use super::StudioApp;

    #[test]
    fn add_new_rung_starts_with_default_three_slots() {
        let mut app = StudioApp::default();
        let id = app.add_new_rung().unwrap();
        assert_eq!(id, 0);
        let widget = &app.get_rung_widgets_mut()[0];
        assert_eq!(widget.columns(), 3);
        assert!(widget.rung().elements.is_empty());

        let next = app.add_new_rung().unwrap();
        assert_eq!(next, 1);
        assert_eq!(app.rungs_len(), 2);
    }

    #[test]
    fn delete_selected_removes_element_or_whole_rung() {
        use crate::widgets::rung::rung::{DragPayload, Selection, SlotRef, Zone};
        use logic_core::model::LadderElementKind as K;

        let mut app = StudioApp::default();
        app.add_new_rung().unwrap();
        app.add_new_rung().unwrap();
        let gap = SlotRef {
            zone: Zone::Condition,
            index: 0,
        };
        app.apply_drop(
            0,
            gap,
            DragPayload::Palette {
                kind: K::NormalOpen,
            },
        );
        assert_eq!(app.get_rungs()[0].elements.len(), 1);

        let cond = SlotRef {
            zone: Zone::Condition,
            index: 1,
        };
        app.set_selection(Selection::Element { rung: 0, slot: cond });
        app.delete_selected();
        assert!(app.get_rungs()[0].elements.is_empty());
        assert_eq!(app.selection(), Selection::None);

        app.set_comment(1, "segundo");
        app.set_selection(Selection::Rung(0));
        app.delete_selected();
        assert_eq!(app.rungs_len(), 1);
        assert_eq!(app.get_comment(0), Some("segundo"));
        assert_eq!(app.selection(), Selection::None);
    }
}