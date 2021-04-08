use std::collections::HashMap;
use std::fmt::Debug;
use std::marker::PhantomData;

#[derive(Clone, Copy)]
pub struct Id<T> {
    idx: usize,
    _ty: PhantomData<fn() -> T>,
}

impl<T> Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Id").field("idx", &self.idx).finish()
    }
}

impl<T> Id<T> {
    fn new(idx: usize) -> Id<T> {
        Id {
            idx,
            _ty: PhantomData,
        }
    }
}

pub struct Interner<T> {
    map: HashMap<T, usize>,
    vec: Vec<T>,
}

impl<T: Debug> Debug for Interner<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Interner")
            .field("map", &self.map)
            .field("vec", &self.vec)
            .finish()
    }
}

impl<T: Clone> Clone for Interner<T> {
    fn clone(&self) -> Interner<T> {
        Interner {
            map: self.map.clone(),
            vec: self.vec.clone(),
        }
    }
}

impl<T> Interner<T> {
    pub fn new() -> Interner<T> {
        Interner {
            HashMap: HashMap::new(),
            vec: Vec::new(),
    }

    pub fn insert(&mut self, item: T) -> Id<T> {
        let new_idx = Idx::new(self.vec.len());
        let idx = *self.map.entry(item).or_insert(new_idx);
        if new_idx == idx {
            self.vec.push(item);
        }
        idx
    }
}
