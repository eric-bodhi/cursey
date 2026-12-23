use std::io::{self, Read};

mod tui;
use clap::Parser;
use tui::{Move, Pos, Tui};

mod buffer;

fn main() -> io::Result<()> {
    // Open before Tui::new so an error prints on the normal screen.
    let buffer = buffer::Buffer::open("test.cpp")?;
    let mut tui = Tui::new()?;

    run(&mut tui, &buffer)
}

fn run(tui: &mut Tui, buffer: &buffer::Buffer) -> io::Result<()> {
    let mut pos: Pos = Pos { row: 0, col: 0 };
    let mut buf = [0u8; 64];
    loop {
        tui.sync_size()?;
        pos.clamp(tui.width, tui.height);

        // Build the next frame in `cells`, then diff it onto the terminal.
        tui.clear()?;

        for (row, line) in (0..tui.height).zip(buffer.buffer.lines()) {
            tui.put_str(row, 0, line.chars());
        }

        let cursor_line = format!("{},{}", pos.row + 1, pos.col + 1);
        tui.put_str(tui.height - 1, 0, cursor_line.chars());
        tui.render(&pos)?;

        let n = tui.tty.read(&mut buf)?;
        match &buf[..n] {
            [b'h'] => pos.move_direction(Move::Left, tui.width, tui.height),
            [b'j'] => pos.move_direction(Move::Down, tui.width, tui.height),
            [b'k'] => pos.move_direction(Move::Up, tui.width, tui.height),
            [b'l'] => pos.move_direction(Move::Right, tui.width, tui.height),
            [b'q'] => return Ok(()),
            _ => {}
        }
    }
}
