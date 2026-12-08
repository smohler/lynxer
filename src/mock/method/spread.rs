//! `--with varied-channels`: about a quarter of a VVP96 workspace's methods give
//! their channels different volumes. Every liquid step of such a method
//! spreads the method's one volume the same way, so no channel dispenses
//! more than it took.
use super::steps::Filler;
use crate::model::method::ParameterItem;
use crate::model::mock::Head;
use crate::model::spread::Spread;
use rand::Rng;

impl<R: Rng> Filler<'_, R> {
    /// Draw this method's spread. Nothing is drawn without the flag, so
    /// seeds generated without it stay as they were.
    pub(super) fn draw_spread(&mut self, varied: bool) {
        if !varied || self.ctx.head != Head::Vvp96 || !self.rng.gen_ratio(1, 4) {
            return;
        }
        self.spread = Some(match self.rng.gen_range(0..3) {
            0 => Spread::Columns,
            1 => Spread::Rows,
            _ => Spread::Channel(self.rng.gen_range(0..96)),
        });
    }
}

/// Rewrite every `<ch>.volume` of a step to the channel's share of `volume`.
pub(super) fn apply(items: &mut [ParameterItem], spread: Spread, volume: u32) {
    for item in items.iter_mut() {
        let name = item.simple[0].value.clone();
        let Some(channel) = name.strip_suffix(".volume").and_then(position) else {
            continue;
        };
        item.simple[1].value = share(spread, channel, volume).to_string();
    }
}

/// `C07` -> (row 2, column 6).
fn position(label: &str) -> Option<(u32, u32)> {
    let row = u32::from(*label.as_bytes().first()?).checked_sub(u32::from(b'A'))?;
    let column: u32 = label.get(1..)?.parse().ok()?;
    (row < 8 && (1..=12).contains(&column)).then(|| (row, column - 1))
}

/// At least 1 uL everywhere; `volume` is 2 or more, so some channel differs.
fn share(spread: Spread, (row, column): (u32, u32), volume: u32) -> u32 {
    let part = match spread {
        Spread::Columns => volume * (12 - column) / 12,
        Spread::Rows => volume * (8 - row) / 8,
        Spread::Channel(n) if u32::from(n) == row * 12 + column => volume / 2,
        Spread::Channel(_) => volume,
    };
    part.max(1)
}
