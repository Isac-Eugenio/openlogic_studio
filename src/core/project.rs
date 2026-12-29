//! Modelo de projeto da IDE.
//!
//! O `Program` do `logic_core` é o arquivo central (tags, rungs e target).
//! Aqui ficam os conceitos de projeto/IDE que o núcleo não conhece:
//! configurações, arquivos fonte e a organização visual das tags em tabelas.
//!
//! As tabelas de tags são apenas uma visão de front-end: os dados reais
//! continuam no `Program.tags` (`Vec<Tag>`) e são manipulados por
//! [`Project::add_tag`], [`Project::edit_tag`] e [`Project::delete_tag`].

use std::collections::BTreeSet;

use logic_core::model::{Language, Program, Rung, Tag, TagId};

/// Identificador de uma tabela de variáveis (organização de UI).
pub type TagTableId = u32;
/// Identificador de uma função do projeto.
pub type FunctionId = u32;

/// Tabela visual de variáveis: agrupa tags do `Program.tags` por id.
#[derive(Debug, Clone, PartialEq)]
pub struct TagTable {
    pub id: TagTableId,
    pub name: String,
    /// Tabela geral única que recebe as tags por padrão.
    pub is_default: bool,
    pub tag_ids: Vec<TagId>,
}

/// Uma função do projeto. Por enquanto o modelo é apenas nome.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectFunction {
    pub id: FunctionId,
    pub name: String,
    /// Rungs da função (mesma estrutura do programa principal).
    pub rungs: Vec<Rung>,
}

/// Configurações de firmware (espaço reservado para o Device Configuration).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FirmwareConfig {
    // Futuro: opções de firmware, clock, logging, etc.
}

/// Configurações do projeto e da IDE.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProjectConfig {
    pub firmware: FirmwareConfig,
}

/// Erros de manipulação do projeto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectError {
    EmptyName,
    DuplicateName,
    NotFound,
    Protected,
}

/// Projeto do OpenLogic Studio (o que será gerado como pasta de projeto).
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub name: String,
    /// Linguagem dos arquivos do projeto (por enquanto sempre Ladder).
    pub language: Language,
    /// Arquivo central do programa (tags, rungs e target).
    pub program: Program,
    /// Configurações do projeto e da IDE.
    pub config: ProjectConfig,
    /// Funções do projeto (sempre contém a `main`).
    pub functions: Vec<ProjectFunction>,
    /// Tabelas visuais de variáveis (front-end sobre `program.tags`).
    pub tag_tables: Vec<TagTable>,
    /// IDs das tags marcadas como constantes (metadado da IDE).
    pub tag_constants: BTreeSet<TagId>,
}

