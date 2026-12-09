use std::io::{self, Read};

mod tui;
use tui::{Move, Pos, Tui};

fn main() -> io::Result<()> {
    let mut tui = Tui::new()?;

    run(&mut tui)
}

fn run(tui: &mut Tui) -> io::Result<()> {
    let mut pos: Pos = Pos { row: 0, col: 0 };
    let mut buf = [0u8; 64];
    loop {
        tui.sync_size()?;
        pos.clamp(tui.width, tui.height);

        // Build the next frame in `cells`, then diff it onto the terminal.
        tui.clear()?;
        tui.set(pos.row, pos.col, '@');
        tui.put_str(0, 0, "hello");
        tui.put_str(tui.height - 1, 0, "-- NORMAL --");
        tui.render()?;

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
