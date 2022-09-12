#![feature(once_cell)]
mod raw;

use std::cell::RefCell;
use std::error;
use std::fmt::{self, Debug, Display};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, Cursor, Read, Seek, SeekFrom, Write};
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
        match str::from_utf8(&buf[..len]) {
            Ok(s) => return Some(Ok(s.chars().next().unwrap())),
            Err(_) => (),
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
        match OpenOptions::new()
            .read(self.read)
            .create(create_write)
            .write(create_write)
            .truncate(self.truncate)
            .append(self.append)
            .open(path)
        {
            Ok(file) => {
                self.name = match path.to_str() {
                    Some(name) => Some(name.to_owned()),
                    None => None,
                };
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
        self.with_raw(raw::Stream::Cursor(Cursor::new(bytes)))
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
        StreamOptions::new()
            .read(true)
            .ty(Type::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .with_raw(raw::Stream::Stdin)
    }

    pub fn stdout() -> Stream {
        StreamOptions::new()
            .append(true)
            .ty(Type::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .with_raw(raw::Stream::Stdout)
    }

    pub fn stderr() -> Stream {
        StreamOptions::new()
            .append(true)
            .ty(Type::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .with_raw(raw::Stream::Stderr)
    }

    pub fn options() -> StreamOptions {
        StreamOptions::new()
    }

    pub fn kind(&self) -> Kind {
        match self.state.borrow().inner {
            raw::Stream::Cursor(_) => Kind::Cursor,
            raw::Stream::File(_) => Kind::File,
            raw::Stream::Stdin => Kind::Stdin,
            raw::Stream::Stdout => Kind::Stdout,
            raw::Stream::Stderr => Kind::Stderr,
        }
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
            raw::Stream::Stdin | raw::Stream::Stdout | raw::Stream::Stderr => {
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
            raw::Stream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.next_byte()
            }
            raw::Stream::Stdout => unreachable!(),
            raw::Stream::Stderr => unreachable!(),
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
            raw::Stream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.peek_byte()
            }
            raw::Stream::Stdout => unreachable!(),
            raw::Stream::Stderr => unreachable!(),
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
            raw::Stream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.next_char()
            }
            raw::Stream::Stdout => unreachable!(),
            raw::Stream::Stderr => unreachable!(),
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
            raw::Stream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.peek_char()
            }
            raw::Stream::Stdout => unreachable!(),
            raw::Stream::Stderr => unreachable!(),
        }
    }

    pub fn close(&mut self) -> io::Result<()> {
        if self.is_write() {
            self.flush()?
        }
        match &mut self.state.borrow_mut().inner {
            raw::Stream::Cursor(_) => Ok(()),
            raw::Stream::File(file) => file.sync_all(),
            raw::Stream::Stdin => Ok(()),
            raw::Stream::Stdout => Ok(()),
            raw::Stream::Stderr => Ok(()),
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
            raw::Stream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.read(buf)
            }
            raw::Stream::Stdout => unreachable!(),
            raw::Stream::Stderr => unreachable!(),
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
            raw::Stream::Stdin => unreachable!(),
            raw::Stream::Stdout => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                handle.write(buf)
            }
            raw::Stream::Stderr => {
                let stderr = io::stderr();
                let mut handle = stderr.lock();
                handle.write(buf)
            }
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
            raw::Stream::Stdin => unreachable!(),
            raw::Stream::Stdout => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                handle.flush()
            }
            raw::Stream::Stderr => {
                let stderr = io::stderr();
                let mut handle = stderr.lock();
                handle.flush()
            }
        }
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Standard input.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#[derive(Debug)]
struct BufReader4<R> {
    buf: [u8; 4],
    len: u8,
    inner: R,
}

impl<R> BufReader4<R> {
    fn new(inner: R) -> BufReader4<R> {
        BufReader4 {
            buf: [0; 4],
            len: 0,
            inner,
        }
    }

    fn buffer(&self) -> &[u8] {
        &self.buf[..self.len as _]
    }

    fn capacity(&self) -> usize {
        self.buf.len()
    }
}

impl<R: Read> BufReader4<R> {
    fn next_byte(&mut self) -> Option<Result<u8, io::Error>> {
        match self.peek_byte() {
            Some(result) => {
                self._consume(1);
                Some(result)
            }
            None => None,
        }
    }

    fn peek_byte(&mut self) -> Option<Result<u8, io::Error>> {
        match self.fill_buf() {
            Ok(buffer) => match buffer.first().cloned() {
                Some(b) => Some(Ok(b)),
                None => None,
            },
            Err(e) => Some(Err(e)),
        }
    }

    fn next_char(&mut self) -> Option<Result<char, io::Error>> {
        match self.peek_char() {
            None => None,
            Some(Ok(c)) => {
                self._consume(c.len_utf8());
                Some(Ok(c))
            }
            Some(e) => {
                self._consume(1);
                Some(e)
            }
        }
    }