impl Default for Project {
    fn default() -> Self {
        Self::new("Projeto")
    }
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            language: Language::Ladder,
            program: Program::default(),
            config: ProjectConfig::default(),
            functions: vec![ProjectFunction {
                id: 0,
                name: "main".to_owned(),
                rungs: Vec::new(),
            }],
            tag_tables: vec![TagTable {
                id: 0,
                name: "Variáveis padrão".to_owned(),
                is_default: true,
                tag_ids: Vec::new(),
            }],
            tag_constants: BTreeSet::new(),
        }
    }

    // --- Tabelas de tags (front-end) ---

    pub fn default_tag_table_id(&self) -> Option<TagTableId> {
        self.tag_tables
            .iter()
            .find(|table| table.is_default)
            .or_else(|| self.tag_tables.first())
            .map(|table| table.id)
    }

    pub fn tag_table(&self, id: TagTableId) -> Option<&TagTable> {
        self.tag_tables.iter().find(|table| table.id == id)
    }

    pub fn tag_table_mut(&mut self, id: TagTableId) -> Option<&mut TagTable> {
        self.tag_tables.iter_mut().find(|table| table.id == id)
    }

    /// Cria uma nova tabela de variáveis (vazia).
    pub fn add_tag_table(&mut self, name: impl Into<String>) -> Result<TagTableId, ProjectError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(ProjectError::EmptyName);
        }
        if self
            .tag_tables
            .iter()
            .any(|table| table.name.eq_ignore_ascii_case(name.trim()))
        {
            return Err(ProjectError::DuplicateName);
        }
        let id = self
            .tag_tables
            .iter()
            .map(|table| table.id)
            .max()
            .unwrap_or(0)
            + 1;
        self.tag_tables.push(TagTable {
            id,
            name: name.trim().to_owned(),
            is_default: false,
            tag_ids: Vec::new(),
        });
        Ok(id)
    }

    pub fn rename_tag_table(&mut self, id: TagTableId, name: impl Into<String>) -> bool {
        let name = name.into();
        let name = name.trim();
        if name.is_empty()
            || self
                .tag_tables
                .iter()
                .any(|table| table.id != id && table.name.eq_ignore_ascii_case(name))
        {
            return false;
        }
        let Some(table) = self.tag_table_mut(id) else {
            return false;
        };
        table.name = name.to_owned();
        true
    }

    /// Remove uma tabela não-padrão. As tags dela voltam para a tabela padrão
    /// (as tags em si continuam no `Program.tags`).
    pub fn delete_tag_table(&mut self, id: TagTableId) -> bool {
        let Some(index) = self.tag_tables.iter().position(|table| table.id == id) else {
            return false;
        };
        if self.tag_tables[index].is_default {
            return false;
        }
        let moved = self.tag_tables.remove(index).tag_ids;
        let default_index = self
            .tag_tables
            .iter()
            .position(|table| table.is_default)
            .or((!self.tag_tables.is_empty()).then_some(0));
        if let Some(default) = default_index.and_then(|i| self.tag_tables.get_mut(i)) {
            for tag_id in moved {
                if !default.tag_ids.contains(&tag_id) {
                    default.tag_ids.push(tag_id);
                }
            }
        }
        true
    }

    // --- Tags (dados reais em `program.tags`) ---

    pub fn tag(&self, id: TagId) -> Option<&Tag> {
        self.program.tags.iter().find(|tag| tag.id == id)
    }

    pub fn next_tag_id(&self) -> TagId {
        self.program
            .tags
            .iter()
            .map(|tag| tag.id)
            .max()
            .map_or(0, |id| id + 1)
    }

    pub fn is_tag_constant(&self, id: TagId) -> bool {
        self.tag_constants.contains(&id)
    }

    /// Marca/desmarca uma tag existente como constante.
    pub fn set_tag_constant(&mut self, id: TagId, constant: bool) -> bool {
        if self.tag(id).is_none() {
            return false;
        }
        if constant {
            self.tag_constants.insert(id);
        } else {
            self.tag_constants.remove(&id);
        }
        true
    }

    /// Adiciona uma tag no `Program.tags` e registra o id na tabela informada.
    pub fn add_tag(&mut self, table_id: TagTableId, tag: Tag) -> Result<(), Tag> {
        if self.tag_table(table_id).is_none() || self.tag(tag.id).is_some() {
            return Err(tag);
        }
        self.program.tags.push(tag.clone());
        if let Some(table) = self.tag_table_mut(table_id) {
            table.tag_ids.push(tag.id);
        }
        Ok(())
    }

    /// Adiciona na tabela padrão (usado quando não há tabela escolhida).
    pub fn add_tag_default(&mut self, tag: Tag) -> Result<(), Tag> {
        let Some(table_id) = self.default_tag_table_id() else {
            return Err(tag);
        };
        self.add_tag(table_id, tag)
    }

    /// Substitui a tag de mesmo id no `Program.tags`.
    pub fn edit_tag(&mut self, tag: Tag) -> bool {
        let Some(existing) = self.program.tags.iter_mut().find(|t| t.id == tag.id) else {
            return false;
        };
        *existing = tag;
        true
    }

    /// Remove a tag do `Program.tags` e de todas as tabelas que a referenciam.
    pub fn delete_tag(&mut self, id: TagId) -> Option<Tag> {
        let index = self.program.tags.iter().position(|tag| tag.id == id)?;
        let removed = self.program.tags.remove(index);
        self.tag_constants.remove(&id);
        for table in &mut self.tag_tables {
            table.tag_ids.retain(|&tag_id| tag_id != id);
        }
        Some(removed)
    }

    /// Tags de uma tabela, na ordem em que estão no `Program.tags`.
    pub fn tags_in_table(&self, table_id: TagTableId) -> Vec<Tag> {
        let Some(table) = self.tag_table(table_id) else {
            return Vec::new();
        };
        table
            .tag_ids
            .iter()
            .filter_map(|id| self.tag(*id).cloned())
            .collect()
    }

    /// Substitui o vetor de tags mantendo as tabelas consistentes.
    pub fn set_tags(&mut self, tags: Vec<Tag>) {
        self.program.tags = tags;
        let existing: Vec<TagId> = self.program.tags.iter().map(|tag| tag.id).collect();
        self.tag_constants.retain(|id| existing.contains(id));
        for table in &mut self.tag_tables {
            table.tag_ids.retain(|id| existing.contains(id));
        }
        let missing: Vec<TagId> = self
            .program
            .tags
            .iter()
            .map(|tag| tag.id)
            .filter(|id| {
                !self
                    .tag_tables
                    .iter()
                    .any(|table| table.tag_ids.contains(id))
            })
            .collect();
        let default_index = self
            .tag_tables
            .iter()
            .position(|table| table.is_default)
            .or((!self.tag_tables.is_empty()).then_some(0));
        if let Some(default) = default_index.and_then(|i| self.tag_tables.get_mut(i)) {
            default.tag_ids.extend(missing);
        }
    }

    // --- Funções do projeto ---

    pub fn function(&self, id: FunctionId) -> Option<&ProjectFunction> {
        self.functions.iter().find(|function| function.id == id)
    }

    pub fn function_mut(&mut self, id: FunctionId) -> Option<&mut ProjectFunction> {
        self.functions.iter_mut().find(|function| function.id == id)
    }

    pub fn main_function(&self) -> Option<&ProjectFunction> {
        self.functions.iter().find(|function| function.name == "main")
    }

    pub fn add_function(&mut self, name: impl Into<String>) -> Result<FunctionId, ProjectError> {
        let name = name.into();
        let name = name.trim();
        if name.is_empty() {
            return Err(ProjectError::EmptyName);
        }
        if self
            .functions
            .iter()
            .any(|function| function.name.eq_ignore_ascii_case(name))
        {
            return Err(ProjectError::DuplicateName);
        }
        let id = self.functions.iter().map(|function| function.id).max().unwrap_or(0) + 1;
        self.functions.push(ProjectFunction {
            id,
            name: name.to_owned(),
            rungs: Vec::new(),
        });
        Ok(id)
    }

    pub fn delete_function(&mut self, id: FunctionId) -> bool {
        let Some(index) = self.functions.iter().position(|function| function.id == id) else {
            return false;
        };
        if self.functions[index].name == "main" {
            return false;
        }
        self.functions.remove(index);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use logic_core::model::Value;

    #[test]
    fn new_project_has_main_and_default_table() {
        let project = Project::new("Teste");
        assert_eq!(project.name, "Teste");
        assert_eq!(project.functions.len(), 1);
        assert_eq!(project.main_function().unwrap().name, "main");
        assert_eq!(project.tag_tables.len(), 1);
        assert!(project.tag_tables[0].is_default);
    }

    #[test]
    fn tag_tables_manipulate_program_tags() {
        let mut project = Project::new("Teste");
        let default_id = project.default_tag_table_id().unwrap();
        let extra_id = project.add_tag_table("Motor").unwrap();

        assert!(project.add_tag(default_id, Tag::new(0, "botao", Value::Bool(false))).is_ok());
        assert!(project.add_tag(extra_id, Tag::new(1, "velocidade", Value::Int(10))).is_ok());

        assert_eq!(project.program.tags.len(), 2);
        assert_eq!(project.tags_in_table(default_id).len(), 1);
        assert_eq!(project.tags_in_table(extra_id).len(), 1);
        assert_eq!(project.tags_in_table(extra_id)[0].name, "velocidade");
        assert!(project.set_tag_constant(1, true));
        assert!(project.is_tag_constant(1));

        assert!(project.add_tag(default_id, Tag::new(1, "dup", Value::Bool(false))).is_err());

        let mut edited = project.tag(1).unwrap().clone();
        edited.name = "velocidade_alvo".to_owned();
        assert!(project.edit_tag(edited));
        assert_eq!(project.tag(1).unwrap().name, "velocidade_alvo");

        assert!(project.delete_tag_table(extra_id));
        assert_eq!(project.program.tags.len(), 2);
        assert_eq!(project.tags_in_table(default_id).len(), 2);

        assert!(project.delete_tag(1).is_some());
        assert!(!project.is_tag_constant(1));
        assert_eq!(project.program.tags.len(), 1);
        assert_eq!(project.tags_in_table(default_id).len(), 1);
    }

    #[test]
    fn default_table_and_main_file_are_protected() {
        let mut project = Project::new("Teste");
        let default_id = project.default_tag_table_id().unwrap();
        assert!(!project.delete_tag_table(default_id));
        assert!(!project.delete_function(0));
        assert!(project.add_tag_table("").is_err());
        assert!(project.add_tag_table("Variáveis padrão").is_err());
        assert!(project.add_function("main").is_err());
    }

    #[test]
    fn functions_can_be_created_and_removed_except_main() {
        let mut project = Project::new("Teste");
        let fb = project.add_function("fb_motor").unwrap();
        let fc = project.add_function("fc_media").unwrap();
        assert_eq!(project.functions.len(), 3);
        assert!(project.function(fb).is_some());
        assert!(project.delete_function(fb));
        assert!(project.delete_function(fc));
        assert_eq!(project.functions.len(), 1);
        assert!(!project.delete_function(0));
    }

    #[test]
    fn set_tags_keeps_tables_consistent() {
        let mut project = Project::new("Teste");
        let t = project.add_tag_table("Extra").unwrap();
        project
            .add_tag(project.default_tag_table_id().unwrap(), Tag::new(0, "a", Value::Bool(false)))
            .unwrap();
        project.set_tags(vec![
            Tag::new(0, "a", Value::Bool(false)),
            Tag::new(5, "b", Value::Int(1)),
        ]);
        assert_eq!(project.program.tags.len(), 2);
        assert_eq!(project.tags_in_table(project.default_tag_table_id().unwrap()).len(), 2);
        assert!(project.tags_in_table(t).is_empty());
    }
}
