//! Pictogramas 24x24 do ladder (`.` vazio, `#` preenchido).
//!
//! # Contrato de alinhamento
//!
//! Um único lugar define onde fica a linha do rung:
//! - `SIZE = 24` células por lado;
//! - `RAIL_ROWS = [11]` é a linha de 1 pixel do fio horizontal;
//! - `MIN_STUB = 4`: nessa linha, as 4 primeiras e as 4 últimas colunas são
//!   sempre `#`, encostando nas bordas da célula.
//! - o corpo do símbolo é quadrado (12x12, linhas/colunas 6..17), deixando
//!   espaço acima/abaixo dentro da célula 24x24 para comentário e texto da tag.
//!
//! Assim qualquer sequência de células (símbolo ou `WIRE`) desenha uma linha
//! contínua, sem vãos e sem ajuste manual. Os textos (nome da tag, endereço e
//! comentário) são independentes do pictograma e alinhados à mesma coluna.
//!
//! Para criar um símbolo novo: copie um existente, mantenha os stubs do rail
//! ligados ao corpo e rode `cargo test` — `validate` aponta a linha/coluna
//! exata de qualquer desalinhamento, e `assert_aligned!` barra erros de
//! alinhamento já na compilação.

use std::fmt;

use eframe::egui::{Align2, Color32, FontId, Pos2, Rect, Ui, pos2};
use logic_core::model::{Element, LadderElementKind, Rung};

pub const SIZE: usize = 24;
pub const RAIL_ROWS: [usize; 1] = [11];
pub const MIN_STUB: usize = 4;

pub type Symbol = [&'static str; SIZE];

pub const WIRE: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "########################",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const NORMAL_OPEN: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "#######..........#######",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const NORMAL_CLOSED: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "......#..........#......",
    "......#.........##......",
    "......#........#.#......",
    "......#.......#..#......",
    "......#......#...#......",
    "#######.....#....#######",
    "......#....#.....#......",
    "......#...#......#......",
    "......#..#.......#......",
    "......#.#........#......",
    "......##.........#......",
    "......#..........#......",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const COIL: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........#......#........",
    "........#......#........",
    ".......#........#.......",
    ".......#........#.......",
    "......#..........#......",
    "#######..........#######",
    "......#..........#......",
    "......#..........#......",
    ".......#........#.......",
    ".......#........#.......",
    "........#......#........",
    "........#......#........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const SET: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........#......#........",
    "........#......#........",
    ".......#........#.......",
    ".......#...###..#.......",
    "......#...#......#......",
    "#######....##....#######",
    "......#......#...#......",
    "......#...###....#......",
    ".......#........#.......",
    ".......#........#.......",
    "........#......#........",
    "........#......#........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const RESET: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........#......#........",
    "........#......#........",
    ".......#........#.......",
    ".......#..###...#.......",
    "......#...#..#...#......",
    "#######...###....#######",
    "......#...#.#....#......",
    "......#...#..#...#......",
    ".......#........#.......",
    ".......#........#.......",
    "........#......#........",
    "........#......#........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const EQUAL: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "......############......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..######..#......",
    "#######..........#######",
    "......#..........#......",
    "......#..######..#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......############......",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];
pub const NOT_EQUAL: Symbol = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "......############......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..#.##.#..#......",
    "#######...#..#...#######",
    "......#..#.##.#..#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......#..........#......",
    "......############......",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];


/// Trilho esquerdo da rung (`|-`) — início da rung como objeto.
pub const START_RUNG: Symbol = [
    "........................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "########################",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "........................",
];

/// Trilho direito da rung (`-|`) — fim da rung como objeto.
pub const END_RUNG: Symbol = [
    "........................",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    "########################",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    ".......................#",
    "........................",
];

/// Placeholder de nova rung (`|-*`): trilho esquerdo + fio + `*` de criação.
pub const NEW_RUNG: Symbol = [
    "........................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#...........#.#.#.......",
    "#............###........",
    "#...........#####.......",
    "#............###........",
    "#...........#.#.#.......",
    "########################",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "#.......................",
    "........................",
];


pub const ALL: [&Symbol; 11] = [
    &WIRE,
    &NORMAL_OPEN,
    &NORMAL_CLOSED,
    &COIL,
    &SET,
    &RESET,
    &EQUAL,
    &NOT_EQUAL,
    &START_RUNG,
    &END_RUNG,
    &NEW_RUNG,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolError {
    WrongRowLength { row: usize, len: usize },
    InvalidChar { row: usize, col: usize },
    RailGap { row: usize, side: &'static str },
}

impl fmt::Display for SymbolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongRowLength { row, len } => {
                write!(f, "linha {row} tem {len} colunas, esperava {SIZE}")
            }
            Self::InvalidChar { row, col } => {
                write!(f, "linha {row}, coluna {col}: use apenas '.' ou '#'")
            }
            Self::RailGap { row, side } => {
                write!(
                    f,
                    "linha {row} do rail: falta '#' nas {MIN_STUB} colunas da {side} (borda da célula)"
                )
            }
        }
    }
}

