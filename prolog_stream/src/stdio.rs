use std::fmt;
use std::io::{self, BufRead, BufReader, IoSliceMut, Read};
use std::lazy::SyncOnceCell;
use std::sync::{Mutex, MutexGuard};

pub struct StdinLock<'a> {
    inner: MutexGuard<'a, BufReader<io::Stdin>>,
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
    inner: &'static Mutex<BufReader<io::Stdin>>,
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

pub fn stdin() -> Stdin {
    static INSTANCE: SyncOnceCell<Mutex<BufReader<io::Stdin>>> =
        SyncOnceCell::new();
    // TODO: Make this twice the size of `io::Stdin`.
    let inner =
        INSTANCE.get_or_init(|| Mutex::new(BufReader::new(io::stdin())));
    Stdin { inner }
}
