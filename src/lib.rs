const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode(input: &[u8]) -> String {
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (chunk[1] as u32) << 8 | (chunk[2] as u32);
        let i0 = (n >> 18) & 0x3F;
        let i1 = (n >> 12) & 0x3F;
        let i2 = (n >> 6) & 0x3F;
        let i3 = n & 0x3F;

        out.push(ALPHABET[i0 as usize] as char);
        out.push(ALPHABET[i1 as usize] as char);
        out.push(ALPHABET[i2 as usize] as char);
        out.push(ALPHABET[i3 as usize] as char);
    }
    out
}

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    InvalidLength,
    InvalidChar(char),
}

pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Start here: only full 3-byte chunks, no padding.
    #[test]
    fn step1_encode_three_bytes() {
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"Man"), "TWFu");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
    }

    // Test vectors from RFC 4648, section 10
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
    fn step2_encode_with_padding() {
        for (plain, encoded) in CASES {
            assert_eq!(encode(plain.as_bytes()), *encoded);
        }
    }

    #[test]
    fn step3_decode() {
        for (plain, encoded) in CASES {
            assert_eq!(decode(encoded).unwrap(), plain.as_bytes());
        }
    }
}
