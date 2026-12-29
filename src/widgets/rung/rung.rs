//! Modelo editável de um rung draggable.
//!
//! # Contrato do rung
//!
//! `START_RUNG` + [condições e posições livres | wire central | coils e posições livres] + `END_RUNG`.
//!
//! Não há restrição de qual item da paleta pode cair em qual posição: o único
//! invariante é a **ordem** dos blocos — todas as condições sempre antes de
//! todas as coils (uma condição só vem antes de outra condição; uma coil vem
//! depois das condições e antes de outra coil).
//!
//! Em cada zona os blocos são intercalados por posições livres (gaps):
//!
//! ```text
//! |— [gap] [cond] [gap] — [wire central] — [gap] [coil] [gap] —|
//! ```
//!
//! Assim sempre há um slot livre **antes e depois** de cada bloco, permitindo
//! inserir uma condição ou uma coil antes ou depois de qualquer outra, com
//! exatamente uma `WIRE` (estética, sem `Element`) entre cada par de objetos.
//! Soltar um item da paleta sobre um bloco **troca o tipo** do bloco,
//! preservando operandos/comentário compatíveis.
//! O dado final continua sendo um `logic_core::model::Rung`.

use logic_core::model::{DataType, Element, LadderElementKind, Operand, Rung, RungId, Tag};

/// Limite de blocos por zona (condições ou coils).
pub const MAX_BLOCKS_PER_ZONE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    Condition,
    Coil,
}

impl Zone {
    pub const fn from_kind(kind: LadderElementKind) -> Option<Self> {
        use LadderElementKind::*;
        match kind {
            NormalOpen | NormalClosed | Equal | NotEqual | Function => Some(Self::Condition),
            Coil | SetBool | ResetBool => Some(Self::Coil),
        }
    }
}

/// Posição dentro de uma zona: `index` par = gap livre, `index` ímpar = bloco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SlotRef {
    pub zone: Zone,
    pub index: usize,
}

impl SlotRef {
    pub fn is_gap(self) -> bool {
        self.index % 2 == 0
    }

    /// Índice do bloco (0 = primeiro da zona) quando `index` é ímpar.
    pub fn block_index(self) -> Option<usize> {
        if self.is_gap() {
            None
        } else {
            Some(self.index / 2)
        }
    }

    /// Índice do gap (0 = antes do primeiro bloco, `n` = depois do último).
    pub fn gap_index(self) -> usize {
        self.index / 2
    }
}

/// Item selecionado na UI (usado para destacar a linha e para a tecla Delete).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Selection {
    #[default]
    None,
    /// Seleção no início do rung (`START_RUNG`): Delete remove o rung inteiro.
    Rung(usize),
    /// Seleção de um bloco em um rung: Delete remove o bloco.
    Element { rung: usize, slot: SlotRef },
}

/// Carga transportada pelo drag-and-drop (paleta ou bloco já no rung).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPayload {
    Palette { kind: LadderElementKind },
    /// Arraste de "New Rung" na paleta: soltar nas extremidades (ou no centro
    /// quando não há rungs) insere uma rung nova.
    NewRung,
    /// Item "Novo bloco" da paleta (abre a criação de arquivo; não vai para o rung).
    NewFile,
    /// Arraste de uma rung inteira pela numeração/START_RUNG para reordenar.
    Rung { from: usize },
    Block {
        rung: RungId,
        from: SlotRef,
        kind: LadderElementKind,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RungError {
    ForeignRung,
    OutOfRange,
    BlockLimit,
    NotABlock,
}

impl core::fmt::Display for RungError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ForeignRung => write!(f, "bloco pertence a outro degrau"),
            Self::OutOfRange => write!(f, "posição fora do degrau"),
            Self::BlockLimit => write!(f, "limite de blocos atingido"),
            Self::NotABlock => write!(f, "carga não é um bloco de degrau"),
        }
    }
}

/// Bloco visual: o `Element` de domínio + comentário do usuário (UI-only).
#[derive(Debug, Clone, PartialEq)]
struct Block {
    element: Element,
    comment: String,
}

fn operand_data_type(operand: Operand, tags: &[Tag]) -> Option<DataType> {
    match operand {
        Operand::Tag(id) => tags.iter().find(|tag| tag.id == id).map(|tag| tag.data_type),
        Operand::Literal(value) => Some(value.data_type()),
    }
}

