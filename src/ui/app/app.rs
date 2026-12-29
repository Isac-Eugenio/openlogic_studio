use std::collections::{BTreeMap, BTreeSet};

use heapless::Vec;
use logic_core::model::{
    DataType, Element, LadderElementKind, Language, Operand, Rung, RungId, Tag, TagId, Value,
};
use logic_protocol::{EspChip::Esp32c3, TargetSetup};

use crate::core::project::{
    FunctionId, Project, ProjectError, ProjectFunction, TagTable, TagTableId,
};
use crate::core::repository::CoreRepository;
use crate::widgets::rung::rung::{DragPayload, RungWidget, Selection, SlotRef, Zone};

const MAX_TAGS: usize = 64;
const MAX_RUNGS: usize = 64;

/// Estado do editor de rungs de uma função (para trocar de aba sem perder edição).
#[derive(Clone, Default)]
struct EditorSnapshot {
    rungs: std::vec::Vec<RungWidget>,
    comments: BTreeMap<usize, String>,
}

pub struct StudioApp {
    repo: CoreRepository,
    comments: BTreeMap<usize, String>,
    show_items: bool,
    show_properties: bool,
    show_project: bool,
    show_program: bool,
    items_height: f32,

    project: Project,
    rungs: Vec<RungWidget, MAX_RUNGS>,
    selection: Selection,

    // Abas de funções abertas no editor central.
    open_functions: std::vec::Vec<FunctionId>,
    active_function: Option<FunctionId>,
    editor_minimized: bool,
    saved_editors: BTreeMap<FunctionId, EditorSnapshot>,
}

impl Default for StudioApp {
    fn default() -> Self {
        let mut project = Project::default();
        project.program.target = TargetSetup::new(Esp32c3);
        Self {
            repo: CoreRepository::new(),
            comments: BTreeMap::new(),
            show_items: true,
            show_properties: true,
            show_project: true,
            show_program: true,
            items_height: 260.0,
            project,
            rungs: Vec::new(),
            selection: Selection::None,
            open_functions: vec![0],
            active_function: Some(0),
            editor_minimized: false,
            saved_editors: BTreeMap::new(),
        }
    }
}

impl StudioApp {
    pub fn new() -> Self {
        let mut app = Self::default();

        let _ = app.add_tag(Tag::new(0, "botão", Value::Bool(false)));
        let _ = app.add_tag(Tag::new(1, "bomba", Value::Bool(false)));
        let _ = app.add_tag(Tag::new(2, "valor inteiro", Value::Int(10)));
        let _ = app.add_tag(Tag::new(3, "valor real", Value::Real(32.0)));

        app.sync_repo();
        app
    }

    // --- Projeto ---
    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn project_mut(&mut self) -> &mut Project {
        &mut self.project
    }

    /// Cria um projeto novo, limpa o programa/rungs e mantém o alvo padrão.
    pub fn new_project(&mut self, name: &str, language: Language) {
        let name = if name.trim().is_empty() {
            "Projeto"
        } else {
            name.trim()
        };
        self.project = Project::new(name);
        self.project.language = language;
        self.rungs.clear();
        self.comments.clear();
        self.selection = Selection::None;
        self.open_functions.clear();
        self.open_functions.push(0);
        self.active_function = Some(0);
        self.editor_minimized = false;
        self.saved_editors.clear();
        self.sync_repo();
    }

    // --- Target ---
    pub fn get_target(&self) -> &TargetSetup {
        &self.project.program.target
    }

    pub fn set_target(&mut self, target: TargetSetup) {
        self.project.program.target = target;
    }

    // --- Tags ---
    pub fn get_tags(&self) -> &[Tag] {
        self.project.program.tags.as_slice()
    }

    pub fn set_tags(&mut self, tags: Vec<Tag, MAX_TAGS>) {
        self.project.set_tags(tags.into_iter().collect());
    }

    pub fn add_tag(&mut self, tag: Tag) -> Result<(), Tag> {
        if self.project.program.tags.len() >= MAX_TAGS {
            return Err(tag);
        }
        self.project.add_tag_default(tag)
    }

    // --- Tabelas de tags (visão de front-end sobre `Program.tags`) ---
    pub fn tag_tables(&self) -> &[TagTable] {
        &self.project.tag_tables
    }

    pub fn tags_in_table(&self, table_id: TagTableId) -> std::vec::Vec<Tag> {
        self.project.tags_in_table(table_id)
    }

    pub fn add_tag_table(&mut self, name: &str) -> Result<TagTableId, ProjectError> {
        self.project.add_tag_table(name)
    }

    pub fn rename_tag_table(&mut self, table_id: TagTableId, name: &str) -> bool {
        self.project.rename_tag_table(table_id, name)
    }

    pub fn delete_tag_table(&mut self, table_id: TagTableId) -> bool {
        self.project.delete_tag_table(table_id)
    }

    pub fn next_tag_id(&self) -> TagId {
        self.project.next_tag_id()
    }

    pub fn add_tag_to_table(&mut self, table_id: TagTableId, tag: Tag) -> Result<(), Tag> {
        if self.project.program.tags.len() >= MAX_TAGS {
            return Err(tag);
        }
        self.project.add_tag(table_id, tag)
    }

    pub fn edit_tag(&mut self, tag: Tag) -> bool {
        self.project.edit_tag(tag)
    }

    pub fn is_tag_constant(&self, id: TagId) -> bool {
        self.project.is_tag_constant(id)
    }

    pub fn set_tag_constant(&mut self, id: TagId, constant: bool) -> bool {
        self.project.set_tag_constant(id, constant)
    }

