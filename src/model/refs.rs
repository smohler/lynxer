//! `lynxer mock --with references`: how a workspace names variables and
//! what one method knows of them while it is generated. Plain data.

/// How a workspace's programmer names variables: scoped per method, plain
/// shared names, or whatever comes to mind. Nothing enforces any of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Tidy,
    Cowboy,
    Mixed,
}

/// Per-method state of `--with references`: the workspace table as the
/// method found it plus what it added, and assignments still to be placed
/// before the step that reads them.
#[derive(Debug, Clone, Default)]
pub struct Refs {
    pub on: bool,
    pub style: Option<Style>,
    /// Scope for tidy names, e.g. `Workflow24SV06`.
    pub scope: String,
    /// (name, value) of every workspace variable this method can see.
    pub table: Vec<(String, String)>,
    /// Workspace variables this method added.
    pub added: Vec<crate::model::workspace::variables::Variable>,
    /// (name, value) the method must assign before the current step.
    pub pending: Vec<(String, String)>,
    /// Variables the workspace's other methods assign: MM4 keeps an assigned
    /// value in the table, so a new name must not be one of them.
    pub elsewhere: Vec<String>,
}
