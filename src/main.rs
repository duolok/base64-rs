use base64_rs::{decode, encode};
use std::io::{self, Read, Write};
use std::process;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let (decode_mode, rest) = match args.first().map(String::as_str) {
        Some("-d") | Some("--decode") => (true, &args[1..]),
        Some("-h") | Some("--help") => {
            eprintln!("usage: base64-rs [-d] [INPUT]\n\nReads stdin when INPUT is omitted.");
            return;
        }
        _ => (false, &args[..]),
    };

    let input: Vec<u8> = match rest.first() {
        Some(arg) => arg.as_bytes().to_vec(),
        None => {
            let mut buf = Vec::new();
            io::stdin().read_to_end(&mut buf).unwrap_or_else(|e| {
                eprintln!("error reading stdin: {e}");
                process::exit(1);
            });
            buf
        }
    };

    if decode_mode {
        let text = String::from_utf8_lossy(&input);
        match decode(text.trim()) {
            Ok(bytes) => {
                io::stdout()
                    .write_all(&bytes)
                    .expect("failed to write stdout");
            }
            Err(e) => {
                eprintln!("error: invalid base64 input: {e:?}");
                process::exit(1);
            }
        }
    } else {
        println!("{}", encode(&input));
    }
}
