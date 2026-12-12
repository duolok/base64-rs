#![warn(clippy::undocumented_unsafe_blocks)]

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

const DECODE: [u8; 256] = {
    let mut t = [0xFFu8; 256];
    let mut i = 0;
    while i < 64 {
        t[ALPHABET[i] as usize] = i as u8;
        i += 1
    }
    t[b'=' as usize] = 0;
    t
};

pub fn encode(input: &[u8]) -> String {
    let mut out = Vec::with_capacity(input.len().div_ceil(3) * 4);

    #[cfg(target_arch = "aarch64")]
    let done = encode_neon(input, &mut out);
    #[cfg(not(target_arch = "aarch64"))]
    let done = 0;

    encode_scalar(&input[done..], &mut out);

    // SAFETY: every byte in `out` comes from ALPHABET or is b'=', so it is
    // ASCII and therefore valid UTF-8.
    unsafe { String::from_utf8_unchecked(out) }
}

fn encode_scalar(input: &[u8], out: &mut Vec<u8>) {
    for chunk in input.chunks(3) {
        let mut buf = [0u8; 3];
        buf[..chunk.len()].copy_from_slice(chunk);

        let n = (buf[0] as u32) << 16 | (buf[1] as u32) << 8 | (buf[2] as u32);
        let i0 = (n >> 18) & 0x3F;
        let i1 = (n >> 12) & 0x3F;
        let i2 = (n >> 6) & 0x3F;
        let i3 = n & 0x3F;

        let indices = [i0, i1, i2, i3];
        for (pos, idx) in indices.iter().enumerate() {
            if pos <= chunk.len() {
                out.push(ALPHABET[*idx as usize]);
            } else {
                out.push(b'=');
            }
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn encode_neon(input: &[u8], out: &mut Vec<u8>) -> usize {
    use std::arch::aarch64::*;

    let blocks = input.len() / 48;
    if blocks == 0 {
        return 0;
    }

    out.reserve(blocks * 64);

    // SAFETY: NEON is always available on aarch64. ALPHABET is exactly 64
    // bytes, which is what vld1q_u8_x4 reads. The loop runs `blocks` times;
    // each pass reads 48 bytes (blocks * 48 <= input.len()) and writes 64
    // bytes into the capacity reserved above. `set_len` only counts bytes
    // that were written.

    unsafe {
        let table = vld1q_u8_x4(ALPHABET.as_ptr());
        let mask = vdupq_n_u8(0x3F);

        let mut src = input.as_ptr();
        let mut dst = out.as_mut_ptr().add(out.len());

        for _ in 0..blocks {
            // loads 48 bytes and deals them int o3 registers. x3 means split in 3
            let uint8x16x3_t(a, b, c) = vld3q_u8(src);

            // v means vector, q means 16 byte register and u8 element type
            // scalar bit math
            // a >> 2 | top 6 bits of a
            let i0 = vshrq_n_u8::<2>(a);

            // ((a << 4) | (b >> 4)) & 0x3F
            let i1 = vandq_u8(vorrq_u8(vshlq_n_u8::<4>(a), vshrq_n_u8::<4>(b)), mask);
            // ((b << 2) | (c >> 6)) & 0x3F
            let i2 = vandq_u8(vorrq_u8(vshlq_n_u8::<2>(b), vshrq_n_u8::<6>(c)), mask);
            // c & 0x3F
            let i3 = vandq_u8(c, mask);

            let chars = uint8x16x4_t(
                vqtbl4q_u8(table, i0),
                vqtbl4q_u8(table, i1),
                vqtbl4q_u8(table, i2),
                vqtbl4q_u8(table, i3),
            );
            vst4q_u8(dst, chars);

            src = src.add(48);
            dst = dst.add(64);
        }

        out.set_len(out.len() + blocks * 64);
    }

    blocks * 48
}

#[derive(Debug, PartialEq)]
pub enum DecodeError {
    InvalidLength,
    InvalidChar(char),
    InvalidPadding,
}

pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    let input = input.as_bytes();
    if !input.len().is_multiple_of(4) {
        return Err(DecodeError::InvalidLength);
    }

    let mut out = Vec::with_capacity(input.len() / 4 * 3);

    #[cfg(target_arch = "aarch64")]
    let done = decode_neon(input, &mut out);
    #[cfg(not(target_arch = "aarch64"))]
    let done = 0;

    decode_scalar(&input[done..], &mut out)?;
    Ok(out)
}

fn decode_scalar(input: &[u8], out: &mut Vec<u8>) -> Result<(), DecodeError> {
    let chunk_count = input.len() / 4;
    for (i, chunk) in input.chunks(4).enumerate() {
        let pad = chunk.iter().filter(|&&b| b == b'=').count();
        let is_last = i + 1 == chunk_count;

        if pad > 2 || (pad > 0 && !is_last) || chunk[..4 - pad].contains(&b'=') {
            return Err(DecodeError::InvalidPadding);
        }

        let i0 = value(chunk[0])?;
        let i1 = value(chunk[1])?;
        let i2 = value(chunk[2])?;
        let i3 = value(chunk[3])?;

        let n = (i0 << 18) | (i1 << 12) | (i2 << 6) | i3;

        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }

    Ok(())
}

#[cfg(target_arch = "aarch64")]
const NEON_DECODE: [u8; 128] = {
    let mut t = [0xFFu8; 128];
    let mut i = 0;
    while i < 64 {
        t[ALPHABET[i] as usize] = i as u8;
        i += 1;
    }
    t
};

#[cfg(target_arch = "aarch64")]
fn decode_neon(input: &[u8], out: &mut Vec<u8>) -> usize {
    use std::arch::aarch64::*;
    let blocks = input.len().saturating_sub(4) / 64;

    if blocks == 0 {
        return 0;
    }
    out.reserve(blocks * 48);

    let mut done = 0;

    // SAFETY: NEON is always available on aarch64. NEON_DECODE is 128 bytes,
    // read as two 64-byte halves. The loop runs at most `blocks` times; each
    // pass reads 64 bytes (blocks * 64 <= input.len()) and writes 48 bytes
    // into the capacity reserved above. `set_len` counts only blocks that
    // were fully written.
    unsafe {
        let lo = vld1q_u8_x4(NEON_DECODE.as_ptr());
        let hi = vld1q_u8_x4(NEON_DECODE.as_ptr().add(64));
        let sixty_four = vdupq_n_u8(64);

        let mut src = input.as_ptr();
        let mut dst = out.as_mut_ptr().add(out.len());

        let lookup = |c: uint8x16_t| {
            let v = vqtbl4q_u8(lo, c);
            vqtbx4q_u8(v, hi, vsubq_u8(c, sixty_four))
        };

        for _ in 0..blocks {
            let uint8x16x4_t(c0, c1, c2, c3) = vld4q_u8(src);

            let v0 = lookup(c0);
            let v1 = lookup(c1);
            let v2 = lookup(c2);
            let v3 = lookup(c3);

            let bad = vorrq_u8(
                vorrq_u8(vorrq_u8(v0, c0), vorrq_u8(v1, c1)),
                vorrq_u8(vorrq_u8(v2, c2), vorrq_u8(v3, c3)),
            );

            if vmaxvq_u8(bad) >= 0x80 {
                break;
            }

            let b0 = vorrq_u8(vshlq_n_u8::<2>(v0), vshrq_n_u8::<4>(v1));
            let b1 = vorrq_u8(vshlq_n_u8::<4>(v1), vshrq_n_u8::<2>(v2));
            let b2 = vorrq_u8(vshlq_n_u8::<6>(v2), v3);

            vst3q_u8(dst, uint8x16x3_t(b0, b1, b2));

            src = src.add(64);
            dst = dst.add(48);
            done += 1;
        }

        out.set_len(out.len() + done * 48);
    }

    done * 64
}

fn value(c: u8) -> Result<u32, DecodeError> {
    match DECODE[c as usize] {
        0xFFu8 => Err(DecodeError::InvalidChar(c as char)),
        v => Ok(v as u32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_three_bytes() {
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
    fn encode_with_padding() {
        for (plain, encoded) in CASES {
            assert_eq!(encode(plain.as_bytes()), *encoded);
        }
    }

    #[test]
    fn decode_valid() {
        for (plain, encoded) in CASES {
            assert_eq!(decode(encoded).unwrap(), plain.as_bytes());
        }
    }

    #[test]
    fn decode_errors() {
        assert_eq!(decode("Zm9"), Err(DecodeError::InvalidLength));
        assert_eq!(decode("Zm9*"), Err(DecodeError::InvalidChar('*')));
        assert!(decode("====").is_err());
        assert!(decode("Z=9v").is_err());
        assert!(decode("Zg==Zm9v").is_err());
    }

    #[test]
    fn round_trip() {
        let mut x: u32 = 0x1234_5678;
        let mut next_byte = || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as u8
        };

        for len in 0..=300usize {
            let data: Vec<u8> = (0..len).map(|_| next_byte()).collect();
            let encoded = encode(&data);

            assert_eq!(
                encoded.len(),
                len.div_ceil(3) * 4,
                "encoded length for len {len}"
            );
            assert_eq!(decode(&encoded).unwrap(), data, "round trip for len {len}");
        }
    }

    #[test]
    fn neon_matches_scalar() {
        let data: Vec<u8> = (0..1000u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();
        for len in 0..=data.len() {
            let mut expected = Vec::new();
            encode_scalar(&data[..len], &mut expected);
            assert_eq!(encode(&data[..len]).as_bytes(), expected, "len {len}");
        }
    }

    #[test]
    fn decode_neon_matches_scalar() {
        let data: Vec<u8> = (0..1000u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();
        for len in 0..=data.len() {
            let encoded = encode(&data[..len]);
            let mut expected = Vec::new();
            decode_scalar(encoded.as_bytes(), &mut expected).unwrap();
            assert_eq!(decode(&encoded).unwrap(), expected, "len {len}");
        }
    }

    #[test]
    fn decode_errors_inside_neon_blocks() {
        let data: Vec<u8> = (0..300u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 13) as u8)
            .collect();

        let encoded = encode(&data);
        for pos in [0, 1, 37, 63, 64, 100, 383, 384, 399] {
            for bad in [b'*', b'=', 0x80u8, 0xFF] {
                let mut bytes = encoded.clone().into_bytes();
                bytes[pos] = bad;
                let expected = if bad == b'=' {
                    // '=' at the very end is valid padding; elsewhere it is not.
                    let mut out = Vec::new();
                    decode_scalar(&bytes, &mut out).err()
                } else {
                    Some(DecodeError::InvalidChar(bad as char))
                };

                let got = match std::str::from_utf8(&bytes) {
                    Ok(s) => decode(s).err(),
                    Err(_) => {
                        let mut out = Vec::new();
                        #[cfg(target_arch = "aarch64")]
                        let done = decode_neon(&bytes, &mut out);
                        #[cfg(not(target_arch = "aarch64"))]
                        let done = 0;
                        decode_scalar(&bytes[done..], &mut out).err()
                    }
                };

                assert_eq!(got, expected, "pos {pos}, byte {bad:#x}");
            }
        }
    }
}
