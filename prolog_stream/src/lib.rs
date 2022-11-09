pub mod raw;
mod read;

pub use crate::read::BufReader4;

use std::cell::{Ref, RefCell, RefMut};
use std::error;
use std::fmt::{self, Debug, Display};
use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::Path;
use std::rc::Rc;
use std::str;

fn read_char<R: Read>(
    mut reader: io::Bytes<R>,
) -> Option<Result<char, io::Error>> {
    let mut buf = [0; 4];
    let mut len = 0;
    while len < 4 {
        match reader.next() {
            Some(Ok(byte)) => {
                buf[len] = byte;
                len += 1;
            }
            Some(Err(e)) => return Some(Err(e)),
            None => {
                if len == 0 {
                    return None;
                } else {
                    let kind = io::ErrorKind::UnexpectedEof;
                    let byte = buf[0];
                    let bad_err = BadUtf8Error { byte };
                    return Some(Err(io::Error::new(kind, bad_err)));
                }
            }
        }
        if let Ok(s) = str::from_utf8(&buf[..len]) {
            return s.chars().next().map(Ok);
        }
    }
    let byte = buf[0];
    let kind = io::ErrorKind::InvalidData;
    Some(Err(io::Error::new(kind, BadUtf8Error { byte })))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BadUtf8Error {
    byte: u8,
}

impl Display for BadUtf8Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bad UTF-8: {:?}", self.byte)
    }
}

impl error::Error for BadUtf8Error {}

// TODO: Finish or remove this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Error {
    EofAction(EofAction),
    NotAFile,
    ReadOnly,
    // EndOfFile,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // TODO: Do better.
            _ => f.debug_tuple("permission").finish(),
            // Error::EndOfFile => f.debug_tuple("end_of_file").finish(),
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
pub enum Type {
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
pub enum Kind {
    Cursor,
    File,
    Stdin,
    Stdout,
    Stderr,
}

#[derive(Debug, Clone)]
pub struct StreamOptions {
    name: Option<String>,
    read: bool,
    truncate: bool,
    append: bool,
    ty: Type,
    reposition: bool,
    eof_action: EofAction,
}

impl Default for StreamOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamOptions {
    pub fn new() -> StreamOptions {
        StreamOptions {
            name: None,
            read: false,
            truncate: false,
            append: false,
            ty: Type::Binary,
            reposition: false,
            eof_action: EofAction::EofCode,
        }
    }

    pub fn read(&mut self, read: bool) -> &mut StreamOptions {
        self.read = read;
        self
    }

    pub fn truncate(&mut self, truncate: bool) -> &mut StreamOptions {
        self.truncate = truncate;
        self
    }

    pub fn append(&mut self, append: bool) -> &mut StreamOptions {
        self.append = append;
        self
    }

    pub fn ty(&mut self, ty: Type) -> &mut StreamOptions {
        self.ty = ty;
        self
    }

    pub fn reposition(&mut self, reposition: bool) -> &mut StreamOptions {
        self.reposition = reposition;
        self
    }

    pub fn eof_action(&mut self, eof_action: EofAction) -> &mut StreamOptions {
        self.eof_action = eof_action;
        self
    }

    fn with_raw(&self, inner: raw::Stream) -> Stream {
        if !(self.read || self.truncate || self.append) {
            panic!("Attempt to create a stream without a mode");
        }
        let state = State {
            inner,
            eos: EndOfStream::Not,
        };
        let mut stream = Stream {
            state: Rc::new(RefCell::new(state)),
            name: self.name.clone(),
            read: self.read,
            truncate: self.truncate,
            append: self.append,
            ty: self.ty,
            reposition: self.reposition,
            eof_action: self.eof_action,
        };
        stream.update_end_of_stream();
        stream
    }

    pub fn open_file<P: AsRef<Path>>(
        &mut self,
        path: P,
    ) -> Result<Stream, io::Error> {
        let path = path.as_ref();
        self._open_file(path)
    }