    pub fn delete_tag(&mut self, id: TagId) -> bool {
        self.project.delete_tag(id).is_some()
    }

    // --- Funções do projeto ---
    pub fn functions(&self) -> &[ProjectFunction] {
        &self.project.functions
    }

    pub fn add_function(&mut self, name: &str) -> Result<FunctionId, ProjectError> {
        self.project.add_function(name)
    }

    pub fn delete_function(&mut self, id: FunctionId) -> bool {
        let removed = self.project.delete_function(id);
        if removed {
            self.close_function(id);
            self.saved_editors.remove(&id);
            for widget in &mut self.rungs {
                widget.clear_function(id);
            }
            for snapshot in self.saved_editors.values_mut() {
                for widget in &mut snapshot.rungs {
                    widget.clear_function(id);
                }
            }
            for function in &mut self.project.functions {
                for rung in &mut function.rungs {
                    for element in &mut rung.elements {
                        if element.kind == LadderElementKind::Function
                            && element.function == Some(id)
                        {
                            element.function = None;
                        }
                    }
                }
            }
        }
        removed
    }

    pub fn open_functions(&self) -> &[FunctionId] {
        &self.open_functions
    }

    pub fn active_function(&self) -> Option<FunctionId> {
        self.active_function
    }

    /// Abre (ou ativa) uma função na barra de abas do editor central.
    pub fn open_function(&mut self, id: FunctionId) {
        if self.project.function(id).is_none() {
            return;
        }
        if !self.open_functions.contains(&id) {
            self.open_functions.push(id);
        }
        if self.active_function != Some(id) {
            self.save_current_editor();
            self.load_editor(id);
        }
        self.editor_minimized = false;
    }

    pub fn activate_function(&mut self, id: FunctionId) {
        if !self.open_functions.contains(&id) {
            return;
        }
        if self.active_function != Some(id) {
            self.save_current_editor();
            self.load_editor(id);
        }
    }

    /// Fecha a aba da função (ela continua existindo no projeto).
    pub fn close_function(&mut self, id: FunctionId) {
        self.open_functions.retain(|&function_id| function_id != id);
        if self.active_function == Some(id) {
            if let Some(next_id) = self.open_functions.last().copied() {
                self.load_editor(next_id);
            } else {
                self.active_function = None;
                self.rungs.clear();
                self.comments.clear();
                self.selection = Selection::None;
            }
        }
    }

    /// Salva o editor da aba atual no snapshot e no modelo da função.
    fn save_current_editor(&mut self) {
        let Some(id) = self.active_function else {
            return;
        };
        self.renumber_rungs();
        let snapshot = EditorSnapshot {
            rungs: self.rungs.iter().cloned().collect(),
            comments: self.comments.clone(),
        };
        if let Some(function) = self.project.functions.iter_mut().find(|f| f.id == id) {
            function.rungs = self.rungs.iter().map(RungWidget::to_rung).collect();
        }
        self.saved_editors.insert(id, snapshot);
    }

    /// Carrega o editor de uma função (ou do main, id 0).
    fn load_editor(&mut self, id: FunctionId) {
        let snapshot = if let Some(saved) = self.saved_editors.get(&id) {
            Some(saved.clone())
        } else if id != 0 {
            self.project.function(id).map(|function| EditorSnapshot {
                rungs: function.rungs.iter().cloned().map(RungWidget::from_rung).collect(),
                comments: BTreeMap::new(),
            })
        } else {
            Some(EditorSnapshot {
                rungs: self
                    .project
                    .program
                    .rungs
                    .iter()
                    .cloned()
                    .map(RungWidget::from_rung)
                    .collect(),
                comments: BTreeMap::new(),
            })
        };

        let EditorSnapshot { rungs: widgets, comments } = snapshot.unwrap_or_default();
        self.rungs.clear();
        for widget in widgets {
            if self.rungs.push(widget).is_err() {
                break;
            }
        }
        self.comments = comments;
        self.selection = Selection::None;
        self.active_function = Some(id);
    }

    pub fn is_editor_minimized(&self) -> bool {
        self.editor_minimized
    }

