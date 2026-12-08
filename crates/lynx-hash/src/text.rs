//! Text files read and written back in the encoding they came in: MM4
//! writes methods with a UTF-8 BOM, some configs as UTF-16.
use crate::model::{Encoding, Text};

const BOM8: &[u8] = &[0xEF, 0xBB, 0xBF];
const BOM16: &[u8] = &[0xFF, 0xFE];

/// The text of `bytes`; `None` for a file that is not text.
pub fn decode(bytes: &[u8]) -> Option<Text> {
    if let Some(rest) = bytes.strip_prefix(BOM8) {
        let text = String::from_utf8(rest.to_vec()).ok()?;
        return Some(Text {
            text,
            encoding: Encoding::Utf8Bom,
        });
    }
    if let Some(rest) = bytes.strip_prefix(BOM16) {
        let units = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c));
        let text = String::from_utf16(&units.collect::<Vec<_>>()).ok()?;
        return Some(Text {
            text,
            encoding: Encoding::Utf16Le,
        });
    }
    let text = String::from_utf8(bytes.to_vec()).ok()?;
    let binary = text.contains('\0');
    (!binary).then_some(Text {
        text,
        encoding: Encoding::Utf8,
    })
}

/// `text` stored as `encoding`.
pub fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [BOM8, text.as_bytes()].concat(),
        Encoding::Utf16Le => {
            let units = text.encode_utf16().flat_map(u16::to_le_bytes);
            BOM16.iter().copied().chain(units).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_encoding_comes_back_as_it_went() {
        for encoding in [Encoding::Utf8, Encoding::Utf8Bom, Encoding::Utf16Le] {
            let bytes = encode("<a>µ</a>", encoding);
            let text = decode(&bytes).unwrap();
            assert_eq!((text.text.as_str(), text.encoding), ("<a>µ</a>", encoding));
        }
        assert_eq!(decode(&[0, 159, 146, 150]), None);
    }
}
