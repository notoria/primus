use prolog_parser::Sym;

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
    pub inner: io::Cursor<Vec<u8>>,
    pub mode: Mode,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

#[derive(Debug)]
enum InnerFile {
    Read(BufReader<fs::File>),
    Write(fs::File),
}

impl Read for InnerFile {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            InnerFile::Read(file) => file.read(buffer),
            InnerFile::Write(_) => unreachable!(),
        }
    }
}

impl Write for InnerFile {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self {
            InnerFile::Write(file) => file.write(buffer),
            InnerFile::Read(_) => unreachable!(),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            InnerFile::Write(file) => file.flush(),
            InnerFile::Read(_) => unreachable!(),
        }
    }
}

impl Seek for InnerFile {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        match self {
            InnerFile::Write(file) => file.seek(pos),
            InnerFile::Read(file) => file.seek(pos),
        }
    }
}

impl BufRead for InnerFile {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        match self {
            InnerFile::Read(file) => file.fill_buf(),
            InnerFile::Write(_) => unreachable!(),
        }
    }

    fn consume(&mut self, amt: usize) {
        match self {
            InnerFile::Read(file) => file.consume(amt),
            InnerFile::Write(_) => unreachable!(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct File {
    inner: Rc<RefCell<InnerFile>>,
    pub name: String,
    pub mode: Mode,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

impl File {
    pub fn new(file: fs::File, mode: Mode) -> File {
        let inner;
        match mode {
            Mode::Read => inner = InnerFile::Read(BufReader::new(file)),
            Mode::Write(_) => inner = InnerFile::Write(file),
        }
        File {
            inner: Rc::new(RefCell::new(inner)),
            name: String::new(),
            mode,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::EofCode,
            end_of_stream: EndOfStream::Not,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BoxedStream {
    pub stream: Box<Stream>,
    pub ty: StreamTy,
    pub reposition: bool,      // Questionable.
    pub eof_action: EofAction, // Questionable (Reset > EofCode > Error).
    pub end_of_stream: EndOfStream,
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
                if boxed_stream.reposition {
                    boxed_stream.stream.stream_position().ok()
                } else {
                    None
                }
            }
            Stream::Cursor(cursor) => {
                if cursor.reposition {
                    cursor.inner.stream_position().ok()
                } else {
                    None
                }
            }
            Stream::File(file) => {
                if file.reposition {
                    file.inner.borrow_mut().stream_position().ok()
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn end_of_stream(&self) -> EndOfStream {
        match self {
            Stream::BoxedStream(boxed_stream) => boxed_stream.end_of_stream,
            Stream::Cursor(cursor) => cursor.end_of_stream,
            Stream::File(file) => file.end_of_stream,
            _ => EndOfStream::Not,
        }
    }

    pub fn set_end_of_stream(&mut self, eos: EndOfStream) {
        match self {
            Stream::BoxedStream(boxed_stream) => {
                boxed_stream.end_of_stream = eos
            }
            Stream::Cursor(cursor) => cursor.end_of_stream = eos,
            Stream::File(file) => file.end_of_stream = eos,
            _ => unreachable!(),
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
            Stream::Cursor(cursor) => cursor.inner.seek(pos),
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
                Mode::Read => cursor.inner.read(buffer),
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
                Mode::Read => cursor.inner.fill_buf(),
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
                Mode::Read => cursor.inner.consume(amt),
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
                Mode::Write(_) => cursor.inner.write(buffer),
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
                Mode::Write(_) => cursor.inner.flush(),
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
            Stream::Cursor(cursor) => cursor.inner.seek(pos),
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