/// Estado editável de um rung: zonas de blocos + o `Rung` de domínio sincronizado.
#[derive(Debug, Clone, PartialEq)]
pub struct RungWidget {
    rung: Rung,
    conditions: Vec<Block>,
    coils: Vec<Block>,
}

impl RungWidget {
    pub fn new(id: RungId) -> Self {
        let mut widget = Self {
            rung: Rung {
                id,
                elements: Vec::new(),
            },
            conditions: Vec::new(),
            coils: Vec::new(),
        };
        widget.rebuild_rung();
        widget
    }

    /// Constrói a partir de um `Rung` existente, separando condições e coils.
    pub fn from_rung(rung: Rung) -> Self {
        let mut conditions: Vec<Block> = rung
            .elements
            .iter()
            .copied()
            .filter(|el| Zone::from_kind(el.kind) == Some(Zone::Condition))
            .map(|element| Block {
                element,
                comment: String::new(),
            })
            .collect();
        let mut coils: Vec<Block> = rung
            .elements
            .iter()
            .copied()
            .filter(|el| Zone::from_kind(el.kind) == Some(Zone::Coil))
            .map(|element| Block {
                element,
                comment: String::new(),
            })
            .collect();
        conditions.sort_by_key(|block| block.element.col);
        coils.sort_by_key(|block| block.element.col);
        let mut widget = Self {
            rung: Rung {
                id: rung.id,
                elements: Vec::new(),
            },
            conditions,
            coils,
        };
        widget.rebuild_rung();
        widget
    }

    pub fn id(&self) -> RungId {
        self.rung.id
    }

    pub fn rung(&self) -> &Rung {
        &self.rung
    }

    pub fn to_rung(&self) -> Rung {
        self.rung.clone()
    }

    pub fn into_rung(self) -> Rung {
        self.rung
    }

    /// Define o `RungId` (de acordo com a ordem no programa) e atualiza os elementos.
    pub fn set_rung_id(&mut self, id: RungId) {
        self.rung.id = id;
        self.rebuild_rung();
    }

    pub fn conditions_len(&self) -> usize {
        self.conditions.len()
    }

    pub fn coils_len(&self) -> usize {
        self.coils.len()
    }

    fn blocks_len(&self, zone: Zone) -> usize {
        match zone {
            Zone::Condition => self.conditions.len(),
            Zone::Coil => self.coils.len(),
        }
    }

    fn zone_vec(&self, zone: Zone) -> &[Block] {
        match zone {
            Zone::Condition => &self.conditions,
            Zone::Coil => &self.coils,
        }
    }

    fn zone_vec_mut(&mut self, zone: Zone) -> &mut Vec<Block> {
        match zone {
            Zone::Condition => &mut self.conditions,
            Zone::Coil => &mut self.coils,
        }
    }

    /// Coluna inicial da zona (`START_RUNG` fica em `-1`).
    pub fn zone_start_col(&self, zone: Zone) -> u16 {
        match zone {
            Zone::Condition => 0,
            Zone::Coil => (2 * self.conditions.len() + 2) as u16,
        }
    }

    /// Coluna da wire central (jumper entre condições e coils).
    pub fn center_col(&self) -> u16 {
        (2 * self.conditions.len() + 1) as u16
    }

    /// Total de colunas entre `START_RUNG` e `END_RUNG`.
    pub fn columns(&self) -> usize {
        (self.center_col() + 2 + 2 * self.coils.len() as u16) as usize
    }

    /// Quantidade de posições (gaps + blocos) em uma zona.
    pub fn slot_count(&self, zone: Zone) -> usize {
        2 * self.blocks_len(zone) + 1
    }

    pub fn slot_col(&self, slot: SlotRef) -> u16 {
        self.zone_start_col(slot.zone) + slot.index as u16
    }

    /// Todas as posições de drop, da esquerda para a direita.
    pub fn slots(&self) -> impl Iterator<Item = (SlotRef, u16, Option<&Element>)> {
        let conditions = (0..self.slot_count(Zone::Condition)).map(|index| {
            let slot = SlotRef {
                zone: Zone::Condition,
                index,
            };
            let element = slot
                .block_index()
                .and_then(|b| self.conditions.get(b))
                .map(|block| &block.element);
            (slot, self.slot_col(slot), element)
        });
        let coils = (0..self.slot_count(Zone::Coil)).map(|index| {
            let slot = SlotRef {
                zone: Zone::Coil,
                index,
            };
            let element = slot
                .block_index()
                .and_then(|b| self.coils.get(b))
                .map(|block| &block.element);
            (slot, self.slot_col(slot), element)
        });
        conditions.chain(coils)
    }

