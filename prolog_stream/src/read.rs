use crate::BadUtf8Error;

use std::io::{self, BufRead, Read};
use std::str;

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    BufReader4.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#[derive(Debug)]
pub struct BufReader4<R> {
    buf: [u8; 4],
    len: u8,
    inner: R,
}

impl<R> BufReader4<R> {
    pub fn get_ref(&self) -> &R {
        &self.inner
    }

    pub fn get_mut(&mut self) -> &mut R {
        &mut self.inner
    }

    pub fn buffer(&self) -> &[u8] {
        &self.buf[..self.len as _]
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn new(inner: R) -> BufReader4<R> {
        BufReader4 {
            buf: [0; 4],
            len: 0,
            inner,
        }
    }
}

impl<R: Read> BufReader4<R> {
    pub fn next_byte(&mut self) -> Option<Result<u8, io::Error>> {
        match self.peek_byte() {
            Some(result) => {
                self._consume(1);
                Some(result)
            }
            None => None,
        }
    }

    pub fn peek_byte(&mut self) -> Option<Result<u8, io::Error>> {
        match self.fill_buf() {
            Ok(buffer) => buffer.first().cloned().map(Ok),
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
        let mut bytes = (&mut self.inner).bytes();
        loop {
            if self.len > 0 {
                if let Ok(s) = str::from_utf8(&self.buf[..self.len as _]) {
                    return s.chars().next().map(Ok);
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
