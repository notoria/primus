#![feature(once_cell)]
use std::cell::RefCell;
use std::error;
use std::fmt::{self, Debug, Display};
use std::fs::File;
use std::io::{self, BufRead, Cursor, Read, Seek, SeekFrom, Write};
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
    Mode(Mode),
    EofAction(EofAction),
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

impl Mode {
    pub fn is_read(&self) -> bool {
        match self {
            Mode::Read => true,
            Mode::Write(_) => false,
        }
    }

    pub fn is_write(&self) -> bool {
        match self {
            Mode::Read => false,
            Mode::Write(_) => true,
        }
    }
}

#[derive(Debug, Clone)]
pub enum RawStream {
    // BoxedRead(Rc<RefCell<BufReader<Box<dyn Read + 'static>>>>),
    // BoxedWrite(Rc<RefCell<Box<dyn Write + 'static>>>),
    Cursor(Rc<RefCell<Cursor<Vec<u8>>>>),
    File(Rc<RefCell<File>>),
    Stdin,
    Stdout,
    Stderr,
}

#[derive(Debug, Clone)]
pub struct Stream {
    // Use `StreamKind` instead?
    pub inner: RawStream,
    pub name: Option<String>,
    pub mode: Mode,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

impl Stream {
    pub fn stdin() -> Stream {
        Stream {
            inner: RawStream::Stdin,
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn stdout() -> Stream {
        Stream {
            inner: RawStream::Stdout,
            name: None,
            mode: Mode::Write(true),
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn stderr() -> Stream {
        Stream {
            inner: RawStream::Stderr,
            name: None,
            mode: Mode::Write(true),
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn read_from_string(s: String) -> Stream {
        let vec = s.into_bytes();
        Stream {
            inner: RawStream::Cursor(Rc::new(RefCell::new(Cursor::new(vec)))),
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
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
        match &mut self.inner {
            RawStream::Cursor(cursor) => Some(cursor.borrow_mut().position()),
            RawStream::File(file) => {
                file.borrow_mut().seek(SeekFrom::Current(0)).ok()
            }
            _ => None,
        }
    }

    pub fn end_of_stream(&self) -> EndOfStream {
        self.end_of_stream
    }

    pub fn set_end_of_stream(&mut self, eos: EndOfStream) {
        self.end_of_stream = eos;
    }

    pub fn update_end_of_stream(&mut self) {
        use std::cmp::Ordering;

        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let cursor = cursor.borrow();
                let pos = cursor.position();
                let len = cursor.get_ref().len();
                let eos = match pos.cmp(&(len as u64)) {
                    Ordering::Less => EndOfStream::Not,
                    Ordering::Equal => EndOfStream::At,
                    Ordering::Greater => EndOfStream::Past,
                };
                self.end_of_stream = eos;
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                let metadata = file.metadata().unwrap();
                match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => {
                        let eos = match pos.cmp(&metadata.len()) {
                            Ordering::Less => EndOfStream::Not,
                            Ordering::Equal => EndOfStream::At,
                            Ordering::Greater => EndOfStream::Past,
                        };
                        self.end_of_stream = eos;
                    }
                    Err(_) => (), // Ignore this?
                }
            }
            _ => (),
        }
    }

    pub fn reposition(&self) -> bool {
        self.reposition
    }

    pub fn reset(&mut self) -> io::Result<()> {
        match self.eof_action() {
            EofAction::Reset => (),
            eof_action => {
                // Permission?
                let kind = io::ErrorKind::PermissionDenied;
                let err = Error::EofAction(eof_action);
                return Err(io::Error::new(kind, err));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                cursor.borrow_mut().set_position(0);
                // let _ = cursor.borrow_mut().seek(pos),
            }
            RawStream::File(file) => {
                let pos = SeekFrom::Start(0);
                let _ = file.borrow_mut().seek(pos)?;
            }
            RawStream::Stdin => (),
            RawStream::Stdout => (),
            RawStream::Stderr => (),
        }
        self.update_end_of_stream();
        Ok(())
    }

    pub fn next_byte(&mut self) -> Option<io::Result<u8>> {
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                (&mut *cursor).bytes().next()
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                (&mut *file).bytes().next()
            }
            RawStream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.next_byte()
            }
            RawStream::Stdout => unreachable!(),
            RawStream::Stderr => unreachable!(),
        }
    }

    pub fn peek_byte(&mut self) -> Option<io::Result<u8>> {
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let cursor = cursor.borrow();
                let pos = cursor.position() as usize;
                cursor.get_ref()[pos..].first().cloned().map(Ok)
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                let pos = match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => pos,
                    Err(e) => return Some(Err(e)),
                };
                let option = (&mut *file).bytes().next();
                // Ignore this error?
                let _ = file.seek(SeekFrom::Start(pos));
                option
            }
            RawStream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.peek_byte()
            }
            RawStream::Stdout => unreachable!(),
            RawStream::Stderr => unreachable!(),
        }
    }

    pub fn next_char(&mut self) -> Option<io::Result<char>> {
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                let pos = cursor.position();
                match read_char((&mut *cursor).bytes()) {
                    Some(Ok(c)) => Some(Ok(c)),
                    Some(Err(e)) => {
                        cursor.set_position(pos + 1);
                        Some(Err(e))
                    }
                    None => None,
                }
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                let pos = match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => pos,
                    Err(e) => return Some(Err(e)),
                };
                match read_char((&mut *file).bytes()) {
                    Some(Ok(c)) => Some(Ok(c)),
                    Some(Err(e)) => {
                        // Ignore this error?
                        let _ = file.seek(SeekFrom::Start(pos + 1));
                        Some(Err(e))
                    }
                    None => None,
                }
            }
            RawStream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.next_char()
            }
            RawStream::Stdout => unreachable!(),
            RawStream::Stderr => unreachable!(),
        }
    }

    pub fn peek_char(&mut self) -> Option<io::Result<char>> {
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                let pos = cursor.position();
                let option = read_char((&mut *cursor).bytes());
                cursor.set_position(pos);
                option
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                let pos = match file.seek(SeekFrom::Current(0)) {
                    Ok(pos) => pos,
                    Err(e) => return Some(Err(e)),
                };
                let option = read_char((&mut *file).bytes());
                // Ignore this error?
                let _ = file.seek(SeekFrom::Start(pos));
                option
            }
            RawStream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.peek_char()
            }
            RawStream::Stdout => unreachable!(),
            RawStream::Stderr => unreachable!(),
        }
    }

    pub fn close(&mut self) -> io::Result<()> {
        match self.mode {
            Mode::Read => (),
            Mode::Write(_) => self.flush()?,
        }
        match &mut self.inner {
            RawStream::Cursor(_) => Ok(()),
            RawStream::File(file) => file.borrow().sync_all(),
            RawStream::Stdin => Ok(()),
            RawStream::Stdout => Ok(()),
            RawStream::Stderr => Ok(()),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Err(io::Error::new(kind, Error::Mode(mode)));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                cursor.read(buf)
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                file.read(buf)
            }
            RawStream::Stdin => {
                let stdin = stdin();
                let mut handle = stdin.lock();
                handle.read(buf)
            }
            RawStream::Stdout => unreachable!(),
            RawStream::Stderr => unreachable!(),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.mode {
            Mode::Write(_) => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Err(io::Error::new(kind, Error::Mode(mode)));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                cursor.write(buf)
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                file.write(buf)
            }
            RawStream::Stdin => unreachable!(),
            RawStream::Stdout => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                handle.write(buf)
            }
            RawStream::Stderr => {
                let stderr = io::stderr();
                let mut handle = stderr.lock();
                handle.write(buf)
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.mode {
            Mode::Write(_) => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Err(io::Error::new(kind, Error::Mode(mode)));
            }
        }
        match &mut self.inner {
            RawStream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                cursor.flush()
            }
            RawStream::File(file) => {
                let mut file = file.borrow_mut();
                file.flush()
            }
            RawStream::Stdin => unreachable!(),
            RawStream::Stdout => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                handle.flush()
            }
            RawStream::Stderr => {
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
struct Buffer4 {
    buf: [u8; 4], // Alternative `union { _u32: u32, _buf: [u8; 4] }`
    len: u8,
    stdin: File,
}

impl Buffer4 {
    fn new() -> Buffer4 {
        Buffer4 {
            buf: [0; 4],
            len: 0,
            // TODO: Handle other systems.
            stdin: File::open("/dev/stdin").unwrap(),
        }
    }

    fn buffer(&self) -> &[u8] {
        &self.buf[..self.len as _]
    }

    fn capacity(&self) -> usize {
        self.buf.len()
    }

    fn next_byte(&mut self) -> Option<Result<u8, io::Error>> {
        let option = self.peek_byte();
        self._consume(1);
        option
    }

    fn peek_byte(&mut self) -> Option<Result<u8, io::Error>> {
        match self.fill_buf() {
            Ok(buffer) => buffer.first().cloned().map(Ok),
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
            match (&mut self.stdin).bytes().next() {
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

impl Read for Buffer4 {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.len == 0 && buf.len() >= 4 {
            return self.stdin.read(buf);
        }
        let nread = {
            let mut rem = self.fill_buf()?;
            rem.read(buf)?
        };
        self._consume(nread);
        Ok(nread)
    }
}

impl BufRead for Buffer4 {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.len == 0 {
            self.len = self.stdin.read(&mut self.buf)?.try_into().unwrap();
        }
        Ok(&self.buf[..self.len as _])
    }

    fn consume(&mut self, amt: usize) {
        self._consume(amt)
    }
}

use std::io::IoSliceMut;
use std::lazy::SyncOnceCell;
use std::sync::{Mutex, MutexGuard};

pub struct StdinLock<'a> {
    inner: MutexGuard<'a, Buffer4>,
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
    inner: &'static Mutex<Buffer4>,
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
    static INSTANCE: SyncOnceCell<Mutex<Buffer4>> = SyncOnceCell::new();
    let inner = INSTANCE.get_or_init(|| Mutex::new(Buffer4::new()));
    Stdin { inner }
}