    pub fn element(&self, slot: SlotRef) -> Option<&Element> {
        self.block(slot).map(|block| &block.element)
    }

    pub fn element_mut(&mut self, slot: SlotRef) -> Option<&mut Element> {
        slot.block_index()
            .and_then(|b| self.zone_vec_mut(slot.zone).get_mut(b))
            .map(|block| &mut block.element)
    }

    fn block(&self, slot: SlotRef) -> Option<&Block> {
        slot.block_index()
            .and_then(|b| self.zone_vec(slot.zone).get(b))
    }

    /// Comentário do bloco (exibido acima do item no rung).
    pub fn element_comment(&self, slot: SlotRef) -> Option<&str> {
        self.block(slot).map(|block| block.comment.as_str())
    }

    /// Acesso editável ao comentário do bloco (usado pelo painel de propriedades).
    pub fn element_comment_mut(&mut self, slot: SlotRef) -> Option<&mut String> {
        slot.block_index()
            .and_then(|b| self.zone_vec_mut(slot.zone).get_mut(b))
            .map(|block| &mut block.comment)
    }

    /// Define o comentário do bloco; acompanha o item quando ele é movido.
    pub fn set_element_comment(&mut self, slot: SlotRef, comment: impl Into<String>) -> bool {
        let Some(block) = slot
            .block_index()
            .and_then(|b| self.zone_vec_mut(slot.zone).get_mut(b))
        else {
            return false;
        };
        block.comment = comment.into();
        true
    }

    /// Define o operando esquerdo (IN1) de um bloco e sincroniza `rung.elements`.
    pub fn set_element_operand(&mut self, slot: SlotRef, operand: Option<Operand>) -> bool {
        let Some(el) = self.element_mut(slot) else {
            return false;
        };
        el.operand = operand;
        self.rebuild_rung();
        true
    }

    /// Define o operando direito (IN2) de um bloco e sincroniza `rung.elements`.
    pub fn set_element_rhs(&mut self, slot: SlotRef, rhs: Option<Operand>) -> bool {
        let Some(el) = self.element_mut(slot) else {
            return false;
        };
        el.rhs = rhs;
        self.rebuild_rung();
        true
    }

    /// Define a função do projeto chamada por um bloco `Function`.
    pub fn set_element_function(&mut self, slot: SlotRef, function: Option<u32>) -> bool {
        let Some(el) = self.element_mut(slot) else {
            return false;
        };
        if el.kind != LadderElementKind::Function {
            return false;
        }
        el.function = function;
        self.rebuild_rung();
        true
    }

    /// Limpa a referência a uma função removida do projeto.
    pub fn clear_function(&mut self, function: u32) -> bool {
        let mut changed = false;
        for vec in [&mut self.conditions, &mut self.coils] {
            for block in vec.iter_mut() {
                if block.element.function == Some(function) {
                    block.element.function = None;
                    changed = true;
                }
            }
        }
        if changed {
            self.rebuild_rung();
        }
        changed
    }

    /// Troca o tipo de um bloco preservando o comentário e os operandos
    /// compatíveis (mesma configuração quando o tipo muda entre coils ou entre
    /// condicionais). Se a zona mudar, o bloco é movido e o novo slot é devolvido.
    pub fn change_element_kind(
        &mut self,
        slot: SlotRef,
        new_kind: LadderElementKind,
        tags: &[Tag],
    ) -> Option<SlotRef> {
        let from_block = slot.block_index()?;
        let old = self.zone_vec(slot.zone).get(from_block)?.clone();
        let new_zone = Zone::from_kind(new_kind)?;

        let is_bool_only = matches!(
            new_kind,
            LadderElementKind::NormalOpen
                | LadderElementKind::NormalClosed
                | LadderElementKind::Coil
                | LadderElementKind::SetBool
                | LadderElementKind::ResetBool
        );
        let is_compare = matches!(
            new_kind,
            LadderElementKind::Equal | LadderElementKind::NotEqual
        );
        let is_function = matches!(new_kind, LadderElementKind::Function);
        let function = if is_function { old.element.function } else { None };

        let preserves_operand = |op: Operand| match op {
            Operand::Tag(id) => {
                let exists = tags.iter().any(|tag| tag.id == id);
                if is_bool_only {
                    tags.iter()
                        .any(|tag| tag.id == id && tag.data_type == DataType::Bool)
                } else {
                    exists
                }
            }
            Operand::Literal(_) => is_compare,
        };
        let operand = if is_function {
            None
        } else {
            old.element.operand.filter(|&op| preserves_operand(op))
        };

        // IN2 só existe nas comparações e precisa ser compatível com IN1.
        let rhs = if is_compare {
            let lhs_t = operand.and_then(|op| operand_data_type(op, tags));
            let rhs_t = old.element.rhs.and_then(|op| operand_data_type(op, tags));
            old.element.rhs.filter(|_| match (lhs_t, rhs_t) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            })
        } else {
            None
        };

