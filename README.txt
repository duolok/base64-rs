base64-rs
=========

base64 encoder/decoder written from scratch in rust, for fun.
started as a simple scalar version and then I rewrote the hot loops with
arm neon simd to see how fast it can go on my mac.

no dependencies (criterion is only used for benchmarks).


build
-----

    cargo build --release

tests:

    cargo test


cli usage
---------

encode (default), reads the argument or stdin if there is no argument:

    cargo run --release -- foobar
    Zm9vYmFy

    printf 'hello' | cargo run --release
    aGVsbG8=

decode with -d / --decode:

    cargo run --release -- -d Zm9vYmFy
    foobar

bad input prints an error and exits with code 1:

    cargo run --release -- -d Zm9
    error: invalid base64 input: InvalidLength

note: echo adds a newline, so `echo hi | base64-rs` encodes "hi\n".
use printf if you dont want that. same as the system base64.


library usage
-------------

    use base64_rs::{decode, encode};

    let s = encode(b"foobar");          // "Zm9vYmFy"
    let bytes = decode(&s).unwrap();    // b"foobar"

decode returns Result<Vec<u8>, DecodeError>:

    InvalidLength    - input length is not a multiple of 4
    InvalidChar(c)   - character that is not in the base64 alphabet
    InvalidPadding   - '=' somewhere it shouldnt be


how it works
------------

scalar:
  - encode takes 3 bytes, makes a 24 bit number, splits it into four 6 bit
    indices and looks them up in the alphabet. '=' padding at the end.
  - decode uses a 256 entry lookup table (built at compile time) instead of
    a match on char ranges. the match was branchy and on random data the cpu
    kept mispredicting, decode got ~5x faster just from this.

neon (aarch64 only, everything else uses the scalar code):
  - encode does 48 bytes -> 64 chars per loop:
    vld3q_u8 splits the bytes into 3 registers, shifts/masks make the 4
    index registers, vqtbl4q_u8 does the alphabet lookup 16 at a time,
    vst4q_u8 interleaves and writes them straight into the output.
  - decode does 64 chars -> 48 bytes per loop:
    vld4q_u8 to split, two table lookups (vqtbl4q_u8 + vqtbx4q_u8) to cover
    the 128 ascii chars, then shifts and vst3q_u8.
  - error checking in neon is one OR of everything + vmaxvq_u8. if a block
    has anything bad in it, neon just stops and the scalar code takes over
    from that block, so the errors are exactly the same as the scalar version.
  - neon never touches the last 4 chars when decoding, padding can only be
    there and the scalar code already handles it.
  - leftover bytes that dont fill a whole block go through the scalar code.

all unsafe blocks have a SAFETY comment, clippy::undocumented_unsafe_blocks
is turned on so it complains if one is missing.


benchmarks
----------

    cargo bench
    cargo bench -- --baseline neon      # compare against saved numbers

apple silicon mac, on ac power, low power mode off. 1 MiB input:

                 first version    lookup table    neon
    encode       949 MiB/s        909 MiB/s       23.7 GiB/s
    decode       187 MiB/s        912 MiB/s       12.4 GiB/s

so ~25x faster encode and ~65x faster decode than where i started.
tiny inputs (16 bytes) are about the same as scalar since they dont fill
a single neon block.

if you benchmark on a laptop make sure low power mode is off and its
plugged in, otherwise numbers are all over the place (learned that one
the hard way).


tests
-----

  - known values for every padding case
  - error cases (length, bad char, padding in wrong places)
  - round trip for every length 0..300
  - neon vs scalar give the same output, encode and decode, lengths 0..1000
  - bad chars put inside neon blocks and on block edges still give the
    same error as scalar


todo (maybe)
------------

  - Display impl for DecodeError so the cli prints something nicer
  - accept line wrapped base64 in the cli (newlines in the middle)
  - x86 simd version (ssse3 / avx2), cant test it on my mac though