    fn _open_file(&mut self, path: &Path) -> Result<Stream, io::Error> {
        let create_write = self.truncate | self.append;
        // Permission issue.
        match fs::metadata(path) {
            Ok(metadata) => {
                if !metadata.is_file() {
                    let kind = io::ErrorKind::PermissionDenied;
                    let err = Error::NotAFile;
                    // let err = "not a file";
                    return Err(io::Error::new(kind, err));
                }
                if create_write {
                    let permissions = metadata.permissions();
                    if permissions.readonly() {
                        let kind = io::ErrorKind::PermissionDenied;
                        let err = Error::ReadOnly;
                        // let err = "read only";
                        return Err(io::Error::new(kind, err));
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            e => panic!("{:?}", e),
        }
        match fs::OpenOptions::new()
            .read(self.read)
            .create(create_write)
            .write(create_write)
            .truncate(self.truncate)
            .append(self.append)
            .open(path)
        {
            Ok(file) => {
                self.name = path.to_str().map(|name| name.to_owned());
                Ok(self.with_raw(raw::Stream::File(file)))
            }
            // Resource issue.
            Err(e) => Err(e),
        }
    }

    pub fn open_with_bytes<B: Into<Vec<u8>>>(&self, bytes: B) -> Stream {
        let bytes = bytes.into();
        self._open_with_bytes(bytes)
    }

    fn _open_with_bytes(&self, mut bytes: Vec<u8>) -> Stream {
        if self.truncate {
            bytes.clear();
        }
        self.with_raw(raw::Stream::Cursor(io::Cursor::new(bytes)))
    }
}

#[derive(Debug)]
struct State {
    inner: raw::Stream,
    eos: EndOfStream,
}

#[derive(Debug, Clone)]
pub struct Stream {
    state: Rc<RefCell<State>>,
    name: Option<String>,
    // create: bool,   // create(true)
    // read: bool,     // read(true)
    // write: bool,    // write(true)
    // append: bool,   // write(true).append(true)
    // truncate: bool, // write(true).truncate(true)
    read: bool,     // read(true)
    truncate: bool, // create(true).write(true).truncate(true)
    append: bool,   // create(true).write(true).append(true)
    ty: Type,
    reposition: bool,
    eof_action: EofAction,
}

impl Stream {
    pub fn stdin() -> Stream {
        let file = unsafe { fs::File::from_raw_fd(io::stdin().as_raw_fd()) };
        let inner = BufReader4::new(file);
        let eof = false;
        StreamOptions::new()
            .read(true)
            .ty(Type::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .with_raw(raw::Stream::Stdin { inner, eof })
    }

    pub fn stdout() -> Stream {
        let file = unsafe { fs::File::from_raw_fd(io::stdout().as_raw_fd()) };
        let inner = io::BufWriter::with_capacity(1 << 13, file);
        StreamOptions::new()
            .append(true)
            .ty(Type::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .with_raw(raw::Stream::Stdout { inner })
    }

    pub fn stderr() -> Stream {
        let file = unsafe { fs::File::from_raw_fd(io::stderr().as_raw_fd()) };
        let inner = io::BufWriter::with_capacity(1 << 13, file);
        StreamOptions::new()
            .append(true)
            .ty(Type::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .with_raw(raw::Stream::Stderr { inner })
    }

    pub fn options() -> StreamOptions {
        StreamOptions::new()
    }

    pub fn kind(&self) -> Kind {
        match self.state.borrow().inner {
            raw::Stream::Cursor(_) => Kind::Cursor,
            raw::Stream::File(_) => Kind::File,
            raw::Stream::Stdin { .. } => Kind::Stdin,
            raw::Stream::Stdout { .. } => Kind::Stdout,
            raw::Stream::Stderr { .. } => Kind::Stderr,
        }
    }

    pub fn borrow_raw<'a>(&'a self) -> Ref<'a, raw::Stream> {
        Ref::map(self.state.borrow(), |state| &state.inner)
    }

    pub fn borrow_raw_mut<'a>(&'a self) -> RefMut<'a, raw::Stream> {
        RefMut::map(self.state.borrow_mut(), |state| &mut state.inner)
    }

    pub fn is_read(&self) -> bool {
        self.read
    }

    pub fn is_write(&self) -> bool {
        self.truncate | self.append
    }

    pub fn is_truncate(&self) -> bool {
        self.truncate
    }

    pub fn is_append(&self) -> bool {
        self.append
    }

    pub fn name(&self) -> Option<&str> {
        match &self.name {
            Some(s) => Some(s.as_str()),
            None => None,
        }
    }

    pub fn ty(&self) -> Type {
        self.ty
    }

    pub fn eof_action(&self) -> EofAction {
        self.eof_action
    }

    pub fn position(&mut self) -> Option<u64> {
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => Some(cursor.position()),
            raw::Stream::File(file) => file.seek(SeekFrom::Current(0)).ok(),
            _ => None,
        }
    }

    pub fn set_position(&mut self, pos: u64) -> io::Result<()> {
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => {
                cursor.set_position(pos)
                // let pos = SeekFrom::Start(0);
                // cursor.seek(pos)
            }
            raw::Stream::File(file) => {
                let _ = file.seek(SeekFrom::Start(pos))?;
            }
            _ => (),
        }
        Ok(())
    }