        let new_block = Block {
            element: Element {
                kind: new_kind,
                rung: self.rung.id,
                col: 0,
                row: 0,
                operand,
                rhs,
                function: function,
            },
            comment: old.comment,
        };

        let new_slot = if new_zone == slot.zone {
            self.zone_vec_mut(slot.zone)[from_block] = new_block;
            slot
        } else {
            self.zone_vec_mut(slot.zone).remove(from_block);
            let dest_vec = self.zone_vec_mut(new_zone);
            let dest = from_block.min(dest_vec.len());
            dest_vec.insert(dest, new_block);
            SlotRef {
                zone: new_zone,
                index: 2 * dest + 1,
            }
        };
        self.rebuild_rung();
        Some(new_slot)
    }

    fn check_slot(&self, slot: SlotRef) -> Result<(), RungError> {
        if slot.index >= self.slot_count(slot.zone) {
            return Err(RungError::OutOfRange);
        }
        Ok(())
    }

    /// Aplica um drop: em gap insere; sobre bloco existente sobrescreve (paleta)
    /// ou troca de posição (bloco arrastado).
    pub fn apply_drop(&mut self, to: SlotRef, payload: DragPayload) -> Result<Option<SlotRef>, RungError> {
        self.check_slot(to)?;
        let placed: (Zone, usize);
        match payload {
            DragPayload::NewRung | DragPayload::NewFile | DragPayload::Rung { .. } => {
                return Err(RungError::NotABlock)
            }
            DragPayload::Palette { kind } => {
                let zone = Zone::from_kind(kind).unwrap_or(to.zone);
                let len = self.blocks_len(zone);
                // Todo item nasce com endereço nulo até uma tag ser escolhida.
                let el = Element {
                    kind,
                    rung: self.id(),
                    col: self.slot_col(to),
                    row: 0,
                    operand: None,
                    rhs: None,
                    function: None,
                };
                let new_block = Block {
                    element: el,
                    comment: String::new(),
                };
                let block = match (to.zone, to.block_index()) {
                    (to_zone, Some(block)) if to_zone == zone => {
                        // Sobrescreve o bloco, mantendo sua posição na zona.
                        self.zone_vec_mut(zone)[block] = new_block;
                        block
                    }
                    _ => {
                        // Insere no gap (ou no ponto correspondente da zona do item).
                        let gap = to.gap_index().min(len);
                        if len >= MAX_BLOCKS_PER_ZONE {
                            return Err(RungError::BlockLimit);
                        }
                        self.zone_vec_mut(zone).insert(gap, new_block);
                        gap
                    }
                };
                placed = (zone, block);
            }
            DragPayload::Block { rung, from, .. } => {
                if rung != self.id() {
                    return Err(RungError::ForeignRung);
                }
                if from == to {
                    return Ok(None);
                }
                self.check_slot(from)?;
                let Some(from_block) = from.block_index() else {
                    return Ok(None);
                };
                let target_zone = if to.zone == from.zone {
                    to.zone
                } else {
                    Zone::from_kind(self.zone_vec(from.zone)[from_block].element.kind)
                        .unwrap_or(to.zone)
                };
                let moved = self.zone_vec_mut(from.zone).remove(from_block);
                let dest_len = self.blocks_len(target_zone);
                let dest_vec = self.zone_vec_mut(target_zone);
                let block = match to.block_index() {
                    Some(block) if to.zone == target_zone && block <= dest_len => {
                        dest_vec.insert(block, moved);
                        block
                    }
                    _ => {
                        let gap = to.gap_index().min(dest_len);
                        dest_vec.insert(gap, moved);
                        gap
                    }
                };
                placed = (target_zone, block);
            }
        }
        self.rebuild_rung();
        Ok(Some(SlotRef {
            zone: placed.0,
            index: 2 * placed.1 + 1,
        }))
    }

    /// Move (ou insere) um bloco entre dois rungs, mantendo a ordem canônica.
    pub fn move_element_between(
        from: &mut RungWidget,
        from_slot: SlotRef,
        to: &mut RungWidget,
        to_slot: SlotRef,
    ) -> Result<Option<SlotRef>, RungError> {
        from.check_slot(from_slot)?;
        to.check_slot(to_slot)?;
        let Some(from_block) = from_slot.block_index() else {
            return Ok(None);
        };
        let mut moved = from.zone_vec_mut(from_slot.zone).remove(from_block);
        moved.element.rung = to.id();
        let zone = Zone::from_kind(moved.element.kind).unwrap_or(to_slot.zone);
        let dest_len = to.blocks_len(zone);
        let dest_vec = to.zone_vec_mut(zone);
        let placed = match (to_slot.zone, to_slot.block_index()) {
            (to_zone, Some(block)) if to_zone == zone && block <= dest_len => {
                dest_vec.insert(block, moved);
                block
            }
            _ => {
                let gap = to_slot.gap_index().min(dest_len);
                dest_vec.insert(gap, moved);
                gap
            }
        };
        from.rebuild_rung();
        to.rebuild_rung();
        Ok(Some(SlotRef { zone, index: 2 * placed + 1 }))
    }

    /// Remove o bloco de um slot (gap é no-op). Usado pela tecla Delete.
    pub fn delete_slot(&mut self, slot: SlotRef) -> Result<(), RungError> {
        self.check_slot(slot)?;
        if let Some(block) = slot.block_index() {
            let vec = self.zone_vec_mut(slot.zone);
            if block < vec.len() {
                vec.remove(block);
                self.rebuild_rung();
            }
        }
        Ok(())
    }

    /// Um rung está completo quando tem ao menos uma condição e uma coil.
    pub fn is_complete(&self) -> bool {
        !self.conditions.is_empty() && !self.coils.is_empty()
    }

    /// Recalcula as colunas do `Rung`: blocos em colunas ímpares, `WIRE` nas pares
    /// (gaps + fio central). Nenhum `WIRE` vira `Element`.
    fn rebuild_rung(&mut self) {
        let coil_base = self.zone_start_col(Zone::Coil);
        let mut elements = Vec::with_capacity(self.conditions.len() + self.coils.len());
        for (zone_base, vec) in [
            (0u16, &mut self.conditions),
            (coil_base, &mut self.coils),
        ] {
            for (i, block) in vec.iter_mut().enumerate() {
                let el = &mut block.element;
                el.rung = self.rung.id;
                el.col = zone_base + (2 * i + 1) as u16;
                el.row = 0;
                elements.push(*el);
            }
        }
        self.rung.elements = elements;
    }
}

