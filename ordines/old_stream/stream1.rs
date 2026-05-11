use prolog_parser::Sym;

use std::cell::RefCell;
use std::fmt;
use std::fs;
use std::io;
use std::io::{Read, Seek, SeekFrom, Write};
use std::rc::Rc;

// Take Read or Write and handle everything from there.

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

// impl io::Error for Error {
//     fn source(&self) -> Option<&(dyn Error + 'static)> {
//         Some(
//     }
// }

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
    Write(bool), // Is append?
}

/*
#[derive(Clone)]
enum InnerStream {
    Read(Rc<RefCell<Box<dyn Read>>>),
    Write(Rc<RefCell<Box<dyn Write>>>, bool), // Can append?
}

impl InnerStream {
    fn mode(&self) -> Mode {
        match self {
            InnerStream::Read(..) => Mode::Read,
            InnerStream::Write(.., false) => Mode::Write,
            InnerStream::Write(.., true) => Mode::Append,
        }
    }
}
// */

pub trait Stream: fmt::Debug + Read + Write {
    fn mode(&self) -> Mode;
    fn ty(&self) -> StreamTy;
    fn end_of_stream(&self) -> EndOfStream;
    fn eof_action(&self) -> EofAction;
    // This method requires the trait to be `Sized` which isn't good.
    // fn try_clone(&self) -> Result<Self, Box<dyn std::error::Error>>;

    fn reposition(&self) -> bool {
        false
    }

    fn file_name<'a>(&'a self) -> Option<&'a str> {
        None
    }

    fn dyn_read<'a>(&'a mut self) -> Option<Box<dyn Read + 'a>> {
        None
    }

    fn dyn_write<'a>(&'a mut self) -> Option<Box<dyn Write + 'a>> {
        None
    }

    fn close(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/*
pub enum Stream {
    Cursor(io::Cursor<String>),
    File(fs::File),
    Stdin,
    Stdout,
    Stderr,
    Stream(Box<Stream>),
    // BoxedStream(BoxedStream),
}

pub struct BoxedStream {
    pub stream: Box<Stream>,
}
// */

//*
#[derive(Debug)]
pub struct BoxedStream {
    pub boxed_stream: Box<dyn Stream>,
    pub mode: Mode, // Changeable?
    pub ty: StreamTy, // Changeable.
    pub eof_action: EofAction, // Changeable?
    pub end_of_stream: EndOfStream, // Changeable?
    pub reposition: bool, // Changeable?
}

impl Read for BoxedStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.boxed_stream.dyn_read().unwrap().read(buffer)
    }
}

impl Write for BoxedStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Stream for BoxedStream {
    fn mode(&self) -> Mode {
        self.mode
    }

    fn ty(&self) -> StreamTy {
        self.ty
    }

    fn eof_action(&self) -> EofAction {
        self.eof_action
    }

    fn end_of_stream(&self) -> EndOfStream {
        self.end_of_stream
    }

    fn dyn_read<'a>(&'a mut self) -> Option<Box<dyn Read + 'a>> {
        match self.mode {
            Mode::Read => Some(Box::new(self)),
            _ => None,
        }
    }

    fn dyn_write<'a>(&'a mut self) -> Option<Box<dyn Write + 'a>> {
        match self.mode {
            Mode::Write(_) => Some(Box::new(self)),
            _ => None,
        }
    }
}
// */

#[derive(Debug)]
pub struct Stdin;

impl Read for Stdin {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        io::stdin().read(buffer)
    }
}

impl Write for Stdin {
    fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
        unreachable!()
    }

    fn flush(&mut self) -> io::Result<()> {
        unreachable!()
    }
}

impl Stream for Stdin {
    fn mode(&self) -> Mode {
        Mode::Read
    }

    fn ty(&self) -> StreamTy {
        StreamTy::Text
    }

    fn end_of_stream(&self) -> EndOfStream {
        EndOfStream::Not
    }

    fn eof_action(&self) -> EofAction {
        EofAction::Reset
    }

    // fn try_clone(&self) -> Result<Self, Box<dyn std::error::Error>> {
    //     Ok(Stdin)
    // }

    fn dyn_read<'a>(&'a mut self) -> Option<Box<dyn Read + 'a>> {
        Some(Box::new(io::stdin()))
    }
}

#[derive(Debug)]
pub struct Stdout;

impl Read for Stdout {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        unreachable!()
    }
}

impl Write for Stdout {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        io::stdout().write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::stdout().flush()
    }
}

impl Stream for Stdout {
    fn mode(&self) -> Mode {
        Mode::Write(true)
    }

    fn ty(&self) -> StreamTy {
        StreamTy::Text
    }

    fn end_of_stream(&self) -> EndOfStream {
        EndOfStream::Not
    }

    fn eof_action(&self) -> EofAction {
        EofAction::Reset
    }

    // fn try_clone(&self) -> Result<Self, Box<dyn std::error::Error>> {
    //     Ok(Stdout)
    // }

    fn dyn_write<'a>(&'a mut self) -> Option<Box<dyn Write + 'a>> {
        Some(Box::new(io::stdout()))
    }

    fn close(&mut self) -> io::Result<()> {
        self.flush()
    }
}

#[derive(Debug)]
pub struct Stderr;

impl Read for Stderr {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        unreachable!()
    }
}

impl Write for Stderr {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        io::stdout().write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::stdout().flush()
    }
}

impl Stream for Stderr {
    fn mode(&self) -> Mode {
        Mode::Write(true)
    }

    fn ty(&self) -> StreamTy {
        StreamTy::Text
    }

