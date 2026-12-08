//! Per-channel parameter blocks (`A01.volume ... H12.volume`) collapse to
//! `{ch}` templates so the catalog stays readable.
use super::ParamDef as Param;
use super::{top, Counter};
use std::collections::BTreeMap;

/// `A01.volume` -> (`A01`, `volume`).
fn split_channel(name: &str) -> Option<(&str, &str)> {
    let (ch, field) = name.split_once('.')?;
    let b = ch.as_bytes();
    let is_channel =
        b.len() == 3 && b[0].is_ascii_uppercase() && b[1].is_ascii_digit() && b[2].is_ascii_digit();
    is_channel.then_some((ch, field))
}

/// Replace a contiguous, channel-major block of per-channel parameters with
/// `{ch}` templates. Falls back to the explicit list when the block is not
/// exactly that shape, so the catalog never claims an order it did not see.
pub fn compress_channels(
    params: Vec<Param>,
    values: &BTreeMap<String, Counter>,
) -> (Vec<String>, Vec<Param>) {
    let idx: Vec<usize> = params
        .iter()
        .enumerate()
        .filter(|(_, p)| split_channel(&p.name).is_some())
        .map(|(i, _)| i)
        .collect();
    let (Some(&first), Some(&last)) = (idx.first(), idx.last()) else {
        return (Vec::new(), params);
    };
    if idx.len() != last - first + 1 {
        return (Vec::new(), params);
    }
    let block = &params[first..=last];
    let mut channels: Vec<String> = Vec::new();
    for p in block {
        let ch = split_channel(&p.name).unwrap().0;
        if !channels.iter().any(|c| c == ch) {
            channels.push(ch.to_string());
        }
    }
    let templates: Vec<Param> = block
        .iter()
        .take_while(|p| split_channel(&p.name).unwrap().0 == channels[0])
        .map(|p| {
            let field = split_channel(&p.name).unwrap().1;
            Param {
                name: format!("{{ch}}.{field}"),
                ty: p.ty.clone(),
                default: field_default(field, &channels, values),
                reference: None,
            }
        })
        .collect();
    let expected: Vec<String> = channels
        .iter()
        .flat_map(|ch| templates.iter().map(move |t| t.name.replace("{ch}", ch)))
        .collect();
    let actual: Vec<String> = block.iter().map(|p| p.name.clone()).collect();
    if expected != actual {
        return (Vec::new(), params);
    }
    let mut out = params[..first].to_vec();
    out.extend(templates);
    out.extend_from_slice(&params[last + 1..]);
    (channels, out)
}

/// Most frequent value of a field over every channel.
fn field_default(
    field: &str,
    channels: &[String],
    values: &BTreeMap<String, Counter>,
) -> Option<String> {
    let mut all = Counter::new();
    for ch in channels {
        for (v, n) in values.get(&format!("{ch}.{field}")).into_iter().flatten() {
            *all.entry(v.clone()).or_insert(0) += n;
        }
    }
    top(&all)
}
