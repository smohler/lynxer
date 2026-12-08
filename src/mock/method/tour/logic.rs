//! The Logic group: every Logic command, in an order that runs to the end.
use super::lines::Line;

const WORKTABLE_FILE: &str = r"C:\MethodManager4\Workspaces\#Tour.workspace#\Methods\Tour\Tour.worktable.Lynx.{wt}.worktable";

const IF_FLAG: &[(&str, &str)] = &[
    ("VariableName", "Tour.flag"),
    ("VariableValue", "1"),
    ("Operator", "Matches"),
    ("UseValueVariable", "False"),
    ("ValueVariable", ""),
];

/// Every Logic command. Abort Method sits in a branch that never runs; Run
/// Sub and Exit method come last, from the caller (`tour::add`).
pub const LOGIC: &[Line] = &[
    ("Comment", &[("Comment", "Tour: every Logic command")]),
    ("Section", &[("Data", "Logic"), ("CollapsedState", "False")]),
    (
        "Info",
        &[
            ("OutputVariable", "Tour.workspace"),
            ("Info", "Workspace name"),
        ],
    ),
    (
        "TimeStamp",
        &[("VariableName", "Tour.start"), ("UseCustomFormat", "False")],
    ),
    (
        "Expression",
        &[("Expression", "0"), ("AssignToVariable", "Tour.flag")],
    ),
    (
        "String Builder",
        &[("Expression", "a,b,c"), ("AssignToVariable", "Tour.list")],
    ),
    (
        "ListBuilder",
        &[
            ("ListVariable", "Tour.list"),
            ("NewElement", "d"),
            ("NewElementVariable", ""),
            ("InsertIndexVariable", ""),
        ],
    ),
    (
        "ListParser",
        &[
            ("ListVariable", "Tour.list"),
            ("SelectionVariableName", ""),
            ("OutputVariable", "Tour.first"),
        ],
    ),
    (
        "Begin ForEach",
        &[
            ("_listVariable", "Tour.list"),
            ("_elementVariable", "Tour.item"),
            ("_indexVariable", "Tour.index"),
        ],
    ),
    (
        "Write To Output",
        &[("OutputVariable", ""), ("Output", "Tour item")],
    ),
    ("ForEach Loop", &[]),
    (
        "Begin Loop",
        &[("VariableName", "Tour.count"), ("VariableValue", "0")],
    ),
    (
        "If",
        &[
            ("VariableName", "Tour.count"),
            ("VariableValue", "1"),
            ("Operator", "Matches"),
            ("UseValueVariable", "False"),
            ("ValueVariable", ""),
        ],
    ),
    ("Break", &[]),
    ("End If", &[]),
    (
        "Loop Until",
        &[
            ("VariableName", "Tour.count"),
            ("VariableValue", "3"),
            ("Operator", "=="),
            ("UseValueVariable", "False"),
            ("ValueVariable", ""),
        ],
    ),
    ("If", IF_FLAG),
    ("Abort Method", &[("Message", "Tour: never aborts")]),
    (
        "Else If",
        &[
            ("VariableName", "Tour.flag"),
            ("VariableValue", "2"),
            ("Operator", "Matches"),
            ("UseValueVariable", "False"),
            ("ValueVariable", ""),
        ],
    ),
    ("Comment", &[("Comment", "Tour: flag is 2")]),
    ("Else", &[]),
    ("Comment", &[("Comment", "Tour: flag is 0")]),
    ("End If", &[]),
    ("Wait", &[("Duration", "1"), ("DurationVariable", "")]),
    (
        "Time past",
        &[
            ("_resultVariable", "Tour.elapsed"),
            ("_timestampVariable", "Tour.start"),
        ],
    ),
    (
        "Go To Label",
        &[("TargetLabel", "Tour label"), ("TargetLabelVariable", "")],
    ),
    ("Comment", &[("Comment", "Tour: skipped by Go To Label")]),
    ("Label", &[("Data", "Tour label")]),
    // Lands on one of the next two Comments whether MM4 counts from 0 or 1.
    (
        "Go To Step",
        &[("TargetStep", "{step+3}"), ("TargetStepVariable", "")],
    ),
    ("Comment", &[("Comment", "Tour: skipped by Go To Step")]),
    (
        "Comment",
        &[("Comment", "Tour: Go To Step lands here (1-based)")],
    ),
    (
        "Comment",
        &[("Comment", "Tour: Go To Step lands here (0-based)")],
    ),
    (
        "Show Message",
        &[
            ("Message", "Tour: closes itself"),
            ("AutoCloseTime", "2"),
            ("AutoClose", "True"),
        ],
    ),
    (
        "User Input",
        &[
            ("VariableName", "Tour.input"),
            ("UserPrompt", "Tour: press OK"),
        ],
    ),
    (
        "Show Worktable",
        &[
            ("Worktable", "{wt}"),
            ("TimeoutOn", "True"),
            ("TimeoutSec", "2"),
        ],
    ),
    // Export and Import read the file name from a variable, built as the
    // fleet builds it: the workspace name from Info, `#var#` interpolated.
    (
        "String Builder",
        &[
            ("Expression", WORKTABLE_FILE),
            ("AssignToVariable", "Tour.worktable"),
        ],
    ),
    (
        "Export Worktable",
        &[
            ("WorktableName", "{wt}"),
            ("FilenameVariable", "Tour.worktable"),
        ],
    ),
    (
        "Import Worktable",
        &[
            ("WorktableName", "{wt}"),
            ("SourceNameVariable", "Tour.worktable"),
        ],
    ),
    (
        "Add New Plate",
        &[
            ("WorktableName", "{wt}"),
            ("LocationName", "{free1}"),
            ("LabwareType", "{labware}"),
            ("LabwareName", "TOUR_PLATE"),
            ("LabwareNameVar", ""),
        ],
    ),
    (
        "Remove Plate",
        &[("WorktableName", "{wt}"), ("LabwareName", "TOUR_PLATE")],
    ),
    ("Reset Worktable", &[]),
    (
        "Run Script",
        &[("Filename", "Tour.cs"), ("FilenameVariable", "")],
    ),
    ("End Section", &[("Data", "Logic")]),
];

/// The sub-method Logic runs last: does Exit method end only the sub?
pub const LEAF: &[Line] = &[
    (
        "Comment",
        &[("Comment", "Tour: Exit method from a sub-method")],
    ),
    ("Exit method", &[]),
];
