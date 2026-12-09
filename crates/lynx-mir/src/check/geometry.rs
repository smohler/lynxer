//! Which well each channel of a head reaches. A head's channel grid lands
//! on a labware's well grid at a whole ratio of pitches: a 96-channel head
//! on a 384-well plate reaches every other well, offset by the quadrant;
//! on a 24-well plate two channels share a well; on a reservoir all do.
use crate::model::deck::{Head, Labware};
use crate::model::op::Offset;

/// The well (row-major index) of each channel, column-major, `None` for a
/// channel outside the labware; `None` overall when the shapes or the
/// offset are unknown or do not divide.
pub(crate) fn reach(head: &Head, labware: &Labware, offset: Offset) -> Option<Vec<Option<usize>>> {
    let rows = axis(head.rows, labware.rows, offset.row?)?;
    let cols = axis(head.cols, labware.cols, offset.col?)?;
    let mut out = Vec::with_capacity(rows.len() * cols.len());
    for c in &cols {
        for r in &rows {
            let well = r.zip(*c).map(|(r, c)| (r * labware.cols + c) as usize);
            out.push(well);
        }
    }
    Some(out)
}

/// The labware row (or column) each head row reaches.
fn axis(head: u32, labware: u32, offset: i64) -> Option<Vec<Option<u32>>> {
    if head == 0 || labware == 0 {
        return None;
    }
    let spread = labware >= head;
    let ratio = if spread {
        labware / head
    } else {
        head / labware
    };
    let even = if spread {
        labware % head
    } else {
        head % labware
    };
    if even != 0 {
        return None;
    }
    let at = |i: u32| if spread { i * ratio } else { i / ratio };
    let landed = (0..head).map(|i| {
        let well = i64::from(at(i)) + offset;
        (0..i64::from(labware))
            .contains(&well)
            .then_some(well as u32)
    });
    Some(landed.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: u32, cols: u32) -> (Head, Labware) {
        let head = Head {
            name: "h".into(),
            rows: 8,
            cols: 12,
            independent: false,
            max_volume: None,
        };
        let labware = Labware {
            rows,
            cols,
            ..Labware::default()
        };
        (head, labware)
    }

    fn at(row: i64, col: i64) -> Offset {
        Offset {
            row: Some(row),
            col: Some(col),
        }
    }

    #[test]
    fn a_96_head_reaches_one_384_quadrant() {
        let (head, plate) = grid(16, 24);
        let wells = reach(&head, &plate, at(1, 1)).unwrap();
        assert_eq!(wells[0], Some(24 + 1));
        assert_eq!(wells[1], Some(3 * 24 + 1));
        assert!(wells.iter().all(Option::is_some));
    }

    #[test]
    fn an_offset_on_a_96_plate_pushes_a_row_off() {
        let (head, plate) = grid(8, 12);
        let wells = reach(&head, &plate, at(1, 0)).unwrap();
        assert_eq!(wells.iter().filter(|w| w.is_none()).count(), 12);
    }

    #[test]
    fn every_channel_reaches_a_reservoir_well() {
        let (head, reservoir) = grid(1, 1);
        let wells = reach(&head, &reservoir, at(0, 0)).unwrap();
        assert!(wells.iter().all(|w| *w == Some(0)));
    }

    #[test]
    fn shapes_that_do_not_divide_are_unknown() {
        let (head, plate) = grid(6, 8);
        assert_eq!(reach(&head, &plate, at(0, 0)), None);
    }
}
