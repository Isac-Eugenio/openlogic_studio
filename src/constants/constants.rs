pub const SIZE: usize = 24;
pub const RAIL_ROWS: [usize; 1] = [11];
pub const MIN_STUB: usize = 4;
pub const ELEMENT_OFFSET: u16 = 1;
pub const NEW_RUNG_CELLS: u16 = 3;
pub const COMMENT_BAND: f32 = 20.0;
pub const LABEL_BAND: f32 = 34.0;

pub type Symbol = [&'static str; SIZE];

pub struct Constants;

impl Constants {
    pub const SIZE: usize = SIZE;
    pub const RAIL_ROWS: [usize; 1] = RAIL_ROWS;
    pub const MIN_STUB: usize = MIN_STUB;
    pub const ELEMENT_OFFSET: u16 = 1;
    pub const NEW_RUNG_CELLS: u16 = 3;
    pub const COMMENT_BAND: f32 = 20.0;
    pub const LABEL_BAND: f32 = 34.0;
}
