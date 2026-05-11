use std::mem;
use std::slice;
use std::str;

const CAP: usize = if usize::MAX.count_ones() == 64 { 15 } else { 7 };

pub struct SStr([usize; 2]);

impl SStr {
    /*
    fn new<T: AsRef<str>>(t: T) -> SStr {
        let s = t.as_ref();
        let len = s.len();
        if len > CAP {
            SStr::Heap(s.into())
        } else {
            let mut buf = [0; CAP];
            buf[..len].copy_from_slice(&s.as_bytes());
            SStr::Stack(buf, len as u8)
        }
    }
    // */

    pub fn as_str(&self) -> &str {
        let len = self.len();
        if len <= CAP {
            unsafe {
                let ptr = self.0.as_ptr() as *const u8;
                let slice = slice::from_raw_parts(ptr, len);
                str::from_utf8(slice).unwrap()
            }
        } else {
            unsafe {
                let ptr = self.0[0] as *const u8;
                let slice = slice::from_raw_parts(ptr, len);
                str::from_utf8(slice).unwrap()
            }
        }
    }

    #[inline]
    pub const fn len(&self) -> usize {
        let data = if cfg!(target_endian = "little") {
            self.0[1].swap_bytes()
        } else {
            self.0[1]
        };
        if data & 0x01 == 0 {
            let len = (data & 0xff) >> 1;
            len
        } else {
            data >> 1
        }
    }

    fn set_len(&mut self, len: usize) {
        if len > CAP {
            if cfg!(target_endian = "little") {
                self.0[1] = ((len << 1) + 1).swap_bytes();
            } else {
                self.0[1] = (len << 1) + 1;
            }
        } else {
            if cfg!(target_endian = "little") {
                self.0[1] = (len << 1).swap_bytes();
            } else {
                self.0[1] = len << 1;
            }
        }
    }

    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Drop for SStr {
    fn drop(&mut self) {
        let len = self.len();
        if len > CAP {
            let ptr = self.0[0] as *mut u8;
            unsafe {
                let _ = String::from_raw_parts(ptr, len, len);
            }
            self.0[1] = 0;
        }
    }
}

impl Clone for SStr {
    fn clone(&self) -> SStr {
        let len = self.len();
        let mut buf = self.0.clone();
        if len > CAP {
            let mut s = String::from(self.as_str());
            s.shrink_to_fit();
            debug_assert!(s.len() == s.capacity());
            buf[0] = s.as_ptr() as usize;
            mem::forget(s);
        }
        SStr(buf)
    }
}

use std::ops::Deref;

impl Deref for SStr {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

use std::fmt;

impl fmt::Debug for SStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

impl fmt::Display for SStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl Default for SStr {
    fn default() -> SStr {
        SStr([0; 2])
    }
}

impl<T: Into<String> + AsRef<str>> From<T> for SStr {
    fn from(t: T) -> SStr {
        let s = t.as_ref();
        let len = s.len();
        let mut ss = SStr([0; 2]);
        let buf = &mut ss.0;
        if len > CAP {
            let mut s: String = s.into();
            s.shrink_to_fit();
            debug_assert!(s.len() == s.capacity());
            buf[0] = s.as_ptr() as usize;
            ss.set_len(len);
            mem::forget(s);
        } else {
            let ptr = buf.as_mut_ptr() as *mut u8;
            let slice = unsafe { slice::from_raw_parts_mut(ptr, len) };
            ss.set_len(len);
            slice.copy_from_slice(&s.as_bytes());
        }
        debug_assert!(s == ss.as_str(), "{:?} {:?}", s, ss);
        ss
    }
}

use std::borrow::Borrow;

impl Borrow<str> for SStr {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for SStr {
    fn eq(&self, other: &SStr) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for SStr {}

impl PartialEq<str> for SStr {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<SStr> for str {
    fn eq(&self, other: &SStr) -> bool {
        self == other.as_str()
    }
}

impl<'a> PartialEq<&'a str> for SStr {
    fn eq(&self, other: &&'a str) -> bool {
        self.as_str() == *other
    }
}

impl<'a> PartialEq<SStr> for &'a str {
    fn eq(&self, other: &SStr) -> bool {
        *self == other.as_str()
    }
}

use std::cmp::Ordering;

impl Ord for SStr {
    fn cmp(&self, other: &SStr) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialOrd for SStr {
    fn partial_cmp(&self, other: &SStr) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

use std::hash;

impl hash::Hash for SStr {
    fn hash<H: hash::Hasher>(&self, hasher: &mut H) {
        self.as_str().hash(hasher);
    }
}
