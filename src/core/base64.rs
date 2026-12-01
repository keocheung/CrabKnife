use base64::{Engine as _, engine::general_purpose};

pub fn encode_text(text: &str) -> String {
    general_purpose::STANDARD.encode(text.as_bytes())
}

pub fn decode_text(base64_text: &str) -> Result<String, String> {
    let bytes = general_purpose::STANDARD
        .decode(base64_text.trim())
        .map_err(|error| format!("Invalid Base64: {error}"))?;
    String::from_utf8(bytes).map_err(|error| format!("Decoded bytes are not UTF-8: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_plain_text() {
        assert_eq!(encode_text("Hello, CrabKnife!"), "SGVsbG8sIENyYWJLbmlmZSE=");
    }

    #[test]
    fn decodes_base64_text() {
        assert_eq!(
            decode_text("SGVsbG8sIENyYWJLbmlmZSE=").unwrap(),
            "Hello, CrabKnife!"
        );
    }

    #[test]
    fn rejects_invalid_base64() {
        assert!(decode_text("not base64!!").is_err());
    }
}
