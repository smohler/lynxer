//! `lynxer mock --with plates=..,quadrants=..`: which labware the stamp
//! template works and how a 96-channel head writes its four quadrant
//! passes on a 384-well plate. Plain data.

/// The labware at the two ends of a stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    /// 384-well plates, source and destination.
    Plates384,
    /// A single-well reservoir into a 384-well plate.
    Reservoir384,
}

impl Ends {
    pub const ALL: [Ends; 2] = [Ends::Plates384, Ends::Reservoir384];

    pub fn as_str(&self) -> &'static str {
        match self {
            Ends::Plates384 => "384",
            Ends::Reservoir384 => "reservoir-to-384",
        }
    }
}

/// How the four quadrant passes are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Written {
    /// Four tip cycles in a row, offsets as numbers.
    Sequence,
    /// One tip cycle in a loop whose Ifs assign the offset variables.
    Looped,
    /// That loop in the caller, around a Run Sub that pipettes.
    Sub,
}

impl Written {
    pub const ALL: [Written; 3] = [Written::Sequence, Written::Looped, Written::Sub];

    pub fn as_str(&self) -> &'static str {
        match self {
            Written::Sequence => "one-after-other",
            Written::Looped => "looped",
            Written::Sub => "loop-around-sub",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub ends: Ends,
    pub written: Written,
}

/// Row and column a quadrant steps a 96-channel head by, in the order the
/// passes run (a fleet quadrant counter, 1..4).
pub const QUADRANTS: [(u8, u8); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];

/// Where one tip cycle lands on a 384-well plate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    /// Every well at once: no offset (384SV).
    Whole,
    /// Quadrant `n` of `QUADRANTS`, offsets as numbers, its own tipbox.
    Quadrant(usize),
    /// Whichever quadrant the loop's variables say.
    Stepped,
}

/// The labware instances one stamp works, by role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deck {
    pub source: String,
    pub dest: String,
    /// One tipbox per tip cycle: four for a 96-channel head, else one.
    pub boxes: Vec<String>,
    /// Whether the source is a 384-well plate (a reservoir takes no offset).
    pub wide_source: bool,
}

/// The variables a quadrant loop steps: its counter, the offsets its Ifs
/// assign, and the tipbox each pass loads from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counters {
    pub quadrant: String,
    pub row: String,
    pub column: String,
    pub tips: String,
}