    pub fn set_editor_minimized(&mut self, minimized: bool) {
        self.editor_minimized = minimized;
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
    pub fn ui_parts_mut(&mut self) -> (&[Tag], &mut [RungWidget], &mut BTreeMap<usize, String>) {
        (&self.project.program.tags, &mut self.rungs, &mut self.comments)
    }

    pub fn set_rungs(&mut self, rungs: Vec<Rung, MAX_RUNGS>) {
        self.rungs = rungs.into_iter().map(RungWidget::from_rung).collect();
    }

    pub fn add_rung(&mut self, rung: Rung) -> Result<(), Rung> {
        self.rungs
            .push(RungWidget::from_rung(rung))
            .map_err(|err| err.into_rung())
    }

    /// Adiciona uma rung vazia no fim do programa.
    pub fn add_new_rung(&mut self) -> Result<RungId, ()> {
        self.insert_new_rung(self.rungs.len())
    }

    /// Insere uma rung vazia na posição `at` (acima/abaixo de uma rung existente)
    /// e renumera todas as rungs de acordo com a ordem.
    pub fn insert_new_rung(&mut self, at: usize) -> Result<RungId, ()> {
        let at = at.min(self.rungs.len());
        self.rungs.insert(at, RungWidget::new(0)).map_err(|_| ())?;
        // Comentários são indexados por posição; desloca os que ficaram abaixo.
        let mut shifted = BTreeMap::new();
        for (index, comment) in std::mem::take(&mut self.comments) {
            shifted.insert(if index >= at { index + 1 } else { index }, comment);
        }
        self.comments = shifted;
        self.renumber_rungs();
        Ok(at as RungId)
    }

    /// Mantém `Rung.id` e `Element.rung` congruentes com a ordem visual (0..n).
    pub fn renumber_rungs(&mut self) {
        for (index, widget) in self.rungs.iter_mut().enumerate() {
            widget.set_rung_id(index as RungId);
        }
    }

    /// Elemento de um slot de um rung.
    pub fn get_element(&self, rung_index: usize, slot: SlotRef) -> Option<&Element> {
        self.rungs.get(rung_index)?.element(slot)
    }

    /// Comentário do item (UI-only, acompanha o bloco quando movido).
    pub fn get_element_comment(&self, rung_index: usize, slot: SlotRef) -> Option<&str> {
        self.rungs.get(rung_index)?.element_comment(slot)
    }

    pub fn element_comment_mut(&mut self, rung_index: usize, slot: SlotRef) -> Option<&mut String> {
        self.rungs.get_mut(rung_index)?.element_comment_mut(slot)
    }

    /// Atribui (ou limpa) a variável existente de um item, usando `Operand::Tag`
    /// para ficar congruente com o backend (`compile`/`scan`).
    pub fn set_element_tag(&mut self, rung_index: usize, slot: SlotRef, tag_id: Option<TagId>) {
        self.set_element_lhs(rung_index, slot, tag_id.map(Operand::Tag));
    }

    /// Define o operando esquerdo (IN1) de um item, validando o tipo exigido
    /// pelo bloco (Bool nas condições/bobinas; mesmo tipo do IN2 nas comparações).
    pub fn set_element_lhs(&mut self, rung_index: usize, slot: SlotRef, operand: Option<Operand>) {
        let Some(widget) = self.rungs.get_mut(rung_index) else {
            return;
        };
        let Some(el) = widget.element(slot) else {
            return;
        };
        if el.kind == LadderElementKind::Function {
            return;
        }
        let valid = if is_bool_only(el.kind) {
            can_assign_bool_operand(operand, &self.project.program.tags)
        } else {
            can_assign_compare_operand(operand, el.rhs, &self.project.program.tags)
        };
        if valid {
            widget.set_element_operand(slot, operand);
        }
    }

    /// Define o operando direito (IN2) de um item (usado em Equal/NotEqual),
    /// exigindo o mesmo tipo do IN1.
    pub fn set_element_rhs(&mut self, rung_index: usize, slot: SlotRef, rhs: Option<Operand>) {
        let Some(widget) = self.rungs.get_mut(rung_index) else {
            return;
        };
        let Some(el) = widget.element(slot) else {
            return;
        };
        if !matches!(
            el.kind,
            LadderElementKind::Equal | LadderElementKind::NotEqual
        ) {
            return;
        }
        if can_assign_compare_operand(rhs, el.operand, &self.project.program.tags) {
            widget.set_element_rhs(slot, rhs);
        }
    }

    /// Define os dois operandos de uma comparação de uma vez, validando o tipo
    /// dos dois lados (usado ao trocar o tipo de uma comparação entre literais).
    pub fn set_compare_operands(
        &mut self,
        rung_index: usize,
        slot: SlotRef,
        lhs: Option<Operand>,
        rhs: Option<Operand>,
    ) -> bool {
        let Some(widget) = self.rungs.get_mut(rung_index) else {
            return false;
        };
        let Some(el) = widget.element(slot) else {
            return false;
        };
        if !matches!(
            el.kind,
            LadderElementKind::Equal | LadderElementKind::NotEqual
        ) {
            return false;
        }
        if !can_assign_compare_operand(lhs, rhs, &self.project.program.tags)
            || !can_assign_compare_operand(rhs, lhs, &self.project.program.tags)
        {
            return false;
        }
        widget.set_element_operand(slot, lhs);
        widget.set_element_rhs(slot, rhs);
        true
    }

    /// Define a função do projeto chamada por um bloco `Function`.
    pub fn set_element_function(
        &mut self,
        rung_index: usize,
        slot: SlotRef,
        function: Option<FunctionId>,
    ) {
        if let Some(id) = function {
            if !self.project.functions.iter().any(|f| f.id == id) {
                return;
            }
        }
        let Some(widget) = self.rungs.get_mut(rung_index) else {
            return;
        };
        let is_function = widget
            .element(slot)
            .is_some_and(|el| el.kind == LadderElementKind::Function);
        if is_function {
            widget.set_element_function(slot, function);
        }
    }

    /// Troca o tipo de um item mantendo sua configuração compatível (operandos
    /// e comentário), inclusive quando muda entre condição e bobina.
    pub fn change_element_kind(
        &mut self,
        rung_index: usize,
        slot: SlotRef,
        new_kind: LadderElementKind,
    ) -> Option<SlotRef> {
        let widget = self.rungs.get_mut(rung_index)?;
        widget.change_element_kind(slot, new_kind, &self.project.program.tags)
    }

    /// Move uma rung (com todos os seus blocos, operandos, comentários de rung
    /// e de itens) de `from` para a posição `to`, renumerando o programa.
    pub fn move_rung(&mut self, from: usize, to: usize) {
        let len = self.rungs.len();
        if from >= len {
            return;
        }
        let mut dst = to.min(len);
        if from < dst {
            dst -= 1;
        }
        if dst == from {
            return;
        }
        let rung = self.rungs.remove(from);
        let _ = self.rungs.insert(dst, rung);

        // Comentários são indexados por posição: acompanham a rung movida.
        let mut shifted = BTreeMap::new();
        for (index, comment) in std::mem::take(&mut self.comments) {
            let new_index = if index == from {
                dst
            } else if from < dst && index > from && index <= dst {
                index - 1
            } else if from > dst && index >= dst && index < from {
                index + 1
            } else {
                index
            };
            shifted.insert(new_index, comment);
        }
        self.comments = shifted;
        self.renumber_rungs();
        self.set_selection(Selection::Rung(dst));
    }

    /// Aplica um drop de item ou de outro slot, permitindo mover entre rungs.
    /// Soltar um item da paleta sobre um bloco existente troca o tipo do bloco
    /// preservando os dados compatíveis.
    /// Retorna o slot do bloco afetado para que a UI possa selecioná-lo.
    pub fn apply_drop(
        &mut self,
        rung_index: usize,
        to: SlotRef,
        payload: DragPayload,
    ) -> Option<(usize, SlotRef)> {
        let target_id = self.rungs.get(rung_index).map(RungWidget::id)?;
        match payload {
            DragPayload::NewRung | DragPayload::NewFile | DragPayload::Rung { .. } => None,
            DragPayload::Palette { kind } => {
                let widget = self.rungs.get_mut(rung_index)?;
                // Drop no centro de um bloco: modo "substituir tipo" sem perder configuração.
                if !to.is_gap() && Zone::from_kind(kind) == Some(to.zone) {
                    if let Some(slot) = widget.change_element_kind(to, kind, &self.project.program.tags) {
                        return Some((rung_index, slot));
                    }
                }
                let placed = widget.apply_drop(to, payload).ok().flatten()?;
                Some((rung_index, placed))
            }
            DragPayload::Block { rung, .. } if rung == target_id => {
                let widget = self.rungs.get_mut(rung_index)?;
                let placed = widget.apply_drop(to, payload).ok().flatten()?;
                Some((rung_index, placed))
            }
            DragPayload::Block { rung, from, .. } => {
                let source_index = self.rungs.iter().position(|w| w.id() == rung)?;
                if source_index == rung_index {
                    return None;
                }
                // Split borrow entre os dois rungs.
                let (left, right) = if source_index < rung_index {
                    let (head, tail) = self.rungs.split_at_mut(rung_index);
                    (&mut head[source_index], &mut tail[0])
                } else {
                    let (head, tail) = self.rungs.split_at_mut(source_index);
                    (&mut tail[0], &mut head[rung_index])
                };
                let placed = RungWidget::move_element_between(left, from, right, to)
                    .ok()
                    .flatten()?;
                Some((rung_index, placed))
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
        self.renumber_rungs();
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
        self.save_current_editor();
        let main_rungs: std::vec::Vec<Rung> = self
            .saved_editors
            .get(&0)
            .map(|snapshot| snapshot.rungs.iter().map(RungWidget::to_rung).collect())
            .unwrap_or_default();
        self.project.program.rungs =
            merge_called_function_rungs(&main_rungs, &self.project.functions);
        self.repo.replace_program(self.project.program.clone());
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

/// Blocos que exigem exclusivamente uma variável `Bool` (`Operand::Tag`).
pub fn is_bool_only(kind: LadderElementKind) -> bool {
    matches!(
        kind,
        LadderElementKind::NormalOpen
            | LadderElementKind::NormalClosed
            | LadderElementKind::Coil
            | LadderElementKind::SetBool
            | LadderElementKind::ResetBool
    )
}

/// Tipo resolvido de um operando: `DataType` da tag existente ou do literal.
pub fn operand_data_type(operand: Option<Operand>, tags: &[Tag]) -> Option<DataType> {
    match operand? {
        Operand::Tag(id) => tags.iter().find(|tag| tag.id == id).map(|tag| tag.data_type),
        Operand::Literal(value) => Some(value.data_type()),
    }
}

/// Nas condições e bobinas só é aceita uma tag existente do tipo `Bool`.
fn can_assign_bool_operand(operand: Option<Operand>, tags: &[Tag]) -> bool {
    match operand {
        None => true,
        Some(Operand::Tag(id)) => tags
            .iter()
            .any(|tag| tag.id == id && tag.data_type == DataType::Bool),
        Some(Operand::Literal(_)) => false,
    }
}

/// Nas comparações aceita tag existente ou literal, desde que o tipo (quando
/// conhecido nos dois lados) seja o mesmo.
fn can_assign_compare_operand(
    operand: Option<Operand>,
    other: Option<Operand>,
    tags: &[Tag],
) -> bool {
    if let Some(Operand::Tag(id)) = operand {
        if !tags.iter().any(|tag| tag.id == id) {
            return false;
        }
    }
    match (
        operand_data_type(operand, tags),
        operand_data_type(other, tags),
    ) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

/// Une as rungs das funções chamadas por blocos `Function` às rungs do main.
fn merge_called_function_rungs(
    main_rungs: &[Rung],
    functions: &[ProjectFunction],
) -> std::vec::Vec<Rung> {
    fn collect_calls(rungs: &[Rung], queue: &mut std::vec::Vec<FunctionId>) {
        for rung in rungs {
            for element in &rung.elements {
                if element.kind == LadderElementKind::Function {
                    if let Some(id) = element.function {
                        queue.push(id);
                    }
                }
            }
        }
    }

    let mut result: std::vec::Vec<Rung> = main_rungs.to_vec();
    let mut next_id = result
        .iter()
        .map(|rung| rung.id)
        .max()
        .map_or(0, |id| id.saturating_add(1));
    let mut queue: std::vec::Vec<FunctionId> = std::vec::Vec::new();
    collect_calls(main_rungs, &mut queue);

    let mut seen: BTreeSet<FunctionId> = BTreeSet::new();
    let mut index = 0;
    while index < queue.len() {
        let function_id = queue[index];
        index += 1;
        if !seen.insert(function_id) {
            continue;
        }
        let Some(function) = functions.iter().find(|f| f.id == function_id) else {
            continue;
        };
        let mut added: std::vec::Vec<Rung> = function.rungs.clone();
        for rung in &mut added {
            let new_id = next_id;
            next_id = next_id.saturating_add(1);
            rung.id = new_id;
            for element in &mut rung.elements {
                element.rung = new_id;
            }
        }
        collect_calls(&added, &mut queue);
        result.extend(added);
    }
    result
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
        app.set_selection(Selection::Element {
            rung: 0,
            slot: cond,
        });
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

    #[test]
    fn dropped_item_can_bind_existing_tag_and_compile() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};
        use logic_core::model::{LadderElementKind as K, Operand};

        let mut app = StudioApp::new(); // tags 0 ("botão") e 1 ("bomba")
        app.add_new_rung().unwrap();
        let gap = SlotRef {
            zone: Zone::Condition,
            index: 0,
        };
        let placed = app
            .apply_drop(
                0,
                gap,
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        assert_eq!(app.get_element(placed.0, placed.1).unwrap().operand, None);

        app.set_element_tag(placed.0, placed.1, Some(0));
        let rungs = app.get_rungs();
        let el = &rungs[0].elements[0];
        assert_eq!(el.kind, K::NormalOpen);
        assert_eq!(el.rung, 0);
        assert_eq!(el.col, 1);
        assert_eq!(el.row, 0);
        assert_eq!(el.operand, Some(Operand::Tag(0)));

        // Tag inexistente é ignorada; nulo limpa o endereço.
        app.set_element_tag(placed.0, placed.1, Some(99));
        assert_eq!(
            app.get_element(placed.0, placed.1).unwrap().operand,
            Some(Operand::Tag(0))
        );
        app.set_element_tag(placed.0, placed.1, None);
        assert_eq!(app.get_element(placed.0, placed.1).unwrap().operand, None);

        app.set_element_tag(placed.0, placed.1, Some(0));
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());
    }

    #[test]
    fn insert_new_rung_before_and_after_keeps_ids_and_comments() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};

        let mut app = StudioApp::default();
        app.add_new_rung().unwrap();
        app.set_comment(0, "primeira");

        // Extremidade superior: rung anterior à atual.
        assert_eq!(app.insert_new_rung(0), Ok(0));
        assert_eq!(app.rungs_len(), 2);
        assert_eq!(app.get_comment(1), Some("primeira"));

        // Extremidade inferior: rung posterior à última.
        assert_eq!(app.insert_new_rung(2), Ok(2));
        assert_eq!(app.rungs_len(), 3);
        assert_eq!(app.get_comment(1), Some("primeira"));
        let ids: std::vec::Vec<_> = app.get_rung_widgets_mut().iter().map(|w| w.id()).collect();
        assert_eq!(ids, vec![0, 1, 2]);

        // "New Rung" não é bloco: não altera slots.
        let slot = SlotRef {
            zone: Zone::Condition,
            index: 0,
        };
        assert!(app.apply_drop(1, slot, DragPayload::NewRung).is_none());
        assert!(app.get_rungs()[1].elements.is_empty());
    }

    #[test]
    fn compare_operands_allow_tag_or_literal_with_compatible_types() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};
        use logic_core::model::{LadderElementKind as K, Operand, Value};

        let mut app = StudioApp::new(); // tags 0 ("botão" Bool) e 1 ("bomba" Bool)
        app.add_new_rung().unwrap();
        let (rung, slot) = app
            .apply_drop(
                0,
                SlotRef {
                    zone: Zone::Condition,
                    index: 0,
                },
                DragPayload::Palette { kind: K::Equal },
            )
            .unwrap();
        let el = app.get_element(rung, slot).unwrap();
        assert_eq!(el.operand, None);
        assert_eq!(el.rhs, None);

        // 10 == 5 (literais Int)
        assert!(app.set_compare_operands(
            rung,
            slot,
            Some(Operand::Literal(Value::Int(10))),
            Some(Operand::Literal(Value::Int(5))),
        ));
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());

