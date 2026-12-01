use std::sync::LazyLock;

use encoding_rs::GBK;
use regex::Regex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Gbk,
}

impl TextEncoding {
    pub const ALL: [Self; 4] = [Self::Utf8, Self::Utf16Le, Self::Utf16Be, Self::Gbk];

    pub fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Gbk => "GBK",
        }
    }
}

pub fn hex_to_bytes(hex: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut high_nibble = None;
    let normalized_hex = normalize_prefixed_hex(hex);

    for value in normalized_hex
        .chars()
        .filter_map(|character| character.to_digit(16))
    {
        let value = value as u8;
        if let Some(high) = high_nibble.take() {
            bytes.push((high << 4) | value);
        } else {
            high_nibble = Some(value);
        }
    }

    bytes
}

fn normalize_prefixed_hex(hex: &str) -> String {
    static PREFIXED_HEX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"0x([0-9A-Fa-f]{2})").expect("prefixed hex regex should compile")
    });

    PREFIXED_HEX.replace_all(hex, "$1").into_owned()
}

pub fn decode_bytes(bytes: &[u8], encoding: TextEncoding) -> String {
    match encoding {
        TextEncoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        TextEncoding::Utf16Le => decode_utf16(bytes, u16::from_le_bytes),
        TextEncoding::Utf16Be => decode_utf16(bytes, u16::from_be_bytes),
        TextEncoding::Gbk => GBK.decode(bytes).0.into_owned(),
    }
}

fn decode_utf16(bytes: &[u8], make_unit: fn([u8; 2]) -> u16) -> String {
    let units = bytes
        .chunks_exact(2)
        .map(|chunk| make_unit([chunk[0], chunk[1]]));
    char::decode_utf16(units)
        .map(|result| result.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_non_hex_characters() {
        assert_eq!(hex_to_bytes("48 zz 65-6c/6c:6f!"), b"Hello");
    }

    #[test]
    fn strips_hex_byte_prefixes_before_decoding() {
        assert_eq!(hex_to_bytes("0x48 0x65 0x6c 0x6c 0x6f"), b"Hello");
    }

    #[test]
    fn ignores_trailing_single_nibble() {
        assert_eq!(hex_to_bytes("486"), vec![0x48]);
    }

    #[test]
    fn decodes_utf16_endianness() {
        assert_eq!(
            decode_bytes(&[0x60, 0x4f, 0x7d, 0x59], TextEncoding::Utf16Le),
            "你好"
        );
        assert_eq!(
            decode_bytes(&[0x4f, 0x60, 0x59, 0x7d], TextEncoding::Utf16Be),
            "你好"
        );
    }

    #[test]
    fn decodes_gbk() {
        assert_eq!(
            decode_bytes(&[0xc4, 0xe3, 0xba, 0xc3], TextEncoding::Gbk),
            "你好"
        );
    }
}
