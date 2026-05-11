use std::io::{self, Bytes, Read};

#[derive(Debug)]
pub struct BadUtf8Error {
    byte: u8,
}

impl fmt::Display for BadUtf8Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bad UTF-8: {:?}", self.byte)
    }
}

pub struct Stream {
    inner: RawStream,
    pub name: Option<String>,
    pub ty: StreamTy,
    pub reposition: bool,
    pub eof_action: EofAction,
    pub end_of_stream: EndOfStream,
}

#[derive(Clone)]
enum RawStream {
    Read(Rc<RefCell<Reader>>),
    Write(Rc<RefCell<Writer>>),
}

enum RawStream {
    Read([u8; 4], u8, Rc<RefCell<Box<Read>>>),
    Write(bool, Rc<RefCell<Box<Write>>>),
}

struct Reader {
    buf: [u8; 4],
    len: u8,
    inner: Box<dyn Read>,
}

impl Reader {
    pub fn new<R: Read + 'static>(read: R) -> Reader {
        Reader {
            buf: [0; 4],
            len: 0,
            inner: Box::new(read),
        }
    }

    pub fn buffer(&self) -> &[u8] {
        &self.buf[..self.len as _]
    }

    pub fn next_byte(&mut self) -> Option<Result<u8, io::Error>> {
        let option = self.peek_byte();
        self._consume(1);
        option
    }

    pub fn peek_byte(&mut self) -> Option<Result<u8, io::Error>> {
        match self.fill_buf() {
            Ok(buffer) => match buffer {
                &[] => None,
                &[byte, ..] => Some(Ok(byte)),
            },
            Err(e) => Some(Err(e)),
        }
    }

    pub fn next_char(&mut self) -> Option<Result<char, io::Error>> {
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

    pub fn peek_char(&mut self) -> Option<Result<char, io::Error>> {
        loop {
            if self.len != 0 {
                match str::from_utf8(&self.buf[..self.len as _]) {
                    Ok(s) => {
                        let c = s.chars().next().unwrap();
                        let amt = c.len_utf8();
                        if amt >= self.len as _ {
                            self.len = 0;
                        } else {
                            self.len -= amt as u8;
                            self.buf.rotate_left(amt);
                        }
                        return Some(Ok(c));
                    }
                    Err(_) => (),
                }
            }
            if self.len >= 4 {
                break;
            }
            match (&mut self.inner).bytes().next() {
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

impl Read for Reader {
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

impl BufRead for Reader {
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

struct Writer {
    append: bool,
    inner: Box<dyn Write>,
}

impl Writer {
    fn new<W: Write + 'static>(append: bool, writer: W) -> Writer {
        Writer {
            append,
            inner: Box::new(writer),
        }
    }

    fn is_append(&self) -> bool {
        self.append
    }
}

impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