        // true == false (literais Bool)
        assert!(app.set_compare_operands(
            rung,
            slot,
            Some(Operand::Literal(Value::Bool(true))),
            Some(Operand::Literal(Value::Bool(false))),
        ));
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());

        // bomba == true (tag Bool + literal Bool)
        assert!(app.set_compare_operands(
            rung,
            slot,
            Some(Operand::Tag(1)),
            Some(Operand::Literal(Value::Bool(true))),
        ));
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());

        // botão == bomba (duas tags Bool)
        assert!(app.set_compare_operands(
            rung,
            slot,
            Some(Operand::Tag(1)),
            Some(Operand::Tag(0)),
        ));
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());

        // Tipos incompatíveis (Bool == Int) são rejeitados na atribuição isolada.
        app.set_element_rhs(rung, slot, Some(Operand::Literal(Value::Int(10))));
        assert_eq!(app.get_element(rung, slot).unwrap().rhs, Some(Operand::Tag(0)));
        app.set_element_lhs(rung, slot, Some(Operand::Literal(Value::Int(10))));
        assert_eq!(
            app.get_element(rung, slot).unwrap().operand,
            Some(Operand::Tag(1))
        );
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());

        // Duas comparações entre literais Int e Real (sem variáveis).
        let (r2, s2) = app
            .apply_drop(
                0,
                SlotRef {
                    zone: Zone::Condition,
                    index: 0,
                },
                DragPayload::Palette { kind: K::Equal },
            )
            .unwrap();
        assert!(app.set_compare_operands(
            r2,
            s2,
            Some(Operand::Literal(Value::Int(5))),
            Some(Operand::Literal(Value::Int(2))),
        ));
        assert!(app.set_compare_operands(
            r2,
            s2,
            Some(Operand::Literal(Value::Real(2.3))),
            Some(Operand::Literal(Value::Real(4.0))),
        ));
        // Não permite misturar Real com Int.
        assert!(!app.set_compare_operands(
            r2,
            s2,
            Some(Operand::Literal(Value::Real(2.3))),
            Some(Operand::Literal(Value::Int(4))),
        ));
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());
    }

    #[test]
    fn bool_only_blocks_reject_non_bool_tags_and_literals() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};
        use logic_core::model::{LadderElementKind as K, Operand, Value};

        let mut app = StudioApp::new(); // 0/1 Bool, 2 Int, 3 Real
        app.add_new_rung().unwrap();
        assert_eq!(app.get_tags().len(), 4);
        assert_ne!(app.get_tags()[2].id, app.get_tags()[3].id);
        assert_eq!(app.get_tags()[3].data_type, logic_core::model::DataType::Real);

        for kind in [
            K::NormalOpen,
            K::NormalClosed,
            K::Coil,
            K::SetBool,
            K::ResetBool,
        ] {
            let (rung, slot) = app
                .apply_drop(
                    0,
                    SlotRef {
                        zone: if matches!(kind, K::Coil | K::SetBool | K::ResetBool) {
                            Zone::Coil
                        } else {
                            Zone::Condition
                        },
                        index: 0,
                    },
                    DragPayload::Palette { kind },
                )
                .unwrap();

            // Tag Bool é aceita.
            app.set_element_tag(rung, slot, Some(0));
            assert_eq!(app.get_element(rung, slot).unwrap().operand, Some(Operand::Tag(0)));

            // Tag Int/Real e literais (mesmo Bool) são rejeitados.
            app.set_element_tag(rung, slot, Some(2));
            app.set_element_tag(rung, slot, Some(3));
            app.set_element_lhs(rung, slot, Some(Operand::Literal(Value::Bool(true))));
            app.set_element_lhs(rung, slot, Some(Operand::Literal(Value::Int(1))));
            assert_eq!(app.get_element(rung, slot).unwrap().operand, Some(Operand::Tag(0)));
        }
        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());
    }

    #[test]
    fn move_rung_reorders_without_losing_data() {
        use crate::widgets::rung::rung::{DragPayload, Selection, SlotRef, Zone};
        use logic_core::model::{LadderElementKind as K, Operand, Value};

        let mut app = StudioApp::new(); // 0/1 Bool, 2 Int, 3 Real
        for _ in 0..3 {
            app.add_new_rung().unwrap();
        }
        let gap_cond = SlotRef {
            zone: Zone::Condition,
            index: 0,
        };
        let gap_coil = SlotRef {
            zone: Zone::Coil,
            index: 0,
        };

        // Rung 0: NA(botão) + Coil(bomba), comentário de rung e de item.
        let (_, na) = app
            .apply_drop(0, gap_cond, DragPayload::Palette { kind: K::NormalOpen })
            .unwrap();
        app.set_element_tag(0, na, Some(0));
        *app.element_comment_mut(0, na).unwrap() = "partida".to_owned();
        let (_, coil) = app
            .apply_drop(0, gap_coil, DragPayload::Palette { kind: K::Coil })
            .unwrap();
        app.set_element_tag(0, coil, Some(1));
        app.set_comment(0, "rung zero");

        // Rung 1: Equal(5, 2) Int.
        let (_, eq) = app
            .apply_drop(1, gap_cond, DragPayload::Palette { kind: K::Equal })
            .unwrap();
        assert!(app.set_compare_operands(
            1,
            eq,
            Some(Operand::Literal(Value::Int(5))),
            Some(Operand::Literal(Value::Int(2))),
        ));
        app.set_comment(1, "rung um");

        // Rung 2: NA + Coil completos (para o programa compilar).
        let (_, na2) = app
            .apply_drop(2, gap_cond, DragPayload::Palette { kind: K::NormalOpen })
            .unwrap();
        app.set_element_tag(2, na2, Some(0));
        let (_, coil2) = app
            .apply_drop(2, gap_coil, DragPayload::Palette { kind: K::Coil })
            .unwrap();
        app.set_element_tag(2, coil2, Some(1));
        app.set_comment(2, "rung dois");

        // Move a rung 0 para depois da última (índice de inserção 3).
        app.move_rung(0, 3);
        assert_eq!(app.rungs_len(), 3);
        assert_eq!(app.get_comment(0), Some("rung um"));
        assert_eq!(app.get_comment(1), Some("rung dois"));
        assert_eq!(app.get_comment(2), Some("rung zero"));
        assert_eq!(app.selection(), Selection::Rung(2));

        let rungs = app.get_rungs();
        let ids: std::vec::Vec<_> = rungs.iter().map(|r| r.id).collect();
        assert_eq!(ids, vec![0, 1, 2]);
        for (index, rung) in rungs.iter().enumerate() {
            assert!(rung.elements.iter().all(|el| el.rung == index as u32));
        }

        // Rung movida mantém blocos, operandos, comentário de item e colunas.
        let moved = &rungs[2];
        assert_eq!(moved.elements.len(), 2);
        assert_eq!(moved.elements[0].kind, K::NormalOpen);
        assert_eq!(moved.elements[0].operand, Some(Operand::Tag(0)));
        assert_eq!(moved.elements[0].col, 1);
        assert_eq!(moved.elements[1].kind, K::Coil);
        assert_eq!(moved.elements[1].operand, Some(Operand::Tag(1)));
        assert_eq!(moved.elements[1].col, 5);
        assert_eq!(
            app.get_element_comment(2, SlotRef { zone: Zone::Condition, index: 1 }),
            Some("partida")
        );
        // Rung 1 (Equal Int) também preservada na nova posição.
        assert_eq!(rungs[0].elements[0].kind, K::Equal);
        assert_eq!(rungs[0].elements[0].operand, Some(Operand::Literal(Value::Int(5))));

        // Move de volta para o topo; dados continuam intactos.
        app.move_rung(2, 0);
        assert_eq!(app.get_comment(0), Some("rung zero"));
        assert_eq!(app.get_comment(1), Some("rung um"));
        assert_eq!(app.get_comment(2), Some("rung dois"));
        let rungs = app.get_rungs();
        assert_eq!(rungs[0].elements[0].kind, K::NormalOpen);
        assert_eq!(rungs[0].elements[1].kind, K::Coil);
        assert_eq!(
            app.get_element_comment(0, SlotRef { zone: Zone::Condition, index: 1 }),
            Some("partida")
        );
        assert_eq!(app.selection(), Selection::Rung(0));

        // Mover para a própria posição é no-op.
        app.move_rung(1, 1);
        assert_eq!(app.get_comment(1), Some("rung um"));
        assert_eq!(app.get_rung_widgets_mut()[1].id(), 1);

        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());
    }

    #[test]
    fn palette_drop_on_block_replaces_kind_keeping_configuration() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};
        use logic_core::model::{LadderElementKind as K, Operand, Value};

        let mut app = StudioApp::new();
        app.add_new_rung().unwrap();
        let gap_cond = SlotRef {
            zone: Zone::Condition,
            index: 0,
        };
        let gap_coil = SlotRef {
            zone: Zone::Coil,
            index: 0,
        };

        // Condição: NA -> NF -> Equal -> NotEqual preserva tag e comentário.
        let (rung, cond) = app
            .apply_drop(0, gap_cond, DragPayload::Palette { kind: K::NormalOpen })
            .unwrap();
        app.set_element_tag(rung, cond, Some(0));
        *app.element_comment_mut(rung, cond).unwrap() = "partida".to_owned();

        let (rung2, cond2) = app
            .apply_drop(0, cond, DragPayload::Palette { kind: K::NormalClosed })
            .unwrap();
        assert_eq!((rung2, cond2), (0, cond));
        let el = app.get_element(0, cond).unwrap();
        assert_eq!(el.kind, K::NormalClosed);
        assert_eq!(el.operand, Some(Operand::Tag(0)));
        assert_eq!(app.get_rungs()[0].elements.len(), 1);
        assert_eq!(app.get_element_comment(0, cond), Some("partida"));

        let (_, cond3) = app
            .apply_drop(0, cond, DragPayload::Palette { kind: K::Equal })
            .unwrap();
        let el = app.get_element(0, cond3).unwrap();
        assert_eq!(el.kind, K::Equal);
        assert_eq!(el.operand, Some(Operand::Tag(0)));
        assert_eq!(el.rhs, None);

        app.set_element_rhs(0, cond3, Some(Operand::Literal(Value::Bool(true))));
        let (_, cond4) = app
            .apply_drop(0, cond, DragPayload::Palette { kind: K::NotEqual })
            .unwrap();
        let el = app.get_element(0, cond4).unwrap();
        assert_eq!(el.kind, K::NotEqual);
        assert_eq!(el.operand, Some(Operand::Tag(0)));
        assert_eq!(el.rhs, Some(Operand::Literal(Value::Bool(true))));
        assert_eq!(app.get_element_comment(0, cond), Some("partida"));

        // Comparação com literais Int -> NA perde operandos incompatíveis, mantém comentário.
        let (_, eq) = app
            .apply_drop(0, SlotRef { zone: Zone::Condition, index: 2 }, DragPayload::Palette { kind: K::Equal })
            .unwrap();
        assert!(app.set_compare_operands(
            0,
            eq,
            Some(Operand::Literal(Value::Int(5))),
            Some(Operand::Literal(Value::Int(2))),
        ));
        *app.element_comment_mut(0, eq).unwrap() = "contagem".to_owned();
        let (_, na) = app
            .apply_drop(0, eq, DragPayload::Palette { kind: K::NormalOpen })
            .unwrap();
        let el = app.get_element(0, na).unwrap();
        assert_eq!(el.kind, K::NormalOpen);
        assert_eq!(el.operand, None);
        assert_eq!(el.rhs, None);
        assert_eq!(app.get_element_comment(0, na), Some("contagem"));
        assert_eq!(app.get_rungs()[0].elements.len(), 2);
        app.set_element_tag(0, na, Some(0));

        // Bobina: Coil -> Set -> Reset preserva tag Bool e comentário.
        let (rung, coil) = app
            .apply_drop(0, gap_coil, DragPayload::Palette { kind: K::Coil })
            .unwrap();
        app.set_element_tag(rung, coil, Some(1));
        *app.element_comment_mut(rung, coil).unwrap() = "motor".to_owned();
        let (_, coil2) = app
            .apply_drop(0, coil, DragPayload::Palette { kind: K::SetBool })
            .unwrap();
        let el = app.get_element(0, coil2).unwrap();
        assert_eq!(el.kind, K::SetBool);
        assert_eq!(el.operand, Some(Operand::Tag(1)));
        assert_eq!(app.get_element_comment(0, coil), Some("motor"));
        assert_eq!(app.get_rungs()[0].elements.len(), 3);

        let (_, coil3) = app
            .apply_drop(0, coil, DragPayload::Palette { kind: K::ResetBool })
            .unwrap();
        assert_eq!(app.get_element(0, coil3).unwrap().kind, K::ResetBool);
        assert_eq!(app.get_element(0, coil3).unwrap().operand, Some(Operand::Tag(1)));
        assert_eq!(app.get_element_comment(0, coil), Some("motor"));

        // Soltar em gap continua inserindo novo bloco.
        let (_, added) = app
            .apply_drop(0, gap_coil, DragPayload::Palette { kind: K::Coil })
            .unwrap();
        assert_eq!(added, SlotRef { zone: Zone::Coil, index: 1 });
        assert_eq!(app.get_rungs()[0].elements.len(), 4);
        app.set_element_tag(0, added, Some(1));

        app.sync_repo();
        assert!(app.get_repo().compile().is_ok());
    }

    #[test]
    fn function_block_stores_selected_project_function() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};
        use logic_core::model::LadderElementKind as K;

        let mut app = StudioApp::new();
        app.add_new_rung().unwrap();
        let fid = app.add_function("controle").unwrap();
        let gap = SlotRef {
            zone: Zone::Condition,
            index: 0,
        };
        let (rung, slot) = app
            .apply_drop(0, gap, DragPayload::Palette { kind: K::Function })
            .unwrap();
        assert_eq!(app.get_element(rung, slot).unwrap().function, None);

        app.set_element_function(rung, slot, Some(fid));
        assert_eq!(app.get_element(rung, slot).unwrap().function, Some(fid));

        // Função inexistente é ignorada.
        app.set_element_function(rung, slot, Some(999));
        assert_eq!(app.get_element(rung, slot).unwrap().function, Some(fid));

        // Excluir a função limpa a referência do bloco.
        assert!(app.delete_function(fid));
        assert_eq!(app.get_element(rung, slot).unwrap().function, None);

        let fid2 = app.add_function("controle2").unwrap();
        app.set_element_function(rung, slot, Some(fid2));
        assert_eq!(app.get_element(rung, slot).unwrap().function, Some(fid2));
        app.set_element_function(rung, slot, None);
        assert_eq!(app.get_element(rung, slot).unwrap().function, None);
    }

    #[test]
    fn function_rungs_are_merged_into_program_when_called_in_main() {
        use crate::widgets::rung::rung::{DragPayload, SlotRef, Zone};
        use logic_core::model::LadderElementKind as K;

        let mut app = StudioApp::new();
        let fid = app.add_function("controle").unwrap();

        // Edita a função como se fosse o main.
        app.open_function(fid);
        assert_eq!(app.active_function(), Some(fid));
        app.add_new_rung().unwrap();
        let (r, s) = app
            .apply_drop(
                0,
                SlotRef {
                    zone: Zone::Condition,
                    index: 0,
                },
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        app.set_element_tag(r, s, Some(0));
        let (r, s) = app
            .apply_drop(
                0,
                SlotRef {
                    zone: Zone::Coil,
                    index: 0,
                },
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();
        app.set_element_tag(r, s, Some(1));

        // Volta para a main e chama a função.
        app.activate_function(0);
        assert_eq!(app.active_function(), Some(0));
        assert!(app.get_rungs().is_empty());
        app.add_new_rung().unwrap();
        let (r, s) = app
            .apply_drop(
                0,
                SlotRef {
                    zone: Zone::Condition,
                    index: 0,
                },
                DragPayload::Palette { kind: K::Function },
            )
            .unwrap();
        app.set_element_function(r, s, Some(fid));
        let (r, s) = app
            .apply_drop(
                0,
                SlotRef {
                    zone: Zone::Coil,
                    index: 0,
                },
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();
        app.set_element_tag(r, s, Some(1));

        app.sync_repo();
        let program = &app.project().program;
        assert_eq!(program.rungs.len(), 2);
        assert_eq!(program.rungs[0].id, 0);
        assert_eq!(program.rungs[0].elements[0].kind, K::Function);
        assert_eq!(program.rungs[0].elements[0].function, Some(fid));
        assert_eq!(program.rungs[1].id, 1);
        assert_eq!(program.rungs[1].elements[0].kind, K::NormalOpen);
        assert_eq!(program.rungs[1].elements[0].rung, 1);
        assert_eq!(app.project().function(fid).unwrap().rungs.len(), 1);
        assert!(app.get_repo().compile().is_ok());

        // A função continua com a própria rung ao voltar para a aba dela.
        app.activate_function(fid);
        assert_eq!(app.get_rungs().len(), 1);
        assert_eq!(app.get_rungs()[0].id, 0);
    }

    #[test]
    fn new_project_resets_and_function_tabs_work() {
        let mut app = StudioApp::new();
        app.add_new_rung().unwrap();
        let id = app.add_function("fb_1").unwrap();
        assert_eq!(app.open_functions(), &[0]);

        app.open_function(id);
        assert_eq!(app.active_function(), Some(id));
        assert_eq!(app.open_functions(), &[0, id]);

        app.close_function(id);
        assert_eq!(app.active_function(), Some(0));
        assert_eq!(app.open_functions(), &[0]);

        app.open_function(id);
        assert!(app.delete_function(id));
        assert_eq!(app.open_functions(), &[0]);
        assert_eq!(app.functions().len(), 1);

        app.new_project("Outro", logic_core::model::Language::Ladder);
        assert_eq!(app.project().name, "Outro");
        assert_eq!(app.rungs_len(), 0);
        assert_eq!(app.functions().len(), 1);
        assert_eq!(app.functions()[0].name, "main");
        assert_eq!(app.open_functions(), &[0]);
        assert_eq!(app.active_function(), Some(0));
        assert!(!app.is_editor_minimized());
    }
}
