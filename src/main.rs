use rustix::termios::{self, OptionalActions, Termios, Winsize};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut tui = Tui::new()?;

    run(&mut tui.tty)
}

fn run(tty: &mut File) -> io::Result<()> {
    let mut pos: Pos = Pos { row: 0, col: 0 };
    let mut buf = [0u8; 64];
    loop {
        write!(tty, "\x1b[{};{}H@", pos.row + 1, pos.col + 1)?;
        let terminal_size = termios::tcgetwinsize(&tty)?;
        let n = tty.read(&mut buf)?;
        let bytes = &buf[..n];

        let old_pos: Pos = pos.clone();

        write!(tty, "\x1b[{};{}H ", old_pos.row + 1, old_pos.col + 1)?;
        match bytes {
            [b'h'] => pos.move_direction(Move::Left, &terminal_size),
            [b'j'] => pos.move_direction(Move::Down, &terminal_size),
            [b'k'] => pos.move_direction(Move::Up, &terminal_size),
            [b'l'] => pos.move_direction(Move::Right, &terminal_size),
            [b'q'] => return Ok(()),
            _ => {}
        }
    }
}

struct Tui {
    tty: File,
    frame: Vec<u8>, // stack gets cleared every frame
    cells: Vec<char>,
    original: Termios,
}

impl Tui {
    pub fn new() -> io::Result<Self> {
        let tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
        let original = termios::tcgetattr(&tty)?;

        let mut raw = original.clone();
        raw.make_raw();
        termios::tcsetattr(&tty, OptionalActions::Flush, &raw)?;

        write!(&tty, "\x1b[?1049h\x1b[?25l\x1b[2J")?; // alt screen, hide cursor, clear

        Ok(Tui {
            tty,
            frame: Vec::new(),
            cells: Vec::new(),
            original,
        })
    }
}
impl Drop for Tui {
    fn drop(&mut self) {
        let _ = write!(self.tty, "\x1b[?25h\x1b[?1049l"); // show cursor, leave alt screen
        let _ = termios::tcsetattr(
            &self.tty,
            OptionalActions::Flush,
            &self.original,
        );
    }
}
enum Move {
    Left,
    Down,
    Up,
    Right,
}

#[derive(Clone)]
struct Pos {
    row: u16,
    col: u16,
}

impl Pos {
    pub fn move_direction(&mut self, direction: Move, size: &Winsize) {
        match direction {
            Move::Left => self.col = self.col.saturating_sub(1),
            Move::Right => self.col = (self.col + 1).min(size.ws_col - 1),
            Move::Up => self.row = self.row.saturating_sub(1),
            Move::Down => self.row = (self.row + 1).min(size.ws_row - 1),
        }
    }
}
