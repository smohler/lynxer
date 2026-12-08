//! Method shapes seen in the fleet, as ordered operations the step filler
//! turns into catalog commands for the instrument's head.
use crate::mock::errors::MockError;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Transfer,
    Stamp,
    SerialDilution,
    TipLoadTest,
    /// Composed per method from blocks that run in MM4 (see `blocks::compose`).
    Workflow,
}

impl Template {
    pub const ALL: [Template; 5] = [
        Template::Transfer,
        Template::Stamp,
        Template::SerialDilution,
        Template::TipLoadTest,
        Template::Workflow,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Template::Transfer => "transfer",
            Template::Stamp => "stamp",
            Template::SerialDilution => "serial-dilution",
            Template::TipLoadTest => "tip-load-test",
            Template::Workflow => "workflow",
        }
    }

    /// `Serial Dilution`, as a method name starts.
    pub fn title(&self) -> String {
        let word = |w: &str| {
            let mut c = w.chars();
            let first = c.next().map(|f| f.to_uppercase().collect::<String>());
            first.unwrap_or_default() + c.as_str()
        };
        let words: Vec<String> = self.as_str().split('-').map(word).collect();
        words.join(" ")
    }

    pub fn parse(s: &str) -> Result<Template, MockError> {
        Template::ALL
            .into_iter()
            .find(|t| t.as_str() == s)
            .ok_or_else(|| MockError::BadWith(format!("template={s}")))
    }

    /// The main method's operations. `LoadTool`/`UnloadTool` are dropped for
    /// VVP heads, which have no tool commands.
    pub fn ops(&self, branches: bool) -> Vec<Op> {
        use Op::*;
        let mut ops = self.plain();
        // `--with branches`: both arms of the shape's If do work.
        match (branches, self) {
            (true, Template::Transfer) => {
                let end = ops.iter().position(|op| *op == EndIf).expect("an End If");
                ops.splice(end..end, [Else, Aspirate, Dispense]);
            }
            (true, Template::SerialDilution) => {
                let arm = ops.iter().position(|op| *op == IfVar).expect("an If") + 1;
                ops.splice(arm..=arm, [LoadTips, Mix, EjectTips]);
            }
            _ => {}
        }
        ops
    }

    fn plain(&self) -> Vec<Op> {
        use Op::*;
        match self {
            Template::Workflow => vec![
                Comment, LoadTool, LoadTips, Aspirate, Dispense, EjectTips, UnloadTool,
            ],
            Template::Transfer => vec![
                Comment, Storage, LoadTool, LoadTips, IfVar, Mix, EndIf, Aspirate, Dispense,
                EjectTips, SetTipNone, UnloadTool,
            ],
            Template::Stamp => vec![
                Comment,
                Storage,
                LoadTool,
                LoadTips,
                LoopBegin,
                Aspirate,
                Dispense,
                LoopEnd,
                EjectTips,
                UnloadTool,
                RunScript("StampReport"),
            ],
            Template::SerialDilution => vec![
                Comment, Storage, LoadTool, LoadTips, Aspirate, Dispense, Mix, Aspirate, Dispense,
                Mix, Aspirate, Dispense, Mix, EjectTips, IfVar, Comment, Else, Comment, EndIf,
                SetTipNone, UnloadTool,
            ],
            Template::TipLoadTest => vec![
                Comment, LoadTool, LoopBegin, LoadTips, Wait, EjectTips, LoopEnd, SetTipNone,
                UnloadTool,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// A LiCONiC storage move, only on instruments that have one.
    Storage,
    Comment,
    Section,
    LoadTool,
    UnloadTool,
    SetTip,
    SetTipNone,
    LoadTips,
    Aspirate,
    Dispense,
    Mix,
    EjectTips,
    IfVar,
    Else,
    EndIf,
    LoopBegin,
    LoopEnd,
    Wait,
    /// Head move over a placed plate.
    MoveToPlate,
    /// Aspirate, dispense, mix at plate `n` of the current tip cycle.
    Asp(u8),
    Disp(u8),
    MixAt(u8),
    RunScript(&'static str),
}

/// One element of a composed method: an operation the step filler runs, or a
/// block of tour-form lines rendered with the method's plates and locations.
#[derive(Debug, Clone, Copy)]
pub enum Piece {
    Op(Op),
    Lines(&'static [super::tour::Line]),
}

/// Load tips, a transfer pattern between distinct plates, eject.
pub(super) fn tip_cycle(rng: &mut impl Rng) -> Vec<Op> {
    use Op::*;
    let mut ops = vec![LoadTips];
    ops.extend(match rng.gen_range(0..4) {
        // one-to-one
        0 => vec![Asp(0), Disp(1)],
        // pool: two sources into one destination
        1 => vec![Asp(0), Disp(2), Asp(1), Disp(2), MixAt(2)],
        // chain: A -> B -> C -> D, mixing as it goes
        2 => vec![
            Asp(0),
            Disp(1),
            MixAt(1),
            Asp(1),
            Disp(2),
            MixAt(2),
            Asp(2),
            Disp(3),
            MixAt(3),
        ],
        // distribute: one source to three destinations
        _ => vec![Asp(0), Disp(1), Asp(0), Disp(2), Asp(0), Disp(3)],
    });
    ops.push(EjectTips);
    ops
}
