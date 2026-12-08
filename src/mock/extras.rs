//! Opt-in draws `just mm4` turns on, from a side stream seeded off a clone
//! of the instrument's rng so a seed's other values do not shift. Pins win.
//! - `--with anything`: an instrument may also draw a dual deck and any mix
//!   of the fleet's integration devices, which plain sampling never does,
//!   and its stamps may work 384-well plates (quadrant passes on a
//!   96-channel head), so a shuffled fleet meets the 384SV head exchanges.
//! - `--with references`: steps take some values from variables, named the
//!   way this workspace's programmer happens to name them.
use crate::mock::dims::With;
use crate::model::mock::{Dimensions, Layout, Style};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// LM1800 is one dual deck in seven fleet instruments; integrations are
/// rarer one by one, so each device gets its own chance.
const DUAL: f64 = 0.3;
const DEVICE: f64 = 0.25;
const DEVICES: [(&str, &str); 3] = [
    ("liconic", "LiCONiC"),
    ("lunatic", "Lunatic"),
    ("bioshake", "BioShake"),
];

pub fn apply<R: Rng + Clone>(rng: &R, dims: &mut Dimensions, with: &With) {
    let mut side = StdRng::seed_from_u64(rng.clone().gen::<u64>() ^ 0xA11_7000);
    if with.flag("anything") {
        draw(&mut side, dims, |f| with.flag(f));
        // Drawn last, so the draws above stay what they were per seed.
        let free = with.value("plates").is_none() && with.value("quadrants").is_none();
        crate::mock::stamp::draw(&mut side, dims, free);
    }
    if with.flag("references") {
        dims.references = true;
        dims.style = [Style::Tidy, Style::Cowboy, Style::Mixed][side.gen_range(0..3)];
    }
}

fn draw(side: &mut StdRng, dims: &mut Dimensions, pinned: impl Fn(&str) -> bool) {
    if !pinned("dual-worktable") && side.gen_bool(DUAL) {
        dims.layout = Layout::Dual;
    }
    for (flag, device) in DEVICES {
        let draw = side.gen_bool(DEVICE);
        if !pinned(flag) && draw && !dims.devices.iter().any(|d| d == device) {
            dims.devices.push(device.to_string());
        }
    }
}