    fn end_of_stream(&self) -> EndOfStream {
        EndOfStream::Not
    }

    fn eof_action(&self) -> EofAction {
        EofAction::Reset
    }

    // fn try_clone(&self) -> Result<Self, Box<dyn std::error::Error>> {
    //     Ok(Stderr)
    // }

    fn dyn_write<'a>(&'a mut self) -> Option<Box<dyn Write + 'a>> {
        Some(Box::new(io::stderr()))
    }

    fn close(&mut self) -> io::Result<()> {
        self.flush()
    }
}

#[derive(Debug)]
pub struct File {
    pub file: fs::File,
    pub name: String,
    pub mode: Mode,
    pub ty: StreamTy,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

impl Read for File {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.end_of_stream {
            EndOfStream::Not => (),
            EndOfStream::At => {
                self.end_of_stream = EndOfStream::Past;
                return Ok(0);
            }
            EndOfStream::Past => match self.eof_action {
                EofAction::Error => {
                    let kind = io::ErrorKind::Other;
                    let err = Error::Permission;
                    return Err(io::Error::new(kind, err));
                }
                EofAction::EofCode => {
                    let kind = io::ErrorKind::Other;
                    let err = Error::EndOfFile;
                    return Err(io::Error::new(kind, err));
                }
                EofAction::Reset => {
                    let _ = self.file.seek(SeekFrom::Start(0))?;
                }
            },
        }
        // FIXME: use `read_exact`.
        match self.file.read(buffer) {
            Ok(0) => {
                self.end_of_stream = match self.end_of_stream {
                    EndOfStream::Not => EndOfStream::At,
                    EndOfStream::At => EndOfStream::Past,
                    eof => eof,
                };
                Ok(0)
            }
            Ok(n) => Ok(n),
            Err(e) => Err(e),
        }
    }
}

impl Write for File {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self.end_of_stream {
            EndOfStream::Not => (),
            EndOfStream::At => {
                self.end_of_stream = EndOfStream::Past;
                return Ok(0);
            }
            EndOfStream::Past => match self.eof_action {
                EofAction::Error => {
                    let kind = io::ErrorKind::Other;
                    let err = Error::Permission;
                    return Err(io::Error::new(kind, err));
                }
                EofAction::EofCode => {
                    let kind = io::ErrorKind::Other;
                    let err = Error::EndOfFile;
                    return Err(io::Error::new(kind, err));
                }
                EofAction::Reset => {
                    let _ = self.file.seek(SeekFrom::Start(0))?;
                }
            },
        }
        // FIXME: use `write_exact`.
        match self.file.write(buffer) {
            Ok(0) => {
                self.end_of_stream = match self.end_of_stream {
                    EndOfStream::Not => EndOfStream::At,
                    EndOfStream::At => EndOfStream::Past,
                    eof => eof,
                };
                Ok(0)
            }
            Ok(n) => Ok(n),
            Err(e) => Err(e),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

//*
impl Stream for File {
    fn mode(&self) -> Mode {
        self.mode
    }

    fn ty(&self) -> StreamTy {
        self.ty
    }

    fn end_of_stream(&self) -> EndOfStream {
        self.end_of_stream
    }

    fn eof_action(&self) -> EofAction {
        self.eof_action
    }

    fn file_name<'a>(&'a self) -> Option<&'a str> {
        Some(self.name.as_str())
    }

    /*
    fn try_clone(&self) -> Result<Self, Box<dyn std::error::Error>> {
        let file = self.file.try_clone()?;
        let file = File {
            file,
            name: self.name.clone(),
            mode: self.mode.clone(),
            ty: self.ty.clone(),
            eof_action: self.eof_action.clone(),
            end_of_stream: self.end_of_stream.clone(),
        };
        Ok(file)
    }
    // */

    fn dyn_read<'a>(&'a mut self) -> Option<Box<dyn Read + 'a>> {
        match self.mode {
            Mode::Read => Some(Box::new(&self.file)),
            _ => None,
        }
    }

    fn dyn_write<'a>(&'a mut self) -> Option<Box<dyn Write + 'a>> {
        match self.mode {
            Mode::Write(_) => Some(Box::new(&self.file)),
            _ => None,
        }
    }

    fn close(&mut self) -> io::Result<()> {
        if let Mode::Write(_) = self.mode {
            self.flush()
        } else {
            Ok(())
        }
    }
}
// */

/*
pub struct Stream2<'sym> {
    inner: InnerStream,
    mode: Mode,
    ty: StreamTy,
    eof_action: EofAction,
    reposition: Option<bool>,
    file_name: Option<Sym<'sym>>,
    end_of_stream: EndOfStream,
}

impl<'sym> Read for Stream<'sym> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match &mut self.inner {
            InnerStream::Read(stream) => stream.borrow_mut().read(buffer),
            InnerStream::Write(stream, ..) => unreachable!(),
        }
    }
}

impl<'sym> Write for Stream<'sym> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match &mut self.inner {
            InnerStream::Write(stream, ..) => stream.borrow_mut().write(buffer),
            InnerStream::Read(stream) => unreachable!(),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match &mut self.inner {
            InnerStream::Write(stream, ..) => stream.borrow_mut().flush(),
            InnerStream::Read(stream) => unreachable!(),
        }
    }
}

impl<'sym> fmt::Debug for Stream<'sym> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stream")
            .field("mode", &self.mode)
            .field("ty", &self.ty)
            .field("eof_action", &self.eof_action)
            .field("reposition", &self.reposition)
            .field("file_name", &self.file_name)
            .finish()
    }
}
// */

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
