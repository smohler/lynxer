//! The tour's command groups as catalog command names and parameter values.
//! `{name}` placeholders take the workspace's values (see `tour::vars`);
//! `{step+3}` is three past the step's own index. A line whose command the
//! catalog lacks for this head (`Vent(24SV)`) is skipped.

/// (command, parameter overrides); every other parameter is filled as usual.
pub type Line = (&'static str, &'static [(&'static str, &'static str)]);

/// Axes and IO; the barcode read comes from `BARCODE` when the rig has one.
pub const AXES: &[Line] = &[
    ("Comment", &[("Comment", "Tour: axes and IO")]),
    ("Home Axis", &[]),
    ("Move Axis", &[]),
    ("Move Axis Relative", &[]),
    ("Move Axis Constant", &[]),
    ("Set Axis Params", &[]),
    (
        "Set Output",
        &[("outputName", "{output}"), ("stateActive", "True")],
    ),
];

pub const BARCODE: &[Line] = &[(
    "Read Barcodes(SR710)",
    &[("plateStackLocation", "{plate_loc}")],
)];

/// Disabling Z ends the axes group; homing brings it back.
pub const AXES_OFF: &[Line] = &[("Disable Axis", &[]), ("Home Axis", &[])];

pub const GRIPPER: &[Line] = &[
    ("Comment", &[("Comment", "Tour: gripper")]),
    ("Move To Location({gripper})", &[("plate", "{free1}")]),
    ("Move To Plate({gripper})", &[("plate", "{plate}")]),
    (
        "Move Plate({gripper})",
        &[
            ("_source", "{plate_loc}"),
            ("_sourceByLocation", "True"),
            ("_destination", "{free1}"),
            ("_destinationByLocation", "True"),
        ],
    ),
    (
        "String Builder",
        &[("Expression", "{free1}"), ("AssignToVariable", "Tour.nest")],
    ),
    (
        "Get Plate({gripper})",
        &[
            ("_sourceVariable", "Tour.nest"),
            ("_sourceByLocation", "True"),
            ("_destination", "{free2}"),
            ("_destinationByLocation", "True"),
        ],
    ),
    (
        "Put Plate({gripper})",
        &[
            ("_source", "{free2}"),
            ("_sourceByLocation", "True"),
            ("_destination", "{plate_loc}"),
            ("_destinationByLocation", "True"),
        ],
    ),
    (
        "Get Lid({gripper})",
        &[("_source", "{lid}"), ("_destination", "{free3}")],
    ),
    (
        "Put Lid({gripper})",
        &[("_source", "{free3}"), ("_destination", "{lid}")],
    ),
    ("Grip({gripper})", &[]),
    ("Empty Gripper({gripper})", &[]),
    (
        "String Builder",
        &[
            ("Expression", "{labware}"),
            ("AssignToVariable", "Tour.labware"),
        ],
    ),
    (
        "String Builder",
        &[
            ("Expression", "TOUR_NEW"),
            ("AssignToVariable", "Tour.name"),
        ],
    ),
    (
        "New Plate({gripper})",
        &[
            ("_labwareNameVariable", "Tour.labware"),
            ("_nameVariable", "Tour.name"),
            ("_locationNameVariable", "Tour.nest"),
        ],
    ),
    ("Delete Plate({gripper})", &[("_plateName", "TOUR_NEW")]),
];

pub const STORAGE: &[Line] = &[
    ("Comment", &[("Comment", "Tour: LiCONiC storage")]),
    ("Query Status(Storage_1)", &[]),
    ("Motion Control(Storage_1)", &[]),
    ("Method Control(Storage_1)", &[]),
];

/// Per tool, around the liquid ops `tour::tool` runs.
pub const TOOL_ON: &[Line] = &[("Initialize Tool({head})", &[("selectedTool", "{head}")])];

pub const VVP_ONLY: &[Line] = &[
    ("Vent(VVP96)", &[]),
    (
        "Liquid Level Detect(VVP96)",
        &[("plate", "{plate}"), ("disposeTips", "False")],
    ),
    (
        "Solid Phase Extraction(VVP96)",
        &[
            ("plate", "{plate}"),
            ("disposeTips", "False"),
            ("outputDataName", "{spe}"),
        ],
    ),
];

pub const TOOL_MOVE: &[Line] = &[("Move To Location({head})", &[("plate", "{free1}")])];

pub const TOOL_OFF: &[Line] = &[("Set Tool Type({head})", &[("selectedTool", "None")])];
