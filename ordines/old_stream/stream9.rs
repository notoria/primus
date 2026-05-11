#![allow(dead_code)]
use std::cell::RefCell;
use std::fmt;
use std::fs;
use std::io;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Error {
    Permission,
    EndOfFile,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Permission => f.debug_tuple("permission").finish(),
            Error::EndOfFile => f.debug_tuple("end_of_file").finish(),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndOfStream {
    Not,
    At,
    Past,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StreamTy {
    Binary,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EofAction {
    Error,
    EofCode,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Read,
    Write(bool), // Can append?
}

#[derive(Debug, Clone)]
pub struct Cursor {
    // pub inner: io::Cursor<Vec<u8>>,
    pub inner: Rc<RefCell<io::Cursor<Vec<u8>>>>,
    pub mode: Mode,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

#[derive(Debug, Clone)]
pub struct File {
    pub inner: Rc<RefCell<fs::File>>,
    pub name: String,
    pub mode: Mode,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

#[derive(Debug, Clone)]
pub struct BoxedStream {
    pub stream: Box<Stream>,
    pub ty: StreamTy,
    pub reposition: bool,      // Questionable.
    pub eof_action: EofAction, // Questionable (Reset > EofCode > Error).
}

// To know in advance if Read or Write.
// Store Read/Write.
#[derive(Debug, Clone)]
pub enum Stream {
    BoxedStream(BoxedStream),
    Cursor(Cursor),
    File(File),
    Stdin,
    Stdout,
    Stderr,
}

impl Stream {
    pub fn mode(&self) -> Mode {
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.stream.mode(),
            Stream::Cursor(cursor) => cursor.mode,
            Stream::File(file) => file.mode,
            Stream::Stdin => Mode::Read,
            Stream::Stdout => Mode::Write(true),
            Stream::Stderr => Mode::Write(true),
        }
    }

    pub fn ty(&self) -> StreamTy {
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.ty,
            Stream::Cursor(cursor) => cursor.ty,
            Stream::File(file) => file.ty,
            Stream::Stdin => StreamTy::Text,
            Stream::Stdout => StreamTy::Text,
            Stream::Stderr => StreamTy::Text,
        }
    }

    pub fn eof_action(&self) -> EofAction {
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.eof_action,
            Stream::Cursor(cursor) => cursor.eof_action,
            Stream::File(file) => file.eof_action,
            Stream::Stdin => EofAction::Reset,
            Stream::Stdout => EofAction::Reset,
            Stream::Stderr => EofAction::Reset,
        }
    }

    pub fn position(&mut self) -> Option<u64> {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.stream.stream_position().ok()
            }
            Stream::Cursor(cursor) => {
                cursor.inner.borrow_mut().stream_position().ok()
            }
            Stream::File(file) => {
                file.inner.borrow_mut().stream_position().ok()
            }
            _ => None,
        }
    }

    pub fn end_of_stream(&self) -> EndOfStream {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.stream.end_of_stream()
            }
            Stream::Cursor(cursor) => cursor.end_of_stream,
            Stream::File(file) => file.end_of_stream,
            _ => EndOfStream::Not,
        }
    }

    pub fn set_end_of_stream(&mut self, eos: EndOfStream) {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.stream.set_end_of_stream(eos)
            }
            Stream::Cursor(cursor) => cursor.end_of_stream = eos,
            Stream::File(file) => file.end_of_stream = eos,
            _ => (),
        }
    }

    pub fn update_end_of_stream(&mut self) {
        use std::cmp::Ordering;

        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.stream.update_end_of_stream()
            }
            Stream::Cursor(cursor) => {
                let inner = cursor.inner.borrow();
                let pos = inner.position();
                let len = inner.get_ref().len();
                let eos = match pos.cmp(&(len as u64)) {
                    Ordering::Less => EndOfStream::Not,
                    Ordering::Equal => EndOfStream::At,
                    Ordering::Greater => EndOfStream::Past,
                };
                cursor.end_of_stream = eos;
            }
            Stream::File(file) => {
                let mut inner = file.inner.borrow_mut();
                let metadata = inner.metadata().unwrap();
                let pos = inner.seek(SeekFrom::Current(0));
                if let Ok(pos) = pos {
                    let eos = match pos.cmp(&metadata.len()) {
                        Ordering::Less => EndOfStream::Not,
                        Ordering::Equal => EndOfStream::At,
                        Ordering::Greater => EndOfStream::Past,
                    };
                    file.end_of_stream = eos;
                }
            }
            _ => (),
        }
    }

    pub fn reposition(&self) -> bool {
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.reposition,
            Stream::Cursor(cursor) => cursor.reposition,
            Stream::File(file) => file.reposition,
            _ => false,
        }
    }

    pub fn reset(&mut self) -> io::Result<u64> {
        match self.eof_action() {
            EofAction::Reset => (),
            _ => unreachable!(), // FIXME: Return an `Err`
        }
        let pos = SeekFrom::Start(0);
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.stream.seek(pos),
            Stream::Cursor(cursor) => cursor.inner.borrow_mut().seek(pos),
            Stream::File(file) => file.inner.borrow_mut().seek(pos),
            Stream::Stdin => unreachable!(),
            Stream::Stdout => unreachable!(),
            Stream::Stderr => unreachable!(),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        // The management of `EndOfStream` is done on the predicate.
        match self {
            /*
            Stream::BoxedStream(boxed_stream) => match boxed_stream.mode {
                Mode::Read => {
                    // Not the best implementation.
                    if buffer.len() > 0 {
                        buffer[0] = boxed_stream.stream.byte();
                        let result = boxed_stream.stream.read(&mut buffer[1..]);
                        let mut byte = '\x00';
                        match boxed_stream
                            .stream
                            .read(slice::from_mut(&mut byte))
                        {
                            Ok(0) => boxed_stream.stream.set_byte(None),
                            Ok(1) => boxed_stream.stream.set_byte(Some(bytes)),
                            Err(e) => return Err(e),
                        }
                        result
                    } else {
                        boxed_stream.stream.read(buffer)
                    }
                }
                Mode::Write(_) => unreachable!(),
            },
            // */
            Stream::BoxedStream(boxed_stream) => {
                match boxed_stream.stream.mode() {
                    Mode::Read => boxed_stream.stream.read(buffer),
                    Mode::Write(_) => unreachable!(),
                }
            }
            Stream::Cursor(cursor) => match cursor.mode {
                Mode::Read => cursor.inner.borrow_mut().read(buffer),
                Mode::Write(_) => unreachable!(),
            },
            Stream::File(file) => match file.mode {
                Mode::Read => file.inner.borrow_mut().read(buffer),
                Mode::Write(_) => unreachable!(),
            },
            Stream::Stdin => io::stdin().read(buffer),
            Stream::Stdout => unreachable!(),
            Stream::Stderr => unreachable!(),
        }
    }
}

