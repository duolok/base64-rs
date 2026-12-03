const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode(input: &[u8]) -> String {
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let mut buf = [0u8; 3];
        buf[..chunk.len()].copy_from_slice(chunk);

        let n = (buf[0] as u32) << 16 | (buf[1] as u32) << 8 | (buf[2] as u32);
        let i0 = (n >> 18) & 0x3F;
        let i1 = (n >> 12) & 0x3F;
        let i2 = (n >> 6) & 0x3F;
        let i3 = n & 0x3F;

        let indicies = [i0, i1, i2, i3];
        for (pos, idx) in indicies.iter().enumerate() {
            if pos <= chunk.len() {
                out.push(ALPHABET[*idx as usize] as char);
            } else {
                out.push('=');
            }
        }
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

    #[test]
    fn step1_encode_three_bytes() {
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"Man"), "TWFu");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
    }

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
