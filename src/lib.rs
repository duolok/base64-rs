const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    InvalidLength,
    InvalidChar(char),
}

pub fn encode(input: &[u8]) -> String {
    let mut out = String::new();
    for chunk in input.chunks(3) {
        todo!()
    }
    out
}

pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: &[(&str, &str)] = &[
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];

    #[test]
    fn encodes() {
        for (plain, encoded) in CASES {
            assert_eq!(encode(plain.as_bytes()), *encoded);
        }
    }

    #[test]
    fn decodes() {
        for (plain, encoded) in CASES {
            assert_eq!(decode(encoded).unwrap(), plain.as_bytes());
        }
    }
}
