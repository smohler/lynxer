//! The methods a tool's `Lynx.config` record names (LoadToolMethod,
//! UnloadToolMethod, a MagRod's BindMethod ...), by the mock's own
//! convention: `Load24` for the 24SV, `MagRod\Load96-MagRod` for a 96
//! MagRod. The extracted part holds whatever one lab named its methods
//! (hashed in the fixtures), which is not MM4's and is not copied.
use crate::model::configuration::hardware::Component;

/// `tool` with every method it names renamed by the convention.
pub fn name(tool: &mut Component) {
    let Some(name) = tool.get("Name").cloned() else {
        return;
    };
    let size: String = name.chars().take_while(char::is_ascii_digit).collect();
    let rod = name.ends_with("MagRod");
    for (key, value) in tool.iter_mut().filter(|(k, _)| k.ends_with("Method")) {
        let verb = key.trim_end_matches("Method").trim_end_matches("Tool");
        *value = match rod {
            true => format!("MagRod\\{verb}{size}-MagRod"),
            false => format!("{verb}{size}"),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_name_their_methods_by_size() {
        let tool = |name: &str| -> Component {
            let pairs = [("Name", name), ("LoadToolMethod", "x"), ("BindMethod", "y")];
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        let mut sv = tool("24SV");
        name(&mut sv);
        assert_eq!(sv["LoadToolMethod"], "Load24");
        let mut rod = tool("96MagRod");
        name(&mut rod);
        assert_eq!(rod["LoadToolMethod"], "MagRod\\Load96-MagRod");
        assert_eq!(rod["BindMethod"], "MagRod\\Bind96-MagRod");
    }
}
