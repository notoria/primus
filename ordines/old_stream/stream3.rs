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
    Write(bool),
}

// Seek cannot be implemented.
enum InnerStream {
    Read(Box<dyn BufRead>),
    Write(Box<dyn Write>), // Is append?
}

// BufRead?
impl Read for InnerStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            InnerStream::Read(reader) => reader.read(buffer),
            InnerStream::Write(_) => unreachable!(),
        }
    }
}

impl BufRead for InnerStream {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        match self {
            InnerStream::Read(reader) => reader.fill_buf(),
            InnerStream::Write(_) => unreachable!(),
        }
    }

    fn consume(&mut self, amt: usize) {
        match self {
            InnerStream::Read(reader) => reader.consume(amt),
            InnerStream::Write(_) => unreachable!(),
        }
    }
}

impl Write for InnerStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self {
            InnerStream::Write(writer) => writer.write(buffer),
            InnerStream::Read(_) => unreachable!(),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            InnerStream::Write(writer) => writer.flush(),
            InnerStream::Read(_) => unreachable!(),
        }
    }
}

#[derive(Clone)]
pub struct Stream {
    pub inner: Rc<RefCell<InnerStream>>,
    pub name: Option<String>,
    pub mode: Mode,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

impl Stream {
    pub fn stdin() -> Stream {
        let inner = InnerStream::Read(Box::new(BufReader::new(io::stdin())));
        Stream {
            inner: Rc::new(RefCell::new(inner)),
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn stdout() -> Stream {
        let inner = InnerStream::Write(Box::new(io::stdout()));
        Stream {
            inner: Rc::new(RefCell::new(inner)),
            name: None,
            mode: Mode::Write(true),
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn stderr() -> Stream {
        let inner = InnerStream::Write(Box::new(io::stderr()));
        Stream {
            inner: Rc::new(RefCell::new(inner)),
            name: None,
            mode: Mode::Write(true),
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn from_read<T: Read + 'static>(reader: T) -> Stream {
        let boxed_reader: Box<dyn Read> = Box::new(reader);
        let inner = InnerStream::Read(Box::new(BufReader::new(boxed_reader)));
        Stream {
            inner: Rc::new(RefCell::new(inner)),
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::EofCode,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn from_bufread<T: BufRead + 'static>(buf_reader: T) -> Stream {
        let inner = InnerStream::Read(Box::new(buf_reader));
        Stream {
            inner: Rc::new(RefCell::new(inner)),
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::EofCode,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn from_write<T: Write + 'static>(
        writer: T,
        is_append: bool,
    ) -> Stream {
        let inner = InnerStream::Write(Box::new(writer));
        Stream {
            inner: Rc::new(RefCell::new(inner)),
            name: None,
            mode: Mode::Write(is_append),
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::EofCode,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn ty(&self) -> StreamTy {
        self.ty
    }

    pub fn eof_action(&self) -> EofAction {
        self.eof_action
    }

    pub fn position(&mut self) -> Option<u64> {
        if self.reposition {
            self.inner.borrow_mut().stream_position().ok()
        } else {
            None
        }
    }

    pub fn end_of_stream(&self) -> EndOfStream {
        self.end_of_stream
    }

    pub fn set_end_of_stream(&mut self, eos: EndOfStream) {
        self.end_of_stream = eos;
    }

    pub fn reposition(&self) -> bool {
        self.reposition
    }

    pub fn reset(&mut self) -> io::Result<u64> {
        match self.eof_action {
            EofAction::Reset => (),
            _ => unreachable!(), // FIXME: Return an `Err`
        }
        let pos = SeekFrom::Start(0);
        self.inner.borrow_mut().seek(pos)
    }
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        // The management of `EndOfStream` is done on the predicate.
        self.read(buffer)
    }
}

impl Write for Stream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        // The management of `EndOfStream` is done on the predicate.
        self.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush()
    }
}

impl Seek for Stream {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.borrow_mut().seek(pos)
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
