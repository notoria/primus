#![feature(once_cell)]
pub mod raw;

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

// Option<raw::Stream>
// union raw::Stream {
//     cursor: mem::ManuallyDrop<Rc<RefCell<Cursor<Vec<u8>>>>>,
//       file: mem::ManuallyDrop<Rc<RefCell<File>>>,
// }

// Option<Rc<RefCell<raw::Stream>>>
// union raw::Stream {
//     cursor: mem::ManuallyDrop<Cursor<Vec<u8>>>,
//     file: mem::ManuallyDrop<File>,
// }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Cursor,
    File,
    Stdin,
    Stdout,
    Stderr,
}

/*
#[derive(Debug, Clone)]
pub struct Stream {
    inner: raw::Stream,
    // create: bool, // create(true)
    // read: bool, // read(true)
    // write: bool, // write(true)
    // append: bool, // write(true).append(true)
    // truncate: bool, // write(true).truncate(true)
    read: bool,   // read(true)
    truncate: bool,  // create(true).write(true).truncate(true)
    append: bool, // create(true).write(true).append(true)
    ty: StreamTy,
    reposition: bool,
    eof_action: EofAction,
    end_of_stream: EndOfStream,
}

impl Drop for Stream {
    fn drop(&mut self) {
        let inner = match mem::replace(&mut self.inner, None) {
            Some(inner) => match Rc::try_unwrap(inner) {
                Ok(inner) => inner.into_inner(),
                Err(_) => return,
            },
            None => return,
        };
        unsafe {
            match self.kind {
                Kind::Cursor => mem::ManuallyDrop::into_inner(inner.cursor),
                Kind::File => mem::ManuallyDrop::into_inner(inner.file),
                Kind::Stdin | Kind::Stdout | Kind::Stderr => (),
            }
        }
    }
}

impl Stream {
    fn get_mut_cursor(&self) -> Option<&Cursor<Vec<u8>>> {
        match self.kind {
            Kind::Cursor => (),
            _ => return None,
        }
        unsafe {
            Some(&*self.inner.unwrap().borrow().cursor)
        }
    }

    fn get_mut_cursor(&mut self) -> Option<&mut Cursor<Vec<u8>>> {
        match self.kind {
            Kind::Cursor => (),
            _ => return None,
        }
        unsafe {
            Some(&mut *self.inner.unwrap().borrow_mut().cursor)
        }
    }

    fn get_mut_file(&self) -> Option<&File> {
        match self.kind {
            Kind::File => (),
            _ => return None,
        }
        unsafe {
            Some(&*self.inner.unwrap().borrow().file)
        }
    }

    fn get_mut_file(&mut self) -> Option<&mut File> {
        match self.kind {
            Kind::File => (),
            _ => return None,
        }
        unsafe {
            Some(&mut *self.inner.unwrap().borrow_mut().file)
        }
    }

    pub fn stdin() -> Stream {
        StreamOptions::new()
            .read(true)
            .ty(StreamTy::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .end_of_stream(EndOfStream::Not)
            .with_raw(raw::Stream::Stdin)
    }

    pub fn stdout() -> Stream {
        StreamOptions::new()
            .append(true)
            .ty(StreamTy::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .end_of_stream(EndOfStream::Not)
            .with_raw(raw::Stream::Stdout)
    }

    pub fn stderr() -> Stream {
        StreamOptions::new()
            .append(true)
            .ty(StreamTy::Text)
            .reposition(false)
            .eof_action(EofAction::Reset)
            .end_of_stream(EndOfStream::Not)
            .with_raw(raw::Stream::Stderr)
    }

    pub fn options() -> StreamOptions {
        StreamOptions::new()
    }

    pub fn kind(&self) -> Kind {
        match self.inner {
            raw::Stream::Cursor(_) => Kind::Cursor,
            raw::Stream::File(file) => Kind::File,
            raw::Stream::Stdin => Kind::Stdin,
            raw::Stream::Stdout => Kind::Stdout,
            raw::Stream::Stderr => Kind::Stderr,
        }
    }

    pub fn is_read(&self) -> bool {
        self.read = read;
    }

    pub fn is_truncate(&self, write: bool) -> bool {
        self.truncate
    }

    pub fn is_append(&self, append: bool) -> bool {
        self.append
    }

    pub fn ty(&self) -> StreamTy {
        self.ty
    }

    pub fn eof_action(&self) -> EofAction {
        self.eof_action
    }

    pub fn position(&mut self) -> Option<u64> {
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => Some(cursor.borrow_mut().position()),
            raw::Stream::File(file) => {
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
            raw::Stream::Cursor(cursor) => {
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
            raw::Stream::File(file) => {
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
            raw::Stream::Cursor(cursor) => {
                cursor.borrow_mut().set_position(0);
                // let _ = cursor.borrow_mut().seek(pos),
            }
            raw::Stream::File(file) => {
                let pos = SeekFrom::Start(0);
                let _ = file.borrow_mut().seek(pos)?;
            }
            raw::Stream::Stdin => (),
            raw::Stream::Stdout => (),
            raw::Stream::Stderr => (),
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
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                (&mut *cursor).bytes().next()
            }
            raw::Stream::File(file) => {
                let mut file = file.borrow_mut();
                (&mut *file).bytes().next()
            }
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
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
                let cursor = cursor.borrow();
                let pos = cursor.position() as usize;
                cursor.get_ref()[pos..].first().cloned().map(Ok)
            }
            raw::Stream::File(file) => {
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
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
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
            raw::Stream::File(file) => {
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
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                let pos = cursor.position();
                let option = read_char((&mut *cursor).bytes());
                cursor.set_position(pos);
                option
            }
            raw::Stream::File(file) => {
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
        if self.truncate || self.append {
            self.flush()?
        }
        match &mut self.inner {
            raw::Stream::Cursor(_) => Ok(()),
            raw::Stream::File(file) => file.borrow().sync_all(),
            raw::Stream::Stdin => Ok(()),
            raw::Stream::Stdout => Ok(()),
            raw::Stream::Stderr => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StreamOptions {
    read: bool,
    truncate: bool,
    append: bool,
    ty: StreamTy,
    reposition: bool,
    eof_action: EofAction,
    end_of_stream: EndOfStream,
}

impl StreamOptions {
    pub fn new() -> StreamOptions {
        StreamOptions {
            read: false,
            truncate: false,
            append: false,
            ty: StreamTy::Binary,
            reposition: false,
            eof_action: EofAction::EofCode,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn read(&mut self, read: bool) -> &mut StreamOptions {
        *self.read = read;
    }

    pub fn truncate(&mut self, write: bool) -> &mut StreamOptions {
        *self.truncate = truncate;
    }

    pub fn append(&mut self, append: bool) -> &mut StreamOptions {
        *self.append = append;
    }

    pub fn ty(&mut self, ty: StreamTy) -> &mut StreamOptions {
        *self.ty = ty;
    }

    pub fn reposition(&mut self, reposition: bool) -> &mut StreamOptions {
        *self.reposition = reposition;
    }

    pub fn eof_action(&mut self, eof_action: EofAction) -> &mut StreamOptions {
        *self.eof_action = eof_action;
    }

    pub fn end_of_stream(&mut self, eos: EndOfStream) -> &mut StreamOptions {
        *self.end_of_stream = eos;
    }

    fn with_raw(&self, inner: raw::Stream) -> Stream {
        Stream {
            inner,
            read: *self.read,
            truncate: *self.truncate,
            append: *self.append,
            ty: *self.ty,
            reposition: *self.reposition,
            eof_action: *self.eof_action,
            end_of_stream: *self.end_of_stream,
        }
    }

    pub fn open_file<P: AsRef<Path>>(
        &self,
        path: P,
    ) -> Result<Stream, io::Error> {
        let create_write = self.truncate | self.append;
        // Permission issue.
        // Resource issue.
        /*
        match fs::metadata(path) {
            Ok(metadata) => {
                if !metadata.is_file() {
                    // permission_error(open, source_sink, Path)
                }
                if create {
                    let permissions = metadata.permissions();
                    if permissions.readonly() {
                        // permission_error(open, source_sink, Path)
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            e => panic!("{:?}", e),
        }
        // */
        match OpenOptions::new()
            .read(self.read)
            .create(create_write)
            .write(create_write)
            .truncate(self.truncate)
            .append(self.append)
            .open(path)
        {
            Ok(file) => {
                Ok(self.with_raw(raw::Stream::File(Rc::new(RefCell::new(file)))))
            }
            Err(e) => Err(e),
        }
    }

    // TODO: Find a better name.
    pub fn open_string(&self, s: String) -> Stream {
        let cursor = Cursor::new(s.into_bytes());
        self.with_raw(raw::Stream::Cursor(Rc::new(RefCell::new(cursor))))
    }
}
// */
#[derive(Debug, Clone)]
pub struct Stream {
    // Use `StreamKind` instead?
    pub inner: raw::Stream,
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
            inner: raw::Stream::Stdin,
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
            inner: raw::Stream::Stdout,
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
            inner: raw::Stream::Stderr,
            name: None,
            mode: Mode::Write(true),
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        }
    }

    pub fn read_from_file(file: File) -> Stream {
        let mut stream = Stream {
            inner: raw::Stream::File(Rc::new(RefCell::new(file))),
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        };
        stream.update_end_of_stream();
        stream
    }

    pub fn read_from_string(s: String) -> Stream {
        let vec = s.into_bytes();
        let mut stream = Stream {
            inner: raw::Stream::Cursor(Rc::new(RefCell::new(Cursor::new(vec)))),
            name: None,
            mode: Mode::Read,
            ty: StreamTy::Text,
            reposition: false,
            eof_action: EofAction::Reset,
            end_of_stream: EndOfStream::Not,
        };
        stream.update_end_of_stream();
        stream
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
            raw::Stream::Cursor(cursor) => Some(cursor.borrow_mut().position()),
            raw::Stream::File(file) => {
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
            raw::Stream::Cursor(cursor) => {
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
            raw::Stream::File(file) => {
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
            raw::Stream::Cursor(cursor) => {
                cursor.borrow_mut().set_position(0);
                // let _ = cursor.borrow_mut().seek(pos),
            }
            raw::Stream::File(file) => {
                let pos = SeekFrom::Start(0);
                let _ = file.borrow_mut().seek(pos)?;
            }
            raw::Stream::Stdin => (),
            raw::Stream::Stdout => (),
            raw::Stream::Stderr => (),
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
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                (&mut *cursor).bytes().next()
            }
            raw::Stream::File(file) => {
                let mut file = file.borrow_mut();
                (&mut *file).bytes().next()
            }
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
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
                let cursor = cursor.borrow();
                let pos = cursor.position() as usize;
                cursor.get_ref()[pos..].first().cloned().map(Ok)
            }
            raw::Stream::File(file) => {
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
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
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
            raw::Stream::File(file) => {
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
        match self.mode {
            Mode::Read => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Some(Err(io::Error::new(kind, Error::Mode(mode))));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                let pos = cursor.position();
                let option = read_char((&mut *cursor).bytes());
                cursor.set_position(pos);
                option
            }
            raw::Stream::File(file) => {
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
        match self.mode {
            Mode::Read => (),
            Mode::Write(_) => self.flush()?,
        }
        match &mut self.inner {
            raw::Stream::Cursor(_) => Ok(()),
            raw::Stream::File(file) => file.borrow().sync_all(),
            raw::Stream::Stdin => Ok(()),
            raw::Stream::Stdout => Ok(()),
            raw::Stream::Stderr => Ok(()),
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
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                cursor.read(buf)
            }
            raw::Stream::File(file) => {
                let mut file = file.borrow_mut();
                file.read(buf)
            }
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
        match self.mode {
            Mode::Write(_) => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Err(io::Error::new(kind, Error::Mode(mode)));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                cursor.write(buf)
            }
            raw::Stream::File(file) => {
                let mut file = file.borrow_mut();
                file.write(buf)
            }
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
        match self.mode {
            Mode::Write(_) => (),
            mode => {
                let kind = io::ErrorKind::PermissionDenied;
                return Err(io::Error::new(kind, Error::Mode(mode)));
            }
        }
        match &mut self.inner {
            raw::Stream::Cursor(cursor) => {
                let mut cursor = cursor.borrow_mut();
                cursor.flush()
            }
            raw::Stream::File(file) => {
                let mut file = file.borrow_mut();
                file.flush()
            }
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

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    fn is_tty(&self) -> bool {
        use std::os::unix::io::AsRawFd; // Commit to Unix?

        let fd = self.stdin.as_raw_fd();
        unsafe { libc::isatty(fd) == 1 }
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

    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub fn is_tty(&mut self) -> bool {
        self.inner.is_tty()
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
