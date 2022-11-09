use crate::BufReader4;

use std::fs;
use std::io;

#[derive(Debug)]
pub enum Stream {
    Cursor(io::Cursor<Vec<u8>>),
    File(fs::File),
    Stdin {
        inner: BufReader4<fs::File>,
        eof: bool,
    },
    Stdout {
        inner: io::BufWriter<fs::File>,
    },
    Stderr {
        inner: io::BufWriter<fs::File>,
    },
}
