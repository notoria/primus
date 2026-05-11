#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frame {
    ChoicePoint {
        noa: usize,
        ce: Option<usize>,
        cp: usize,
        // ces: usize,
        b: Option<usize>,
        bp: usize,
        tr: usize,
        h: usize,
        b0: Option<usize>,
        bs: usize,
    },
    Environment {
        ce: Option<usize>,
        cp: usize,
        n: usize,
        es: usize,
    },
}

/*
use std::mem;
use std::slice;
use std::ops::{Index, IndexMut};

use crate::machine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tag {
    B,
    E,
}

union Cell {
    tag: Tag,
    num: usize,
    cll: mem::ManuallyDrop<machine::Cell>,
}

struct ChoicePoint<T, U> {
    noa: T,
    ce: T,
    cp: T,
    b: T,
    bp: T,
    tr: T,
    h: T,
    b0: T,
    cells: U,
}

struct Environment<T, U> {
    ce: T,
    cp: T,
    n: T,
    cells: U,
}

struct Stack(Vec<Cell>);

impl Stack {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn choice_point(&self, b: usize) -> ChoicePoint<&usize, &[machine::Cell]> {
        unsafe {
            assert!(b > 0 && self.0[b - 1].tag == Tag::B);
            let noa = &self.0[b].num;
            let cells = mem::transmute::<_, _>(&self.0[b + 1..][..*noa]);
            let ce = &self.0[b + *noa + 1].num;
            let cp = &self.0[b + *noa + 2].num;
            let b_ = &self.0[b + *noa + 3].num;
            let bp = &self.0[b + *noa + 4].num;
            let tr = &self.0[b + *noa + 5].num;
            let h = &self.0[b + *noa + 6].num;
            let b0 = &self.0[b + *noa + 7].num;
            ChoicePoint {
                noa,
                ce,
                cp,
                b: b_,
                bp,
                tr,
                h,
                b0,
                cells,
            }
        }
    }

    fn choice_point_mut(
        &mut self,
        b: usize,
    ) -> ChoicePoint<&mut usize, &mut [machine::Cell]> {
        unsafe {
            assert!(b > 0 && self.0[b - 1].tag == Tag::B);
            let ptr = self.0.as_mut_ptr();
            let noa = &mut (*ptr.add(b)).num;
            let slice = slice::from_raw_parts_mut(ptr.add(b + 1), *noa);
            let cells = mem::transmute::<_, _>(slice);
            let ce = &mut (*ptr.add(b + *noa + 1)).num;
            let cp = &mut (*ptr.add(b + *noa + 2)).num;
            let b_ = &mut (*ptr.add(b + *noa + 3)).num;
            let bp = &mut (*ptr.add(b + *noa + 4)).num;
            let tr = &mut (*ptr.add(b + *noa + 5)).num;
            let h = &mut (*ptr.add(b + *noa + 6)).num;
            let b0 = &mut (*ptr.add(b + *noa + 7)).num;
            ChoicePoint {
                noa,
                ce,
                cp,
                b: b_,
                bp,
                tr,
                h,
                b0,
                cells,
            }
        }
    }

    fn environment(&self, e: usize) -> Environment<&usize, &[machine::Cell]> {
        unsafe {
            assert!(e > 0 && self.0[e - 1].tag == Tag::E);
            let ce = &self.0[e].num;
            let cp = &self.0[e + 1].num;
            let n = &self.0[e + 2].num;
            let cells = mem::transmute::<_, _>(&self.0[e + 3..][..*n]);
            Environment { ce, cp, n, cells }
        }
    }

    fn environment_mut(
        &mut self,
        e: usize,
    ) -> Environment<&mut usize, &mut [machine::Cell]> {
        unsafe {
            assert!(e > 0 && self.0[e - 1].tag == Tag::E);
            let ptr = self.0.as_mut_ptr();
            let ce = &mut (*ptr.add(e)).num;
            let cp = &mut (*ptr.add(e + 1)).num;
            let n = &mut (*ptr.add(e + 2)).num;
            let slice = slice::from_raw_parts_mut(ptr.add(e + 3), *n);
            let cells = mem::transmute::<_, _>(slice);
            Environment { ce, cp, n, cells }
        }
    }

    fn environment_truncate(&mut self, e: usize, n0: usize) {
        unsafe {
            assert!(e > 0 && self.0[e - 1].tag == Tag::E);
            let n = self.0[e + 2].num;
            if n0 < n {
                self.0[e + 3..][..n][n0..]
                    .iter_mut()
                    .map(|cell| &mut cell.cll)
                    // .for_each(mem::ManuallyDrop::drop);
                    .for_each(|cell| mem::ManuallyDrop::drop(cell));
                self.0[e + 2].num = n0;
            }
        }
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        unsafe {
            let mut a = 0;
            while a < self.0.len() {
                match self.0[a].tag {
                    Tag::B => {
                        let b = a + 1;
                        let noa = self.0[b].num;
                        self.0[b + 1..][..noa]
                            .iter_mut()
                            .map(|cell| &mut cell.cll)
                            // .for_each(mem::ManuallyDrop::drop);
                            .for_each(|cell| mem::ManuallyDrop::drop(cell));
                        a = b + noa + 8;
                    }
                    Tag::E => {
                        let e = a + 1;
                        let n = self.0[e + 2].num;
                        self.0[e + 3..][..n]
                            .iter_mut()
                            .map(|cell| &mut cell.cll)
                            // .for_each(mem::ManuallyDrop::drop);
                            .for_each(|cell| mem::ManuallyDrop::drop(cell));
                        a = e + n + 3;
                    }
                }
            }
        }
    }
}

// Still very unsafe.
// impl Index<usize> for Stack {
//     type Output = machine::Cell;
//
//     fn index(&self, idx: usize) -> &Self::Output {
//         unsafe {
//             &self.0[idx].cll
//         }
//     }
// }
//
// impl IndexMut<usize> for Stack {
//     fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
//         unsafe {
//             &mut self.0[idx].cll
//         }
//     }
// }
// */
