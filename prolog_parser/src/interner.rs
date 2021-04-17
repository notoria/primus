// Source: https://manishearth.github.io/blog/2021/03/15/arenas-in-rust/#implementing-a-self-referential-arena

use std::cell::UnsafeCell;
use std::collections::HashMap;
use std::fmt;

pub type Sym<'a> = &'a str;

pub struct Interner<'a> {
    strings: UnsafeCell<Vec<Box<str>>>,
    map: UnsafeCell<HashMap<&'a str, usize>>,
}

impl<'a> fmt::Debug for Interner<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let slice = unsafe { &(*self.strings.get())[..] };
        f.debug_tuple("Interner")
            .field(&slice)
            .finish()
    }
}

impl<'a> Interner<'a> {
    pub fn new() -> Interner<'a> {
        Interner {
            strings: UnsafeCell::new(Vec::new()),
            map: UnsafeCell::new(HashMap::new()),
        }
    }

    pub fn intern_str(&'a self, s: &str) -> &'a str {
        let strings = self.strings.get();
        let map = self.map.get();
        unsafe {
            match (*map).get(s).cloned() {
                Some(idx) => &*(*strings)[idx],
                None => {
                    let idx = (*strings).len();
                    let boxed_str = s.to_owned().into_boxed_str();
                    (*strings).push(boxed_str);
                    let s = &**(*strings).last().unwrap();
                    (*map).insert(s, idx);
                    s
                }
            }
        }
    }

    pub fn intern(&'a self, s: String) -> &'a str {
        let strings = self.strings.get();
        let map = self.map.get();
        unsafe {
            match (*map).get(s.as_str()).cloned() {
                Some(idx) => &*(*strings)[idx],
                None => {
                    let idx = (*strings).len();
                    let boxed_str = s.into_boxed_str();
                    (*strings).push(boxed_str);
                    let s = &**(*strings).last().unwrap();
                    (*map).insert(s, idx);
                    s
                }
            }
        }
    }
}
