use ropey::Rope;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

pub struct Buffer {
    pub buffer: Rope,
    path: Option<PathBuf>, // None for a buffer not yet saved to a file
}

impl Buffer {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let reader = BufReader::new(File::open(path)?);
        let buffer = Rope::from_reader(reader)?;
        Ok(Buffer {
            buffer,
            path: Some(path.to_path_buf()),
        })
    }
}