    fn peek_char(&mut self) -> Option<Result<char, io::Error>> {
        let mut bytes = (&mut self.inner).bytes();
        loop {
            if self.len != 0 {
                match str::from_utf8(&self.buf[..self.len as _]) {
                    Ok(s) => {
                        let c = s.chars().next().unwrap();
                        return Some(Ok(c));
                    }
                    Err(_) => (),
                }
            }
            if self.len >= 4 {
                break;
            }
            match bytes.next() {
                Some(Ok(byte)) => {
                    self.buf[self.len as usize] = byte;
                    self.len += 1;
                }
                Some(Err(e)) => return Some(Err(e)),
                None => {
                    if self.len == 0 {
                        return None;
                    } else {
                        let kind = io::ErrorKind::UnexpectedEof;
                        let byte = self.buf[0];
                        let bad_err = BadUtf8Error { byte };
                        return Some(Err(io::Error::new(kind, bad_err)));
                    }
                }
            }
        }
        let byte = self.buf[0];
        let kind = io::ErrorKind::InvalidData;
        Some(Err(io::Error::new(kind, BadUtf8Error { byte })))
    }

    fn _consume(&mut self, amt: usize) {
        if amt >= self.len as _ {
            self.len = 0;
        } else {
            self.len -= amt as u8;
            self.buf.rotate_left(amt);
        }
    }
}

impl<R: Read> Read for BufReader4<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.len == 0 && buf.len() >= 4 {
            return self.inner.read(buf);
        }
        let nread = {
            let mut rem = self.fill_buf()?;
            rem.read(buf)?
        };
        self._consume(nread);
        Ok(nread)
    }
}

impl<R: Read> BufRead for BufReader4<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.len == 0 {
            self.len = self.inner.read(&mut self.buf)?.try_into().unwrap();
        }
        Ok(&self.buf[..self.len as _])
    }

    fn consume(&mut self, amt: usize) {
        self._consume(amt)
    }
}

use std::io::IoSliceMut;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub struct StdinLock<'a> {
    inner: MutexGuard<'a, BufReader4<File>>,
}

impl fmt::Debug for StdinLock<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StdinLock").finish_non_exhaustive()
    }
}

impl<'a> StdinLock<'a> {
    pub fn buffer(&self) -> &[u8] {
        self.inner.buffer()
    }

    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    pub fn next_byte(&mut self) -> Option<Result<u8, io::Error>> {
        self.inner.next_byte()
    }

    pub fn peek_byte(&mut self) -> Option<Result<u8, io::Error>> {
        self.inner.peek_byte()
    }

    pub fn next_char(&mut self) -> Option<Result<char, io::Error>> {
        self.inner.next_char()
    }

    pub fn peek_char(&mut self) -> Option<Result<char, io::Error>> {
        self.inner.peek_char()
    }
}

impl Read for StdinLock<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }

    fn read_vectored(
        &mut self,
        bufs: &mut [IoSliceMut<'_>],
    ) -> io::Result<usize> {
        self.inner.read_vectored(bufs)
    }

    // #[inline]
    // fn is_read_vectored(&self) -> bool {
    //     self.inner.is_read_vectored()
    // }

    // #[inline]
    // unsafe fn initializer(&self) -> Initializer {
    //     Initializer::nop()
    // }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.inner.read_to_end(buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        self.inner.read_to_string(buf)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.inner.read_exact(buf)
    }
}

impl BufRead for StdinLock<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.inner.fill_buf()
    }

    fn consume(&mut self, n: usize) {
        self.inner.consume(n)
    }

    fn read_until(&mut self, byte: u8, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.inner.read_until(byte, buf)
    }

    fn read_line(&mut self, buf: &mut String) -> io::Result<usize> {
        self.inner.read_line(buf)
    }
}

pub struct Stdin {
    inner: &'static Mutex<BufReader4<File>>,
}

impl fmt::Debug for Stdin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stdin").finish_non_exhaustive()
    }
}

impl Stdin {
    pub fn lock(&self) -> StdinLock<'_> {
        StdinLock {
            inner: self.inner.lock().unwrap_or_else(|e| e.into_inner()),
        }
    }
}

impl Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.lock().read(buf)
    }

    fn read_vectored(
        &mut self,
        bufs: &mut [IoSliceMut<'_>],
    ) -> io::Result<usize> {
        self.lock().read_vectored(bufs)
    }

    // #[inline]
    // fn is_read_vectored(&self) -> bool {
    //     self.lock().is_read_vectored()
    // }

    // #[inline]
    // unsafe fn initializer(&self) -> Initializer {
    //     Initializer::nop()
    // }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.lock().read_to_end(buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        self.lock().read_to_string(buf)
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> io::Result<()> {
        self.lock().read_exact(buf)
    }
}

// TODO: Try `parking_lot`.
pub fn stdin() -> Stdin {
    static INSTANCE: OnceLock<Mutex<BufReader4<File>>> = OnceLock::new();
    let inner = INSTANCE.get_or_init(|| {
        // TODO: Handle other systems.
        let stdin = File::open("/dev/stdin").unwrap();
        Mutex::new(BufReader4::new(stdin))
    });
    Stdin { inner }
}