#[cfg(test)]
mod tests {
    use logic_core::model::{LadderElementKind as K, Operand, Rung, Tag, Value};

    use super::{DragPayload, RungError, RungWidget, SlotRef, Zone};

    fn slot(zone: Zone, index: usize) -> SlotRef {
        SlotRef { zone, index }
    }

    #[test]
    fn starts_with_three_columns_and_free_slot_before_and_after() {
        let mut widget = RungWidget::new(7);
        assert_eq!(widget.columns(), 3);
        assert_eq!(widget.center_col(), 1);
        assert!(widget.slots().all(|(_, _, el)| el.is_none()));

        // Gap antes da condição insere condição e abre novo gap antes dela.
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        assert_eq!(widget.columns(), 5);
        assert_eq!(widget.element(slot(Zone::Condition, 0)), None); // gap livre antes
        assert_eq!(widget.element(slot(Zone::Condition, 1)).unwrap().col, 1);
        assert_eq!(widget.element(slot(Zone::Condition, 2)), None); // gap livre depois
        assert_eq!(widget.rung().elements[0].col, 1);
    }

    #[test]
    fn coil_can_be_inserted_before_or_after_another_coil() {
        let mut widget = RungWidget::new(1);
        widget
            .apply_drop(
                slot(Zone::Coil, 0),
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();
        assert_eq!(widget.rung().elements.len(), 1);
        assert_eq!(widget.rung().elements[0].col, 3);
        // Existe gap livre antes (col 2) e depois (col 4) da coil.
        let coil_gaps: Vec<u16> = widget
            .slots()
            .filter(|(s, _, el)| s.zone == Zone::Coil && el.is_none())
            .map(|(_, col, _)| col)
            .collect();
        assert_eq!(coil_gaps, vec![2, 4]);

        // Insere SetBool antes da coil existente.
        widget
            .apply_drop(
                slot(Zone::Coil, 0),
                DragPayload::Palette {
                    kind: K::SetBool,
                },
            )
            .unwrap();
        let kinds: Vec<_> = widget.rung().elements.iter().map(|el| el.kind).collect();
        assert_eq!(kinds, vec![K::SetBool, K::Coil]);
        let cols: Vec<u16> = widget.rung().elements.iter().map(|el| el.col).collect();
        assert_eq!(cols, vec![3, 5]); // wire na coluna 4 entre as coils

        // Insere ResetBool depois da última coil (gap índice 2 = posição 4).
        widget
            .apply_drop(
                slot(Zone::Coil, 4),
                DragPayload::Palette {
                    kind: K::ResetBool,
                },
            )
            .unwrap();
        let kinds: Vec<_> = widget.rung().elements.iter().map(|el| el.kind).collect();
        assert_eq!(kinds, vec![K::SetBool, K::Coil, K::ResetBool]);
        let cols: Vec<u16> = widget.rung().elements.iter().map(|el| el.col).collect();
        assert_eq!(cols, vec![3, 5, 7]);
    }

    #[test]
    fn palette_drop_overwrites_existing_block_and_keeps_order() {
        let mut widget = RungWidget::new(1);
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        widget
            .apply_drop(
                slot(Zone::Coil, 0),
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();

        // Sobrescreve a condição sem adicionar novo bloco.
        widget
            .apply_drop(
                slot(Zone::Condition, 1),
                DragPayload::Palette {
                    kind: K::NormalClosed,
                },
            )
            .unwrap();
        assert_eq!(widget.conditions_len(), 1);
        assert_eq!(widget.coils_len(), 1);
        assert_eq!(widget.rung().elements[0].kind, K::NormalClosed);

        // Sobrescreve a coil.
        widget
            .apply_drop(
                slot(Zone::Coil, 1),
                DragPayload::Palette {
                    kind: K::SetBool,
                },
            )
            .unwrap();
        assert_eq!(widget.coils_len(), 1);
        assert_eq!(widget.rung().elements[1].kind, K::SetBool);
    }

    #[test]
    fn delete_slot_removes_only_blocks() {
        let mut widget = RungWidget::new(1);
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        widget
            .apply_drop(
                slot(Zone::Condition, 2),
                DragPayload::Palette { kind: K::Equal },
            )
            .unwrap();
        widget
            .apply_drop(
                slot(Zone::Coil, 0),
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();

        // Gap é no-op.
        widget.delete_slot(slot(Zone::Condition, 0)).unwrap();
        assert_eq!(widget.conditions_len(), 2);

        widget.delete_slot(slot(Zone::Condition, 1)).unwrap();
        let kinds: Vec<_> = widget.rung().elements.iter().map(|el| el.kind).collect();
        assert_eq!(kinds, vec![K::Equal, K::Coil]);
        assert_eq!(widget.rung().elements[0].col, 1);
        assert_eq!(widget.rung().elements[1].col, 5);
    }

    #[test]
    fn palette_is_unrestricted_but_order_is_canonical() {
        let mut widget = RungWidget::new(1);
        // Solta uma coil no gap mais à esquerda: continua depois das condições.
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();
        assert_eq!(widget.rung().elements[0].kind, K::Coil);

        // Solta uma condição no gap mais à direita: passa à frente da coil.
        widget
            .apply_drop(
                slot(Zone::Coil, 2),
                DragPayload::Palette { kind: K::Equal },
            )
            .unwrap();
        let kinds: Vec<_> = widget.rung().elements.iter().map(|el| el.kind).collect();
        assert_eq!(kinds, vec![K::Equal, K::Coil]);
        assert_eq!(widget.center_col(), 3);
        assert_eq!(widget.zone_start_col(Zone::Coil), 4);
    }

    #[test]
    fn reorder_inside_zone_and_move_between_rungs() {
        let mut widget = RungWidget::new(1);
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        widget
            .apply_drop(
                slot(Zone::Condition, 2),
                DragPayload::Palette { kind: K::Equal },
            )
            .unwrap();
        assert_eq!(widget.rung().elements[0].kind, K::NormalOpen);
        assert_eq!(widget.rung().elements[1].kind, K::Equal);

        // Arrasta a segunda condição para antes da primeira.
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Block {
                    rung: 1,
                    from: slot(Zone::Condition, 3),
                    kind: K::Equal,
                },
            )
            .unwrap();
        assert_eq!(widget.rung().elements[0].kind, K::Equal);
        assert_eq!(widget.rung().elements[1].kind, K::NormalOpen);

        let mut other = RungWidget::new(2);
        RungWidget::move_element_between(
            &mut widget,
            slot(Zone::Condition, 1),
            &mut other,
            slot(Zone::Coil, 0),
        )
        .unwrap();
        assert_eq!(other.rung().elements[0].kind, K::Equal);
        assert_eq!(other.rung().elements[0].rung, 2);
        assert_eq!(widget.rung().elements.len(), 1);
    }

    #[test]
    fn element_comment_follows_block_and_is_not_domain_data() {
        let mut widget = RungWidget::new(0);
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            )
            .unwrap();
        let block = slot(Zone::Condition, 1);
        assert_eq!(widget.element_comment(block), Some(""));
        widget.set_element_comment(block, "botão de partida");
        assert_eq!(widget.element_comment(block), Some("botão de partida"));
        assert_eq!(widget.rung().elements.len(), 1); // comentário não entra no domínio

        // Sobrescrever o item limpa o comentário.
        widget
            .apply_drop(
                block,
                DragPayload::Palette {
                    kind: K::NormalClosed,
                },
            )
            .unwrap();
        assert_eq!(widget.element_comment(block), Some(""));

        // Mover para outro rung leva o comentário junto.
        widget.set_element_comment(block, "segurança");
        let mut other = RungWidget::new(1);
        RungWidget::move_element_between(
            &mut widget,
            block,
            &mut other,
            slot(Zone::Condition, 0),
        )
        .unwrap();
        assert_eq!(widget.element_comment(block), None);
        assert_eq!(
            other.element_comment(slot(Zone::Condition, 1)),
            Some("segurança")
        );
    }

    #[test]
    fn change_element_kind_preserves_compatible_configuration() {
        let tags = [
            Tag::new(0, "botao", Value::Bool(false)),
            Tag::new(1, "contador", Value::Int(0)),
        ];
        let mut widget = RungWidget::new(1);

        // Bobina -> Set -> Reset mantendo tag Bool e comentário.
        widget
            .apply_drop(
                slot(Zone::Coil, 0),
                DragPayload::Palette { kind: K::Coil },
            )
            .unwrap();
        let coil = slot(Zone::Coil, 1);
        widget.set_element_operand(coil, Some(Operand::Tag(0)));
        widget.set_element_comment(coil, "motor");
        assert_eq!(widget.change_element_kind(coil, K::SetBool, &tags), Some(coil));
        let el = widget.element(coil).unwrap();
        assert_eq!(el.kind, K::SetBool);
        assert_eq!(el.operand, Some(Operand::Tag(0)));
        assert_eq!(widget.element_comment(coil), Some("motor"));
        assert_eq!(widget.change_element_kind(coil, K::ResetBool, &tags), Some(coil));
        assert_eq!(widget.element(coil).unwrap().kind, K::ResetBool);

        // Contato NA -> NF -> Equal -> NotEqual -> NA preserva o que é compatível.
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette { kind: K::NormalOpen },
            )
            .unwrap();
        let cond = slot(Zone::Condition, 1);
        widget.set_element_operand(cond, Some(Operand::Tag(0)));
        widget.set_element_comment(cond, "partida");
        assert_eq!(
            widget.change_element_kind(cond, K::NormalClosed, &tags),
            Some(cond)
        );
        assert_eq!(widget.element(cond).unwrap().kind, K::NormalClosed);
        assert_eq!(widget.element(cond).unwrap().operand, Some(Operand::Tag(0)));

        assert_eq!(widget.change_element_kind(cond, K::Equal, &tags), Some(cond));
        let el = widget.element(cond).unwrap();
        assert_eq!(el.kind, K::Equal);
        assert_eq!(el.operand, Some(Operand::Tag(0)));
        assert_eq!(el.rhs, None);

        widget.set_element_rhs(cond, Some(Operand::Literal(Value::Bool(true))));
        assert_eq!(widget.change_element_kind(cond, K::NotEqual, &tags), Some(cond));
        let el = widget.element(cond).unwrap();
        assert_eq!(el.kind, K::NotEqual);
        assert_eq!(el.operand, Some(Operand::Tag(0)));
        assert_eq!(el.rhs, Some(Operand::Literal(Value::Bool(true))));
        assert_eq!(widget.element_comment(cond), Some("partida"));

        // Literais não são aceitos em contatos: ao virar NA, operandos são limpos.
        widget.set_element_operand(cond, Some(Operand::Literal(Value::Int(10))));
        widget.set_element_rhs(cond, Some(Operand::Literal(Value::Int(5))));
        assert_eq!(
            widget.change_element_kind(cond, K::NormalOpen, &tags),
            Some(cond)
        );
        let el = widget.element(cond).unwrap();
        assert_eq!(el.operand, None);
        assert_eq!(el.rhs, None);
        assert_eq!(widget.element_comment(cond), Some("partida"));

        // Trocar para comparação preserva tag Int (qualquer tipo em Equal/NotEqual).
        widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette { kind: K::Equal },
            )
            .unwrap();
        let cmp = slot(Zone::Condition, 1);
        widget.set_element_operand(cmp, Some(Operand::Tag(1)));
        assert_eq!(
            widget.change_element_kind(cmp, K::NotEqual, &tags),
            Some(cmp)
        );
        assert_eq!(widget.element(cmp).unwrap().operand, Some(Operand::Tag(1)));