/// Valida o contrato de alinhamento com mensagem legível.
pub fn validate(symbol: &Symbol) -> Result<(), SymbolError> {
    for (row, line) in symbol.iter().enumerate() {
        if line.len() != SIZE {
            return Err(SymbolError::WrongRowLength { row, len: line.len() });
        }
        for (col, byte) in line.bytes().enumerate() {
            if byte != b'.' && byte != b'#' {
                return Err(SymbolError::InvalidChar { row, col });
            }
        }
    }
    for &row in &RAIL_ROWS {
        let line = symbol[row].as_bytes();
        if line[..MIN_STUB].iter().any(|&b| b != b'#') {
            return Err(SymbolError::RailGap { row, side: "esquerda" });
        }
        if line[SIZE - MIN_STUB..].iter().any(|&b| b != b'#') {
            return Err(SymbolError::RailGap { row, side: "direita" });
        }
    }
    Ok(())
}

/// Versão `const` para checar alinhamento em tempo de compilação.
pub const fn is_aligned(symbol: &Symbol) -> bool {
    let mut row = 0;
    while row < SIZE {
        let line = symbol[row].as_bytes();
        if line.len() != SIZE {
            return false;
        }
        let mut col = 0;
        while col < SIZE {
            if line[col] != b'.' && line[col] != b'#' {
                return false;
            }
            col += 1;
        }
        row += 1;
    }
    let mut i = 0;
    while i < RAIL_ROWS.len() {
        let line = symbol[RAIL_ROWS[i]].as_bytes();
        let mut c = 0;
        while c < MIN_STUB {
            if line[c] != b'#' || line[SIZE - 1 - c] != b'#' {
                return false;
            }
            c += 1;
        }
        i += 1;
    }
    true
}

macro_rules! assert_aligned {
    ($($name:ident),+ $(,)?) => {
        const _: () = {
            $(assert!(is_aligned(&$name), concat!("símbolo desalinhado: ", stringify!($name)));)+
        };
    };
}

assert_aligned!(WIRE, NORMAL_OPEN, NORMAL_CLOSED, COIL, SET, RESET, EQUAL, NOT_EQUAL, START_RUNG, END_RUNG, NEW_RUNG);

pub fn symbol_for(kind: LadderElementKind) -> &'static Symbol {
    match kind {
        LadderElementKind::NormalOpen => &NORMAL_OPEN,
        LadderElementKind::NormalClosed => &NORMAL_CLOSED,
        LadderElementKind::Coil => &COIL,
        LadderElementKind::SetBool => &SET,
        LadderElementKind::ResetBool => &RESET,
        LadderElementKind::Equal => &EQUAL,
        LadderElementKind::NotEqual => &NOT_EQUAL,
    }
}

pub const fn cell_size(scale: f32) -> f32 {
    SIZE as f32 * scale
}

/// Desenha uma célula 24x24. Cada sequência horizontal de `#` vira um único
/// retângulo: menos chamadas de desenho e nenhuma costura entre pixels.
pub fn paint_cell(ui: &Ui, symbol: &Symbol, origin: Pos2, scale: f32, color: Color32) {
    let painter = ui.painter();
    for (y, line) in symbol.iter().enumerate() {
        let bytes = line.as_bytes();
        let mut x = 0;
        while x < SIZE {
            if bytes[x] != b'#' {
                x += 1;
                continue;
            }
            let start = x;
            while x < SIZE && bytes[x] == b'#' {
                x += 1;
            }
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(origin.x + start as f32 * scale, origin.y + y as f32 * scale),
                    pos2(origin.x + x as f32 * scale, origin.y + (y + 1) as f32 * scale),
                ),
                0.0,
                color,
            );
        }
    }
}

/// Quantas células precedem a coluna `0` do modelo (`START_RUNG`).
pub const ELEMENT_OFFSET: u16 = 1;

fn last_element_col(rung: &Rung) -> u16 {
    rung.elements.iter().map(|el| el.col).max().unwrap_or(0)
}

