use std::fs::File;
use std::io::Cursor;

#[derive(Debug)]
pub enum Stream {
    Cursor(Cursor<Vec<u8>>),
    File(File),
    Stdin,
    Stdout,
    Stderr,
}
