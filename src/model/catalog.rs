//! Command catalog types: the MethodManager constants every instrument
//! shares. The values are the generated statics in `crate::mock::catalog`.

/// A device identity (`Logic`, `Lynx`, `LiCONiC`, ...): Id and ClassId are
/// identical on every instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceDef {
    pub name: &'static str,
    pub id: &'static str,
    pub class_id: &'static str,
    pub class_name: &'static str,
    pub device_type: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// `CommandName` as written in methods, e.g. `Aspirate(VVP96)`.
    pub name: &'static str,
    /// `CommandId`, constant per name across the fleet.
    pub id: &'static str,
    /// Name of the device the step addresses (`Logic`, `Lynx`, `LiCONiC`, ...).
    pub device: &'static str,
    /// Steps seen across all fixture methods.
    pub uses: usize,
    /// Channel labels that `{ch}` parameter templates expand over.
    pub channels: Channels,
    pub params: &'static [Param],
}

/// Channel labels in expansion order. A grid is column-major:
/// `Grid("A01", "H12")` is A01, B01, ..., H01, A02, ..., H12.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channels {
    None,
    Grid(&'static str, &'static str),
    List(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Param {
    /// Parameter key; may contain `{ch}` for a per-channel template.
    pub name: &'static str,
    /// .NET type as written, e.g. `System.String, mscorlib`; `Null` for `<Null />`.
    pub ty: &'static str,
    /// Most frequent value in the fleet.
    pub default: Option<&'static str>,
    /// What the value names on its instrument when it names anything:
    /// `location`, `labware-instance`, `labware-name`, `labware-id`,
    /// `tiptype`, `scheme`, `pressure`, `motion`, `axis-speed`,
    /// `gripper-speed`, `variable`, or `vid` (the step's own CommandId).
    pub reference: Option<&'static str>,
}

/// Column-major labels from `first` to `last`, e.g. `grid("A01", "H12")`.
pub fn grid(first: &str, last: &str) -> Vec<String> {
    let bounds = |s: &str| Some((*s.as_bytes().first()?, s.get(1..)?.parse::<u32>().ok()?));
    let (Some((r0, c0)), Some((r1, c1))) = (bounds(first), bounds(last)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for col in c0..=c1 {
        for row in r0..=r1 {
            out.push(format!("{}{col:02}", row as char));
        }
    }
    out
}

impl Channels {
    pub fn labels(&self) -> Vec<String> {
        match self {
            Channels::None => Vec::new(),
            Channels::Grid(first, last) => grid(first, last),
            Channels::List(list) => list.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Command {
    /// The tool head named in the command's parenthetical (`VVP96`, `96SV`,
    /// `Gripper`, ...), if any.
    pub fn head(&self) -> Option<&'static str> {
        let open = self.name.rfind('(')?;
        self.name.strip_suffix(')').map(|s| &s[open + 1..])
    }

    /// Concrete parameters: consecutive `{ch}` templates expand over the
    /// channels, channel-major (`A01.volume, A01.enable, B01.volume, ...`).
    pub fn expanded_params(&self) -> Vec<(String, &'static Param)> {
        let channels = self.channels.labels();
        let mut out = Vec::new();
        let mut block: Vec<&'static Param> = Vec::new();
        for param in self.params {
            if param.name.contains("{ch}") {
                block.push(param);
                continue;
            }
            expand(&channels, &block, &mut out);
            block.clear();
            out.push((param.name.to_string(), param));
        }
        expand(&channels, &block, &mut out);
        out
    }
}

fn expand(channels: &[String], block: &[&'static Param], out: &mut Vec<(String, &'static Param)>) {
    for channel in channels {
        for template in block {
            out.push((template.name.replace("{ch}", channel), *template));
        }
    }
}

/// One hardware record schema extracted from the fixtures: a `Lynx.config`
/// component (`Axis:X Axis`, `PipetteTool:96SV`, `Gripper`) or a Warp3 file
/// (`X Axis`, `BarCode Z Mid`, `MultiTool`), with each key's most frequent value.
#[derive(Debug)]
pub struct Part {
    pub role: &'static str,
    pub keys: &'static [(&'static str, &'static str)],
}
