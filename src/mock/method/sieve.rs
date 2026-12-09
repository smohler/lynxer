//! The MIR check as a filter on generated methods: a candidate is lowered
//! against the workspace being generated, in memory, and passes when the
//! check finds nothing.
use crate::export::walk::lower::lower;
use crate::model::bundle::{Entry, Files, Tree};
use crate::model::mock::{GeneratedMethod, Instrument};
use crate::model::workspace::variables::WorkspaceVariables;
use crate::model::zip::{InstrumentData, ZipLoader};
use lynx_mir::{At, Node, Op};

const VARIABLES: &str = "WorkspaceVariables.config";

pub(super) struct Sieve {
    /// Only the variable table: a candidate calls no sub-method.
    files: Files,
    data: InstrumentData,
    table: WorkspaceVariables,
    head: String,
}

impl Sieve {
    /// The workspace as written so far; `None` when it does not load.
    pub(super) fn new(inst: &Instrument) -> Option<Sieve> {
        let all = crate::mock::write::files(inst).ok()?;
        let mut files = crate::export::files::from_entries(all)?;
        let data = ZipLoader::from_files(&files).ok()?.load_instrument().ok()?;
        files.workspace.retain(|e| e.path == VARIABLES);
        files.system.clear();
        Some(Sieve {
            files,
            data,
            table: inst.variables.clone(),
            head: inst.dims.head.as_str().to_string(),
        })
    }

    /// The check finds nothing in `method` run as a top-level method: the
    /// head starts with no tips and holds none at the end, and every plate
    /// whose definition has a lid starts with it on. A survivor so pipettes
    /// a lidded plate only between its own Get Lid and Put Lid, and runs
    /// clean wherever a Run Sub puts it.
    pub(super) fn passes(&self, method: &GeneratedMethod) -> bool {
        let Some(files) = self.files(method) else {
            return false;
        };
        let path = format!("Methods/{}.met", method.name);
        let tree = Tree {
            methods: vec![path.clone()],
            ..Tree::default()
        };
        let mut program = lower(
            &files,
            &tree,
            std::slice::from_ref(&method.method),
            &self.data,
        )
        .1;
        let head = self.head.clone();
        let node = |op, step| Node {
            op,
            at: At {
                method: path.clone(),
                step,
            },
            sure: true,
            calls: Vec::new(),
            loops: Vec::new(),
        };
        let end = method.method.steps().len();
        let lids = self.lidded(method).into_iter().map(|labware| Op::LidOn {
            labware: Some(labware),
        });
        let start = std::iter::once(Op::ForgetTips { head: head.clone() }).chain(lids);
        let start: Vec<Node> = start.map(|op| node(op, 0)).collect();
        program.ops.splice(0..0, start);
        // A Load Tips after the last step finds tips still on, if any are.
        let last = Op::LoadTips {
            head,
            tipbox: None,
            offset: Default::default(),
        };
        program.ops.push(node(last, end));
        lynx_mir::check(&program).is_empty()
    }

    /// Every plate on `method`'s resource map whose definition has a lid, by
    /// its MIR name (`name@nest`).
    fn lidded(&self, method: &GeneratedMethod) -> Vec<String> {
        let maps = method.method.resource_maps.iter();
        let stacks = maps.flat_map(|r| &r.stacks);
        let placed = stacks.flat_map(|s| s.elements.iter().map(move |e| (e, &s.location_name)));
        let lid = |id: &str| self.data.plate(id).and_then(|p| p.lid_height) > Some(0.0);
        let placed = placed.filter(|(e, _)| lid(&e.labware_id));
        placed
            .map(|(e, nest)| format!("{}@{nest}", e.name))
            .collect()
    }

    /// The variable table with what `method` adds to it.
    fn files(&self, method: &GeneratedMethod) -> Option<Files> {
        let mut table = self.table.clone();
        let added = method.variables.iter().cloned();
        table.variables.variable.extend(added);
        let bytes =
            crate::mock::write::xml(&table, crate::mock::write::Prelude::Utf8, false).ok()?;
        let mut files = self.files.clone();
        files.workspace = vec![Entry {
            path: VARIABLES.to_string(),
            bytes,
        }];
        Some(files)
    }
}
