//! Raw-mode demo: shows the bytes each keypress sends. Press q to quit.
//!
//! Run with: cargo run --example raw_keys

use rustix::termios::{self, OptionalActions};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    // The terminal itself, even if stdin or stdout is redirected.
    let mut tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;

    // 1. Read the current settings and keep them for later.
    let original = termios::tcgetattr(&tty)?;

    // 2. Make a copy and switch the copy to raw mode.
    let mut raw = original.clone();
    raw.make_raw();

    // 3. Apply the raw settings.
    termios::tcsetattr(&tty, OptionalActions::Flush, &raw)?;

    let result = run(&mut tty);

    // 4. Put the original settings back, even if run() failed.
    termios::tcsetattr(&tty, OptionalActions::Flush, &original)?;
    result
}

fn run(tty: &mut File) -> io::Result<()> {
    // Raw mode turns off the \n -> \r\n translation, so write \r\n ourselves.
    write!(tty, "Raw mode on. Press keys, q to quit.\r\n")?;

    let mut buf = [0u8; 64];
    loop {
        // Blocks until at least one byte arrives. A key that sends several
        // bytes (like an arrow key) usually arrives in one read.
        let n = tty.read(&mut buf)?;
        let bytes = &buf[..n];

        let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let names: Vec<String> = bytes.iter().map(|&b| name(b)).collect();
        write!(tty, "{:<24} {}\r\n", hex.join(" "), names.join(" "))?;

        if bytes == b"q" {
            return Ok(());
        }
    }
}

/// A readable name for one byte.
fn name(b: u8) -> String {
    match b {
        0x1b => "ESC".to_string(),
        0x7f => "DEL".to_string(),
        // Ctrl+letter sends the letter's code minus 0x40: Ctrl-C is 0x03.
        0x00..=0x1f => format!("^{}", (b + 0x40) as char),
        0x20..=0x7e => (b as char).to_string(),
        _ => "(utf-8 byte)".to_string(),
    }
}
