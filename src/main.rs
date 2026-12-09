use rustix::termios::{self, OptionalActions, Termios};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};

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
        tui.cells.fill(' ');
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

/// Never a real cell value; marks a `prev` cell as "unknown, must redraw".
const DIRTY: char = '\0';

struct Tui {
    tty: File,
    frame: Vec<u8>, // escape-sequence bytes for one frame; cleared (not freed) each frame
    cells: Vec<char>, // screen we want, width*height, index = row*width + col
    prev: Vec<char>, // screen the terminal currently shows
    width: u16,
    height: u16,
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

        let mut tui = Tui {
            tty,
            frame: Vec::new(),
            cells: Vec::new(),
            prev: Vec::new(),
            width: 0,
            height: 0,
            original,
        };
        tui.sync_size()?;
        Ok(tui)
    }

    /// Re-reads the terminal size; on change, reallocates the grids and forces a full redraw.
    pub fn sync_size(&mut self) -> io::Result<()> {
        let ws = termios::tcgetwinsize(&self.tty)?;
        if ws.ws_col == self.width && ws.ws_row == self.height {
            return Ok(());
        }
        self.width = ws.ws_col;
        self.height = ws.ws_row;
        let len = self.width as usize * self.height as usize;
        self.cells.clear();
        self.cells.resize(len, ' ');
        self.prev.clear();
        self.prev.resize(len, DIRTY);
        self.tty.write_all(b"\x1b[2J")?; // old contents are garbage after a resize
        Ok(())
    }

    pub fn set(&mut self, row: u16, col: u16, ch: char) {
        if row < self.height && col < self.width {
            self.cells[row as usize * self.width as usize + col as usize] = ch;
        }
    }

    /// Emits only the cells that differ from `prev`, as a single write.
    pub fn render(&mut self) -> io::Result<()> {
        self.frame.clear();
        let width = self.width as usize;
        // Where the terminal cursor will be after the last byte we emitted.
        let mut cursor: Option<usize> = None;

        for (i, (&new, old)) in
            self.cells.iter().zip(self.prev.iter_mut()).enumerate()
        {
            if new == *old {
                continue;
            }
            // Writing a char advances the cursor, so skip the move for consecutive cells.
            if cursor != Some(i) {
                write!(
                    self.frame,
                    "\x1b[{};{}H",
                    i / width + 1,
                    i % width + 1
                )?;
            }
            let mut utf8 = [0u8; 4];
            self.frame
                .extend_from_slice(new.encode_utf8(&mut utf8).as_bytes());
            *old = new;
            // At the end of a row the cursor doesn't wrap to the next one predictably.
            cursor = if (i + 1) % width == 0 {
                None
            } else {
                Some(i + 1)
            };
        }

        if !self.frame.is_empty() {
            self.tty.write_all(&self.frame)?;
        }
        Ok(())
    }

    pub fn clear(&mut self) -> io::Result<()> {
        self.cells.fill(' ');
        Ok(())
    }

    pub fn put_str(&mut self, row: u16, col: u16, text: &str) -> u16 {
        if row >= self.height {
            return col;
        }

        let width = self.width as usize;
        let start = row as usize * width;
        let mut c = col as usize;

        for ch in text.chars() {
            if c >= width {
                break;
            }

            let ch = if ch.is_control() { ' ' } else { ch };
            self.cells[start + c] = ch;
            c += 1;
        }

        c as u16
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
    pub fn move_direction(&mut self, direction: Move, width: u16, height: u16) {
        match direction {
            Move::Left => self.col = self.col.saturating_sub(1),
            Move::Right => {
                self.col = (self.col + 1).min(width.saturating_sub(1))
            }
            Move::Up => self.row = self.row.saturating_sub(1),
            Move::Down => {
                self.row = (self.row + 1).min(height.saturating_sub(1))
            }
        }
    }

    pub fn clamp(&mut self, width: u16, height: u16) {
        self.col = self.col.min(width.saturating_sub(1));
        self.row = self.row.min(height.saturating_sub(1));
    }
}