/// Desenha o rung completo: `|-` + elementos/fio + `-|`.
/// Como todos os símbolos compartilham `RAIL_ROWS` e `MIN_STUB`, o resultado é
/// sempre uma linha contínua entre os dois trilhos verticais.
pub fn paint_rung(ui: &Ui, rung: &Rung, origin: Pos2, scale: f32, color: Color32) {
    let cell = cell_size(scale);
    let last_col = last_element_col(rung);
    paint_cell(ui, &START_RUNG, origin, scale, color);
    for col in 0..=last_col {
        let symbol = rung
            .elements
            .iter()
            .find(|el| el.col == col)
            .map(|el| symbol_for(el.kind))
            .unwrap_or(&WIRE);
        paint_cell(
            ui,
            symbol,
            pos2(origin.x + (col as f32 + ELEMENT_OFFSET as f32) * cell, origin.y),
            scale,
            color,
        );
    }
    paint_cell(
        ui,
        &END_RUNG,
        pos2(origin.x + (last_col as f32 + ELEMENT_OFFSET as f32 + 1.0) * cell, origin.y),
        scale,
        color,
    );
}

/// Largura total de um rung (incluindo `START_RUNG` e `END_RUNG`).
pub fn rung_width(rung: &Rung, scale: f32) -> f32 {
    (last_element_col(rung) as f32 + 3.0) * cell_size(scale)
}

/// Placeholder de nova rung: `|-*` + duas células de fio + `-|`.
pub const NEW_RUNG_CELLS: u16 = 3;

pub fn new_rung_width(scale: f32) -> f32 {
    (NEW_RUNG_CELLS as f32 + 2.0) * cell_size(scale)
}

pub fn paint_new_rung(ui: &Ui, origin: Pos2, scale: f32, color: Color32) {
    let cell = cell_size(scale);
    paint_cell(ui, &NEW_RUNG, origin, scale, color);
    for col in 1..NEW_RUNG_CELLS {
        paint_cell(
            ui,
            &WIRE,
            pos2(origin.x + col as f32 * cell, origin.y),
            scale,
            color,
        );
    }
    paint_cell(
        ui,
        &END_RUNG,
        pos2(origin.x + NEW_RUNG_CELLS as f32 * cell, origin.y),
        scale,
        color,
    );
}

pub fn rung_height(scale: f32) -> f32 {
    cell_size(scale)
}

/// Faixa acima do desenho para o comentário do rung e faixa abaixo para
/// nome/endereço da tag.
pub const COMMENT_BAND: f32 = 20.0;
pub const LABEL_BAND: f32 = 34.0;

pub fn annotated_rung_height(scale: f32) -> f32 {
    COMMENT_BAND + rung_height(scale) + LABEL_BAND
}

/// Desenha o rung com comentário acima e, abaixo de cada elemento, o nome da
/// tag e o endereço (`#id`), centralizados na mesma coluna do símbolo.
/// O texto usa fonte normal, independente da escala do pictograma.
pub fn paint_annotated_rung<F>(
    ui: &Ui,
    rung: &Rung,
    origin: Pos2,
    scale: f32,
    color: Color32,
    label: F,
) where
    F: Fn(&Element) -> (String, String),
{
    let cell = cell_size(scale);
    let symbol_origin = pos2(origin.x, origin.y + COMMENT_BAND);
    paint_rung(ui, rung, symbol_origin, scale, color);

    let painter = ui.painter();
    let text_color = ui.visuals().strong_text_color();
    let addr_color = ui.visuals().weak_text_color();
    let label_y = symbol_origin.y + cell + 2.0;
    for el in &rung.elements {
        let cx = origin.x + (el.col as f32 + ELEMENT_OFFSET as f32 + 0.5) * cell;
        let (name, address) = label(el);
        painter.text(
            pos2(cx, label_y),
            Align2::CENTER_TOP,
            name,
            FontId::proportional(12.0),
            text_color,
        );
        if !address.is_empty() {
            painter.text(
                pos2(cx, label_y + 15.0),
                Align2::CENTER_TOP,
                address,
                FontId::proportional(10.0),
                addr_color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ALL, SIZE, SymbolError, validate};

    #[test]
    fn all_symbols_share_the_same_rail() {
        for symbol in ALL {
            assert_eq!(validate(symbol), Ok(()));
        }
    }

    #[test]
    fn misaligned_symbol_is_reported() {
        let mut broken = *ALL[1]; // NORMAL_OPEN
        broken[11] = "....##............##....";
        assert_eq!(
            validate(&broken),
            Err(SymbolError::RailGap { row: 11, side: "esquerda" })
        );
        let mut short = *ALL[0];
        short[3] = "###";
        assert_eq!(
            validate(&short),
            Err(SymbolError::WrongRowLength { row: 3, len: 3 })
        );
        assert_eq!(ALL.iter().all(|s| s.len() == SIZE), true);
    }
}