    pub fn end_of_stream(&self) -> EndOfStream {
        self.state.borrow().eos
    }

    pub fn set_end_of_stream(&mut self, eos: EndOfStream) {
        self.state.borrow_mut().eos = eos;
    }

    pub fn update_end_of_stream(&mut self) {
        use std::cmp::Ordering;

        let mut state = self.state.borrow_mut();
        match &mut state.inner {
            raw::Stream::Cursor(cursor) => {
                let pos = cursor.position();
                let len = cursor.get_ref().len();
                let eos = match pos.cmp(&(len as u64)) {
                    Ordering::Less => EndOfStream::Not,
                    Ordering::Equal => EndOfStream::At,
                    Ordering::Greater => EndOfStream::Past,
                };
                state.eos = eos;
            }
            raw::Stream::File(file) => {
                let metadata = file.metadata().unwrap();
                match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => {
                        let eos = match pos.cmp(&metadata.len()) {
                            Ordering::Less => EndOfStream::Not,
                            Ordering::Equal => EndOfStream::At,
                            Ordering::Greater => EndOfStream::Past,
                        };
                        state.eos = eos;
                    }
                    Err(_) => (), // Ignore this?
                }
            }
            raw::Stream::Stdin { eof, .. } => {
                if *eof {
                    state.eos = EndOfStream::At
                } else {
                    state.eos = EndOfStream::Not
                }
            }
            raw::Stream::Stdout { .. } | raw::Stream::Stderr { .. } => {
                state.eos = EndOfStream::Not
            }
        }
    }

    pub fn reposition(&self) -> bool {
        self.reposition
    }

    pub fn reset(&mut self) -> io::Result<()> {
        assert!(self.end_of_stream() == EndOfStream::Past);
        assert!(self.eof_action() == EofAction::Reset);
        self.set_position(0)?;
        self.update_end_of_stream();
        Ok(())
    }