/*
impl BufRead for Stream {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.stream.fill_buf()
            }
            Stream::Cursor(cursor) => match cursor.mode {
                Mode::Read => cursor.inner.borrow_mut().fill_buf(),
                Mode::Write(_) => unreachable!(),
            },
            Stream::File(file) => match file.mode {
                Mode::Read => file.inner.borrow_mut().fill_buf(),
                Mode::Write(_) => unreachable!(),
            },
            Stream::Stdin => io::stdin().lock().fill_buf(),
            Stream::Stdout => unreachable!(),
            Stream::Stderr => unreachable!(),
        }
    }

    fn consume(&mut self, amt: usize) {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.stream.consume(amt)
            }
            Stream::Cursor(cursor) => match cursor.mode {
                Mode::Read => cursor.inner.borrow_mut().consume(amt),
                Mode::Write(_) => unreachable!(),
            },
            Stream::File(file) => match file.mode {
                Mode::Read => file.inner.borrow_mut().consume(amt),
                Mode::Write(_) => unreachable!(),
            },
            Stream::Stdin => io::stdin().lock().consume(amt),
            Stream::Stdout => unreachable!(),
            Stream::Stderr => unreachable!(),
        }
    }
}
// */

impl Write for Stream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        // The management of `EndOfStream` is done on the predicate.
        match self {
            Stream::BoxedStream(boxed_stream) => {
                match boxed_stream.stream.mode() {
                    Mode::Write(_) => boxed_stream.stream.write(buffer),
                    Mode::Read => unreachable!(),
                }
            }
            Stream::Cursor(cursor) => match cursor.mode {
                Mode::Write(_) => cursor.inner.borrow_mut().write(buffer),
                Mode::Read => unreachable!(),
            },
            Stream::File(file) => match file.mode {
                Mode::Write(_) => file.inner.borrow_mut().write(buffer),
                Mode::Read => unreachable!(),
            },
            Stream::Stdin => unreachable!(),
            Stream::Stdout => io::stdout().write(buffer),
            Stream::Stderr => io::stderr().write(buffer),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                match boxed_stream.stream.mode() {
                    Mode::Write(_) => boxed_stream.stream.flush(),
                    Mode::Read => unreachable!(),
                }
            }
            Stream::Cursor(cursor) => match cursor.mode {
                Mode::Write(_) => cursor.inner.borrow_mut().flush(),
                Mode::Read => unreachable!(),
            },
            Stream::File(file) => match file.mode {
                Mode::Write(_) => file.inner.borrow_mut().flush(),
                Mode::Read => unreachable!(),
            },
            Stream::Stdin => unreachable!(),
            Stream::Stdout => io::stdout().flush(),
            Stream::Stderr => io::stderr().flush(),
        }
    }
}

impl Seek for Stream {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.stream.seek(pos),
            Stream::Cursor(cursor) => cursor.inner.borrow_mut().seek(pos),
            Stream::File(file) => file.inner.borrow_mut().seek(pos),
            Stream::Stdin => unreachable!(),
            Stream::Stdout => unreachable!(),
            Stream::Stderr => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Null;

impl Read for Null {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
}

impl Write for Null {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