        // Mudar de zona move o bloco e devolve o novo slot, preservando dados.
        widget.set_element_operand(coil, Some(Operand::Tag(0)));
        let moved = widget.change_element_kind(coil, K::NormalOpen, &tags).unwrap();
        assert_eq!(moved.zone, Zone::Condition);
        assert_eq!(widget.element(moved).unwrap().kind, K::NormalOpen);
        assert_eq!(widget.element(moved).unwrap().operand, Some(Operand::Tag(0)));
        assert_eq!(widget.element_comment(moved), Some("motor"));
        assert_eq!(widget.coils_len(), 0);
        assert_eq!(widget.rung().elements.len(), widget.conditions_len());
    }

    #[test]
    fn function_item_is_accepted_as_condition_block() {
        let mut widget = RungWidget::new(1);
        let placed = widget
            .apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Palette {
                    kind: K::Function,
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(placed, slot(Zone::Condition, 1));
        assert_eq!(widget.conditions_len(), 1);
        assert_eq!(widget.rung().elements[0].kind, K::Function);
        assert_eq!(widget.rung().elements[0].operand, None);

        // Também pode ser trocado por outro tipo e removido como qualquer bloco.
        let changed = widget
            .change_element_kind(placed, K::NormalOpen, &[])
            .unwrap();
        assert_eq!(widget.element(changed).unwrap().kind, K::NormalOpen);
        widget.delete_slot(changed).unwrap();
        assert!(widget.rung().elements.is_empty());
    }

    #[test]
    fn rung_drag_payload_is_not_a_block() {
        let mut widget = RungWidget::new(1);
        assert_eq!(
            widget.apply_drop(
                slot(Zone::Condition, 0),
                DragPayload::Rung { from: 0 },
            ),
            Err(RungError::NotABlock)
        );
    }

    #[test]
    fn from_rung_roundtrip_restores_canonical_order() {
        let rung = Rung {
            id: 3,
            elements: vec![
                logic_core::model::Element::new(K::Coil, 3, 0, 0, Some(Operand::Tag(2))),
                logic_core::model::Element::new(K::Equal, 3, 2, 0, Some(Operand::Tag(1)))
                    .with_rhs(Operand::Literal(Value::Bool(false))),
            ],
        };
        let mut widget = RungWidget::from_rung(rung);
        assert_eq!(widget.rung().elements[0].kind, K::Equal);
        assert_eq!(widget.rung().elements[1].kind, K::Coil);
        assert_eq!(
            RungWidget::from_rung(widget.to_rung()).to_rung(),
            widget.to_rung()
        );
        assert_eq!(
            widget.apply_drop(
                slot(Zone::Condition, 9),
                DragPayload::Palette {
                    kind: K::NormalOpen,
                },
            ),
            Err(RungError::OutOfRange)
        );
    }
}
