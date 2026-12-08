use crate::model::{Key, Mapper, Names};

fn names() -> Names {
    let set = |s: &[&str]| s.iter().map(|v| v.to_string()).collect();
    Names {
        variables: set(&["stage.plate", "tips"]),
        names: set(&["bench feed", "delta_3"]),
        files: set(&["stage", "parts", "draw"]),
        coded: set(&["liconic"]),
        stop: set(&["lynx"]),
        spaced: vec!["bench feed".to_string()],
        ..Names::default()
    }
}

#[test]
fn values_hash_whole_inside_text_and_along_paths() {
    let (names, mut key) = (names(), Key::new("pepper"));
    let mut map = Mapper {
        names: &names,
        key: &mut key,
        strip: false,
    };
    let tip = map.value("Bench Feed").unwrap();
    assert_eq!(tip, map.key.token("bench feed"));
    let stage = map.key.token("stage");
    let plate = map.value("STAGE.plate").unwrap();
    assert_eq!(plate, map.key.token("stage.plate"), "one token, no dot");
    let shifted = map.value("-1*#TIPS# + #other#").unwrap();
    let tips = map.key.token("tips");
    assert_eq!(shifted, format!("-1*#{tips}# + #other#"));
    let call = map.value("STAGE\\PARTS\\DRAW.met").unwrap();
    assert!(call.starts_with(&format!("{stage}\\")) && call.ends_with(".met"));
    assert_eq!(
        map.value("Draw(VVP96)").unwrap(),
        format!("{}(VVP96)", map.key.token("draw"))
    );
    assert_eq!(map.value("C:\\Users\\lab\\x.csv"), None);
    let folder = map.key.token("liconic");
    let call = map.value("Liconic\\Labware in.met").unwrap();
    assert!(call.starts_with(&format!("{folder}\\")), "{call}");
    let vendor = map.value("..\\Devices\\Liconic");
    assert_eq!(vendor, None, "a vendor path keeps its vendor words");
    let system = "ProgramData/Labware/DDI.TipType.stage.config";
    assert_eq!(
        map.entry(system, false),
        system,
        "MM4's file keeps its name"
    );
    let stage = map.key.token("stage");
    let moved = map.entry("ProgramData/STAGE/DDI.TipType.config", false);
    assert_eq!(moved, format!("ProgramData/{stage}/DDI.TipType.config"));
}

#[test]
fn names_in_running_text_hash_and_the_rest_stays() {
    let (names, mut key) = (names(), Key::new("pepper"));
    let mut map = Mapper {
        names: &names,
        key: &mut key,
        strip: false,
    };
    let said = map.value(":: Set STAGE.plate=1, then tips.").unwrap();
    let (plate, tips) = (map.key.token("STAGE.plate"), map.key.token("tips"));
    assert_eq!(said, format!(":: Set {plate}=1, then {tips}."));
    let json = map.words("{\"nest\": \"delta_3\", \"at\": \"x-delta_3\"}");
    let nest = map.key.token("delta_3");
    assert_eq!(
        json,
        format!("{{\"nest\": \"{nest}\", \"at\": \"x-{nest}\"}}")
    );
    let tip = map.key.token("bench feed");
    let listed = map.value("Move Plate,Bench Feed,Bench Feeder").unwrap();
    assert_eq!(listed, format!("Move Plate,{tip},Bench Feeder"));
}
