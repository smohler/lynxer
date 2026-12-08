//! Per-channel volumes by channel name (smohler/lynxer-archive#80): a VVP96 step that lists a
//! few channels lowers to a volume for each of the head's 96 channels in
//! column-major order, a channel it does not list moving nothing.
use super::kit::*;

/// The volumes the walk lowers one `Dispense(head)` with `held` to.
fn volumes(head: &str, held: &[(&str, &str)]) -> Vec<f64> {
    let mut with = vec![("plate", "DEST")];
    with.extend_from_slice(held);
    let steps = vec![load("TIPS_1"), step(&format!("Dispense({head})"), &with)];
    let record = walk(vec![("Top.met", steps)], &[]);
    assert!(record.unresolved.is_empty(), "{:?}", record.unresolved);
    liquids(&record)[0].volumes.clone()
}

/// 96 channels, `at` (column-major index, volume) set, the rest none.
fn grid(at: &[(usize, f64)]) -> Vec<f64> {
    let mut out = vec![0.0; 96];
    for (i, v) in at {
        out[*i] = *v;
    }
    out
}

#[test]
fn channels_that_differ_take_their_place_on_the_head() {
    let held = [
        ("A01.volume", "5"),
        ("B01.volume", "5"),
        ("C01.volume", "9"),
        ("D01.volume", "5"),
        ("D01.enable", "False"),
    ];
    let want = grid(&[(0, 5.0), (1, 5.0), (2, 9.0)]);
    assert_eq!(
        volumes("VVP96", &held),
        want,
        "D01 is off, E01 on are unnamed"
    );
}

#[test]
fn a_channel_goes_where_its_name_says_not_where_it_is_listed() {
    let held = [
        ("B03.volume", "7"),
        ("A01.volume", "2"),
        ("H12.volume", "4"),
    ];
    let want = grid(&[(17, 7.0), (0, 2.0), (95, 4.0)]);
    assert_eq!(volumes("VVP96", &held), want);
}

#[test]
fn every_channel_alike_is_one_volume() {
    let all: Vec<(String, String)> = (0..96)
        .map(|i| {
            (
                format!("{}{:02}.volume", (b'A' + (i % 8) as u8) as char, i / 8 + 1),
                "3".to_string(),
            )
        })
        .collect();
    let held: Vec<(&str, &str)> = all.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(volumes("VVP96", &held), [3.0]);
}

#[test]
fn an_sv_step_names_one_volume_for_every_channel() {
    assert_eq!(volumes("96SV", &[("A01.volume", "6")]), [6.0]);
}

#[test]
fn a_channel_the_head_does_not_have_is_a_gap() {
    let with = [("plate", "DEST"), ("A13.volume", "5")];
    let steps = vec![load("TIPS_1"), step("Dispense(VVP96)", &with)];
    let record = walk(vec![("Top.met", steps)], &[]);
    assert!(liquids(&record)[0].unsure.contains(&"volume".to_string()));
    assert!(
        record.unresolved[0].why.contains("names channel A13"),
        "{:?}",
        record.unresolved
    );
}