    pub fn next_byte(&mut self) -> Option<io::Result<u8>> {
        assert!(self.is_read(), "The stream must be readable");
        // if !self.is_read() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Write(false);
        //     return Some(Err(io::Error::new(kind, Error::Mode(mode))));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => cursor.bytes().next(),
            raw::Stream::File(file) => file.bytes().next(),
            raw::Stream::Stdin { inner, eof } => {
                if *eof {
                    *eof = false;
                    None
                } else {
                    inner.next_byte()
                }
            }
            raw::Stream::Stdout { .. } => unreachable!(),
            raw::Stream::Stderr { .. } => unreachable!(),
        }
    }

    pub fn peek_byte(&mut self) -> Option<io::Result<u8>> {
        assert!(self.is_read(), "The stream must be readable");
        // if !self.is_read() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Write(false);
        //     return Some(Err(io::Error::new(kind, Error::Mode(mode))));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => {
                let pos = cursor.position() as usize;
                cursor.get_ref()[pos..].first().cloned().map(Ok)
            }
            raw::Stream::File(file) => {
                let pos = match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => pos,
                    Err(e) => return Some(Err(e)),
                };
                let option = file.bytes().next();
                // Ignore this error?
                let _ = file.seek(SeekFrom::Start(pos));
                option
            }
            raw::Stream::Stdin { inner, eof } => {
                if *eof {
                    None
                } else {
                    match inner.peek_byte() {
                        None => {
                            *eof = true;
                            None
                        }
                        option => option,
                    }
                }
            }
            raw::Stream::Stdout { .. } => unreachable!(),
            raw::Stream::Stderr { .. } => unreachable!(),
        }
    }

    pub fn next_char(&mut self) -> Option<io::Result<char>> {
        assert!(self.is_read(), "The stream must be readable");
        // if !self.is_read() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Write(false);
        //     return Some(Err(io::Error::new(kind, Error::Mode(mode))));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => {
                let pos = cursor.position();
                match read_char(cursor.bytes()) {
                    Some(Ok(c)) => Some(Ok(c)),
                    Some(Err(e)) => {
                        cursor.set_position(pos + 1);
                        Some(Err(e))
                    }
                    None => None,
                }
            }
            raw::Stream::File(file) => {
                let pos = match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => pos,
                    Err(e) => return Some(Err(e)),
                };
                match read_char(file.bytes()) {
                    Some(Ok(c)) => Some(Ok(c)),
                    Some(Err(e)) => {
                        // Ignore this error?
                        let _ = file.seek(SeekFrom::Start(pos + 1));
                        Some(Err(e))
                    }
                    None => None,
                }
            }
            raw::Stream::Stdin { inner, eof } => {
                if *eof {
                    *eof = false;
                    None
                } else {
                    inner.next_char()
                }
            }
            raw::Stream::Stdout { .. } => unreachable!(),
            raw::Stream::Stderr { .. } => unreachable!(),
        }
    }

    pub fn peek_char(&mut self) -> Option<io::Result<char>> {
        assert!(self.is_read(), "The stream must be readable");
        // if !self.is_read() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Write(false);
        //     return Some(Err(io::Error::new(kind, Error::Mode(mode))));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => {
                let pos = cursor.position();
                let option = read_char(cursor.bytes());
                cursor.set_position(pos);
                option
            }
            raw::Stream::File(file) => {
                let pos = match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => pos,
                    Err(e) => return Some(Err(e)),
                };
                let option = read_char(file.bytes());
                // Ignore this error?
                let _ = file.seek(SeekFrom::Start(pos));
                option
            }
            raw::Stream::Stdin { inner, eof } => {
                if *eof {
                    None
                } else {
                    match inner.peek_char() {
                        None => {
                            *eof = true;
                            None
                        }
                        option => option,
                    }
                }
            }
            raw::Stream::Stdout { .. } => unreachable!(),
            raw::Stream::Stderr { .. } => unreachable!(),
        }
    }

    pub fn close(&mut self) -> io::Result<()> {
        if self.is_write() {
            self.flush()?
        }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(_) => Ok(()),
            raw::Stream::File(file) => file.sync_all(),
            raw::Stream::Stdin { .. } => Ok(()),
            raw::Stream::Stdout { .. } => Ok(()),
            raw::Stream::Stderr { .. } => Ok(()),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        assert!(self.is_read(), "The stream must be readable");
        // if !self.is_read() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Write(false);
        //     return Err(io::Error::new(kind, Error::Mode(mode)));
        //     return Err(io::Error::new(kind, "input"));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => cursor.read(buf),
            raw::Stream::File(file) => file.read(buf),
            raw::Stream::Stdin { inner, eof } => {
                if *eof {
                    *eof = false;
                    Ok(0)
                } else {
                    inner.read(buf)
                }
            }
            raw::Stream::Stdout { .. } => unreachable!(),
            raw::Stream::Stderr { .. } => unreachable!(),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        assert!(self.is_write(), "The stream must be writable");
        // if !self.is_write() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Read;
        //     return Err(io::Error::new(kind, Error::Mode(mode)));
        //     return Err(io::Error::new(kind, "output"));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => {
                if self.append {
                    let pos = cursor.get_ref().len();
                    cursor.set_position(pos.try_into().unwrap());
                }
                cursor.write(buf)
            }
            raw::Stream::File(file) => file.write(buf),
            raw::Stream::Stdin { .. } => unreachable!(),
            raw::Stream::Stdout { inner } => inner.write(buf),
            raw::Stream::Stderr { inner } => inner.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        assert!(self.is_write(), "The stream must be writable");
        // if !self.is_write() {
        //     let kind = io::ErrorKind::PermissionDenied;
        //     let mode = Mode::Read;
        //     return Err(io::Error::new(kind, Error::Mode(mode)));
        //     return Err(io::Error::new(kind, "output"));
        // }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(cursor) => cursor.flush(),
            raw::Stream::File(file) => file.flush(),
            raw::Stream::Stdin { .. } => unreachable!(),
            raw::Stream::Stdout { inner } => inner.flush(),
            raw::Stream::Stderr { inner } => inner.flush(),
        }
    }
}
