use std::cell::UnsafeCell;
use std::collections::HashMap;

type Sym = Box<str>;

struct Arena<'ctxt> {
    sym_vec: UnsafeCell<Vec<Box<Sym>>>,
    sym_map: UnsafeCell<HashMap<&'ctxt Sym, usize>>,
}

impl<'ctxt> Arena<'ctxt> {
    fn new() -> Arena<'ctxt> {
        Arena {
            sym_vec: UnsafeCell::new(Vec::new()),
            sym_map: UnsafeCell::new(HashMap::new()),
        }
    }

    pub fn intern(&'ctxt self, outer: Sym) -> &'ctxt Sym {
        let Arena { sym_vec, sym_map, .. } = self;
        let (vec, map) = (sym_vec.get(), sym_map.get());
        unsafe {
            match (*map).get(&outer).cloned() {
                Some(idx) => &*(*vec)[idx],
                None => {
                    let idx = (*vec).len();
                    (*vec).push(Box::new(outer));
                    let inner = &*(*vec)[idx];
                    (*map).insert(inner, idx);
                    inner
                }
            }
        }
    }
}

struct Ctxt<'ctxt> {
    // unsafe_arena: UnsafeCell<Box<Arena<'ctxt>>>,
    unsafe_arena: UnsafeCell<Vec<Arena<'ctxt>>>,
    pub arena: &'ctxt Arena<'ctxt>,
}

impl<'ctxt> Ctxt<'ctxt> {
    fn new() -> Self {
        // let unsafe_arena = UnsafeCell::new(Box::new(Arena::new()));
        // let arena = unsafe { &*unsafe_arena.get() };
        let unsafe_arena = UnsafeCell::new(Vec::new());
        let arena = unsafe {
            let vec = *unsafe_arena.get();
            (*vec).push(Arena::new());
            &(*vec)[0]
        };
        Self { unsafe_arena, arena }
    }
}

fn main() {
    let context = Ctxt::new();
    let msg = context.arena.intern_str("hello");
    println!("{:?}", msg);
    let msg = context.arena.intern_str("world");
    println!("{:?}", msg);
}
