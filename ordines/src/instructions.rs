use log;
use prolog::{Constant, Num, Number};

use crate::machine::{Addr, Cell, Machine, Mode, Pi};
use crate::stack::Frame;

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

pub type Table<T, U> = Rc<HashMap<T, U>>;

// This data structure resembles `Addr`.
// An alternatives data structure `pub struct Rg(usize);` and use one bit
// for heap or stack.
// Page 27 of wambook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rg {
    X(usize), // Temporary variables: variables on the heap.
    Y(usize), // Permanent variables: local variables on the stack.
}

/*
 * Instructions's declarations and basic implementations.
 */

// This data structure adds an extra `mem::size_of::<usize>()` for the tag.
// The total size is (5 + 1) * mem::size_of::<usize>(), 5 because of `Indexing`.
#[derive(Debug, Clone)]
pub enum Instr {
    Put(Put),
    Get(Get),
    Set(Set),
    Unify(Unify),
    Control(Control),
    Choice(Choice),
    Indexing(Indexing),
    Cut(Cut),
}

impl From<Put> for Instr {
    fn from(instr: Put) -> Instr {
        Instr::Put(instr)
    }
}

impl From<Get> for Instr {
    fn from(instr: Get) -> Instr {
        Instr::Get(instr)
    }
}

impl From<Set> for Instr {
    fn from(instr: Set) -> Instr {
        Instr::Set(instr)
    }
}

impl From<Unify> for Instr {
    fn from(instr: Unify) -> Instr {
        Instr::Unify(instr)
    }
}

impl From<Control> for Instr {
    fn from(instr: Control) -> Instr {
        Instr::Control(instr)
    }
}

impl From<Choice> for Instr {
    fn from(instr: Choice) -> Instr {
        Instr::Choice(instr)
    }
}

impl From<Indexing> for Instr {
    fn from(instr: Indexing) -> Instr {
        Instr::Indexing(instr)
    }
}

impl From<Cut> for Instr {
    fn from(instr: Cut) -> Instr {
        Instr::Cut(instr)
    }
}

#[derive(Clone)]
pub enum Put {
    Variable(Rg, usize),
    Value(Rg, usize),
    UnsafeValue(usize, usize),
    Structure(Pi, usize),
    List(usize),
    Constant(Constant, usize),
}

impl fmt::Debug for Put {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Put::Variable(reg, i) => f
                .debug_tuple("Variable")
                .field(reg)
                .field(&Rg::X(*i))
                .finish(),
            Put::Value(reg, i) => {
                f.debug_tuple("Value").field(reg).field(&Rg::X(*i)).finish()
            }
            Put::UnsafeValue(n, i) => f
                .debug_tuple("UnsafeValue")
                .field(&Rg::Y(*n))
                .field(&Rg::X(*i))
                .finish(),
            Put::Structure(pi, i) => f
                .debug_tuple("Structure")
                .field(pi)
                .field(&Rg::X(*i))
                .finish(),
            Put::List(i) => f.debug_tuple("List").field(&Rg::X(*i)).finish(),
            Put::Constant(c, i) => f
                .debug_tuple("Constant")
                .field(c)
                .field(&Rg::X(*i))
                .finish(),
        }
    }
}

#[derive(Clone)]
pub enum Get {
    Variable(Rg, usize),
    Value(Rg, usize),
    Structure(Pi, usize),
    List(usize),
    Constant(Constant, usize),
}

impl fmt::Debug for Get {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Get::Variable(reg, i) => f
                .debug_tuple("Variable")
                .field(reg)
                .field(&Rg::X(*i))
                .finish(),
            Get::Value(reg, i) => {
                f.debug_tuple("Value").field(reg).field(&Rg::X(*i)).finish()
            }
            Get::Structure(pi, i) => f
                .debug_tuple("Structure")
                .field(pi)
                .field(&Rg::X(*i))
                .finish(),
            Get::List(i) => f.debug_tuple("List").field(&Rg::X(*i)).finish(),
            Get::Constant(c, i) => f
                .debug_tuple("Constant")
                .field(c)
                .field(&Rg::X(*i))
                .finish(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Set {
    Variable(Rg),
    Value(Rg),
    LocalValue(Rg),
    Constant(Constant),
    Void(usize),
}

#[derive(Debug, Clone)]
pub enum Unify {
    Variable(Rg),
    Value(Rg),
    LocalValue(Rg),
    Constant(Constant),
    Void(usize),
}

/*
/// Predicate address.
#[derive(Clone)]
pub enum Pa
pub enum Pr {
    Extrinsic(usize, usize),
    Intrinsic(fn(&mut Machine), usize),
}

impl fmt::Debug for Pr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Pr::Extrinsic(p, noa) => {
                f.debug_tuple("Extrinsic").field(p).field(noa).finish()
            }
            Pr::Intrinsic(p, noa) => {
                use std::mem;

                let p = unsafe { mem::transmute::<_, &fn()>(p) };
                f.debug_tuple("Intrinsic").field(p).field(noa).finish()
            }
        }
    }
}
// */
#[derive(Debug, Clone)]
pub enum Control {
    Allocate(usize),
    Deallocate,
    Call(Pi, usize),
    Execute(Pi),
    Proceed,
}

#[derive(Debug, Clone, Copy)]
pub enum Choice {
    TryMeElse(usize),
    RetryMeElse(usize),
    TrustMe,
    Try(usize),
    Retry(usize),
    Trust(usize),
}

#[derive(Debug, Clone)]
pub enum Indexing {
    SwitchOnTerm(u8, usize, usize, usize, usize), // n, V, C, L, S
    SwitchOnConstant(usize, Table<Constant, usize>), // n, T
    SwitchOnStructure(usize, Table<Pi, usize>),   // n, T
}

#[derive(Debug, Clone, Copy)]
pub enum Cut {
    Block,
    Neck,
    Get(Rg),
    Set(Rg),
    Cut(Rg),
}

/*
 * Instructions' definition.
 */

impl Machine {
    // Temporary solution.
    pub fn query<'a, 'b: 'a>(&'a mut self, instructions: &'b [Instr]) {
        log::info!("Query: {:?}", instructions);
        let p = self.code.len();
        self.code.extend(instructions.iter().cloned());
        self.p = p;
        self.cp = usize::MAX;
        // No interactive backtracking.
        for _i in 0.. {
            self.execute();
            // log::debug!("{:?}", self);
            log::info!("{:?}.", !self.fail);
            self.backtrack();
            if self.fail {
                break;
            }
        }
        // Beware of the code garbage collector.
        let shift = instructions.len();
        if self.code.len() > p + shift {
            self.code.drain(p..p + shift);
            self.pi_code
                .values_mut()
                .filter(|&&mut p0| p0 >= p)
                .for_each(|p| *p -= shift);
        } else {
            self.code.truncate(p);
        }
    }

    // First attempt: This is an important method, it will define/explain
    // important choices to be made.
    pub fn execute(&mut self) {
        loop {
            let instr = match self.code.get(self.p) {
                // TODO: Make the instruction smaller and `Copy`.
                // The entire machine needs to be mutable when executing a
                // call instruction. A call instruction should be able to
                // change the entire machine even `code`.
                Some(instr) => instr,
                None => {
                    // No more instruction.
                    break;
                }
            };
            // let instr = instr.clone();
            // Not nice.
            let instr = match instr.clone() {
                #[cfg(feature = "memory")]
                instr => self.control_memory(instr),
                #[cfg(not(feature = "memory"))]
                instr => instr,
            };
            // log::debug!("trail: {:?}", self.trail);
            // log::debug!("registers: {:?}", self.registers);
            // log::debug!("heap: {:?}", self.heap);
            // log::debug!("stack: {:?}", self.stack);
            // log::debug!("Frames: {:?} {:?} {:?}", self.b, self.e, self.frames);
            log::trace!("Instr: {:?} {:?}", self.p, instr);
            match instr {
                Instr::Put(instr) => self.execute_put(instr),
                Instr::Get(instr) => self.execute_get(instr),
                Instr::Set(instr) => self.execute_set(instr),
                Instr::Unify(instr) => self.execute_unify(instr),
                Instr::Control(instr) => self.execute_control(instr),
                /*
                Instr::Control(instr) => {
                    if log::log_enabled!(log::Level::Debug) {
                        use std::collections::HashSet;
                        use std::iter;

                        let mut visited = HashSet::new();
                        // let stack = &self.stack;
                        // let (mut b, mut e) = (self.b, self.e);
                        let mut pdl = Vec::new();
                        // log::debug!("trail: {:?}", self.trail);
                        // log::debug!("heap: {:?}", self.heap);
                        // log::debug!("stack: {:?}", self.stack);
                        iter::empty()
                            // .chain(
                            //     iter::from_fn(move || {
                            //         if b != 0 {
                            //             let n = stack[b].num().unwrap();
                            //             let addrs =
                            //                 (b + 1..).take(n).map(Addr::Stack);
                            //             b = stack[b + n + 3].num().unwrap();
                            //             Some(addrs)
                            //         } else {
                            //             None
                            //         }
                            //     })
                            //     .flatten(),
                            // )
                            // .chain(
                            //     iter::from_fn(move || {
                            //         if e != 0 {
                            //             let n = stack[e + 2].num().unwrap();
                            //             let addrs =
                            //                 (e + 3..).take(n).map(Addr::Stack);
                            //             e = stack[e].num().unwrap();
                            //             Some(addrs)
                            //         } else {
                            //             None
                            //         }
                            //     })
                            //     .flatten(),
                            // )
                            .chain((0..self.stack.len()).map(Addr::Stack))
                            .chain(self.heap.iter().enumerate().filter_map(
                                |(i, cell)| match cell {
                                    Cell::Fn(_) => None,
                                    _ => Some(Addr::Heap(i)),
                                },
                            ))
                            .for_each(|a0| {
                                pdl.push(a0);
                                while let Some(a0) = pdl.pop() {
                                    let a = self.deref(a0);
                                    match *self.store(a) {
                                        Cell::Ref(_) | Cell::Con(_) => (),
                                        Cell::Lis(v) => {
                                            if !visited.insert(a) {
                                                continue;
                                            }
                                            let arity = 2;
                                            pdl.extend(
                                                (0..arity)
                                                    .map(|i| Addr::Heap(v + i)),
                                            );
                                        }
                                        Cell::Str(v) => {
                                            if !visited.insert(a) {
                                                continue;
                                            }
                                            let arity = match &self.heap[v] {
                                                Cell::Fn(pi) => pi.arity(),
                                                _ => unreachable!(),
                                            };
                                            pdl.extend(
                                                (1..arity + 1)
                                                    .map(|i| Addr::Heap(v + i)),
                                            );
                                        }
                                        Cell::Fn(_) => unreachable!(),
                                    }
                                }
                            });
                    }
                    self.execute_control(instr);
                }
                // */
                Instr::Choice(instr) => self.execute_choice(instr),
                Instr::Indexing(instr) => self.execute_indexing(instr),
                Instr::Cut(instr) => self.execute_cut(instr),
            }
            // Check invariants.
            if log::log_enabled!(log::Level::Debug) {
                assert!(self.h == self.heap.len());
                assert!(!self.heap.iter().enumerate().any(|(i, cell)| {
                    let a = Addr::Heap(i);
                    match *cell {
                        Cell::Ref(a @ Addr::Reg(_)) => {
                            log::trace!("On the heap: {:?}", a);
                            false
                        }
                        Cell::Ref(a @ Addr::Stack(_)) => {
                            log::trace!("On the heap: {:?}", a);
                            true
                        }
                        Cell::Ref(a @ Addr::Heap(v)) if v >= self.h => {
                            log::trace!(
                                "On the heap {}: {:?} {:?}",
                                self.h,
                                a,
                                cell
                            );
                            true
                        }
                        ref cell @ Cell::Lis(v) if v > self.h => {
                            log::trace!(
                                "On the heap {}: {:?} {:?}",
                                self.h,
                                a,
                                cell
                            );
                            true
                        }
                        ref cell @ Cell::Str(v) if v >= self.h => {
                            log::trace!(
                                "On the heap {}: {:?} {:?}",
                                self.h,
                                a,
                                cell
                            );
                            true
                        }
                        _ => false,
                    }
                }));
                /*
                {
                    // Due to `Cut`.
                    let count0 = self.stack.len();
                    let mut count1 = 0;
                    let mut b = self.b;
                    while let Some(i) = b {
                        b = match self.frames[i] {
                            Frame::ChoicePoint { noa, b, .. } => {
                                count1 += noa;
                                b
                            }
                            _ => unreachable!(),
                        };
                    }
                    let mut e = self.e;
                    while let Some(i) = e {
                        e = match self.frames[i] {
                            Frame::Environment { n, ce, .. } => {
                                count1 += n;
                                ce
                            }
                            _ => unreachable!(),
                        };
                    }
                    if count0 != count1 {
                        log::error!("count: {} {}", count0, count1);
                        log::error!("B {:?} E {:?}", self.b, self.e);
                        log::error!("{:?}", self.frames);
                        panic!()
                    }
                }
                // */
                // Invariant the trail is always valid.
                //*
                self.trail.iter().for_each(|&a0| {
                    // log::debug!("t: {:?}", a0);
                    let a = self.deref(a0);
                    match self.store(a) {
                        Cell::Fn(pi) => panic!("{:?} {:?}", a0, pi),
                        _ => (),
                    }
                });
                match self.b {
                    Some(i) => match self.frames[i] {
                        Frame::ChoicePoint { bs, .. } => {
                            let b = Addr::Stack(bs);
                            assert!(!self.trail.iter().any(|&a0| {
                                if a0 >= b {
                                    log::error!("{:?}", a0);
                                }
                                a0 >= b
                            }))
                        }
                        _ => unreachable!(),
                    },
                    None => (),
                }
                // */
                // Invariant the stack is always valid.
                //*
                (0..self.stack.len()).map(Addr::Stack).for_each(|a0| {
                    // log::trace!("{:?}", a0);
                    let a = self.deref(a0);
                    match self.store(a) {
                        Cell::Fn(pi) => panic!("{:?} {:?}", a0, pi),
                        _ => (),
                    }
                });
                // */
                {
                    /*
                    use std::iter;

                    let stack = &self.stack;
                    let (mut b, mut e) = (self.b, self.e);
                    iter::empty()
                        .chain(iter::from_fn(move || {
                            if b != 0 {
                                let n = stack[b].num().unwrap();
                                let addrs = (b + 1..).take(n).map(Addr::Stack);
                                b = stack[b + n + 3].num().unwrap();
                                Some(addrs)
                            } else {
                                None
                            }
                        }).flatten())
                        .chain(iter::from_fn(move || {
                            if e != 0 {
                                let n = stack[e + 2].num().unwrap();
                                let addrs = (e + 3..).take(n).map(Addr::Stack);
                                e = stack[e].num().unwrap();
                                Some(addrs)
                            } else {
                                None
                            }
                        }).flatten())
                        .for_each(|a| {
                            self.deref(a);
                        });
                    // */
                }
            }
            // Backtracking is moved here. This could slow down the machine.
            // TODO: Verify the effect.
            if self.fail {
                self.backtrack();
                if self.fail {
                    break;
                }
            }
        }
    }

    // Page 14 and 23 of wambook.
    pub fn execute_put(&mut self, instr: Put) {
        match instr {
            Put::Variable(n, i) => match n {
                // Appendix B of wambook.
                Rg::X(n) => {
                    let h = self.h;
                    self.heap.push(Cell::Ref(Addr::Heap(h)));
                    self.registers[n] = self.heap[h].clone();
                    self.registers[i] = self.heap[h].clone();
                    self.h += 1;
                }
                Rg::Y(n) => {
                    let j = self.e.unwrap();
                    let n = match self.frames[j] {
                        Frame::Environment { es, .. } => es + n,
                        _ => unreachable!(),
                    };
                    let cell = Cell::Ref(Addr::Stack(n));
                    self.stack[n] = cell.clone();
                    self.registers[i] = cell
                }
            },
            Put::Value(n, i) => match n {
                Rg::X(n) => self.registers[i] = self.registers[n].clone(),
                Rg::Y(n) => {
                    let j = self.e.unwrap();
                    let n = match self.frames[j] {
                        Frame::Environment { es, .. } => es + n,
                        _ => unreachable!(),
                    };
                    self.registers[i] = self.stack[n].clone();
                }
            },
            Put::UnsafeValue(n, i) => {
                let j = self.e.unwrap();
                let (n, es) = match self.frames[j] {
                    Frame::Environment { es, .. } => (es + n, es),
                    _ => unreachable!(),
                };
                let addr = self.deref(Addr::Stack(n));
                match addr {
                    Addr::Stack(n) if n >= es => match &self.stack[n] {
                        Cell::Ref(_) => {
                            let h = self.h;
                            self.heap.push(Cell::Ref(Addr::Heap(h)));
                            self.bind(addr, Addr::Heap(h));
                            self.registers[i] = self.heap[h].clone();
                            self.h += 1;
                        }
                        cell => self.registers[i] = cell.clone(),
                    },
                    addr => self.registers[i] = self.store(addr).clone(),
                }
            }
            Put::Structure(pi, i) => {
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(pi));
                self.registers[i] = self.heap[h].clone();
                self.h += 2;
            }
            Put::List(i) => {
                let h = self.h;
                self.registers[i] = Cell::Lis(h);
            }
            Put::Constant(c, i) => self.registers[i] = Cell::Con(c),
        }
        self.p += 1;
    }

    // Page 18 and 23 of wambook.
    pub fn execute_get(&mut self, instr: Get) {
        match instr {
            Get::Variable(v, i) => match v {
                Rg::X(n) => self.registers[n] = self.registers[i].clone(),
                Rg::Y(n) => {
                    let j = self.e.unwrap();
                    let n = match self.frames[j] {
                        Frame::Environment { es, .. } => es + n,
                        _ => unreachable!(),
                    };
                    let cell = match self.registers[i].clone() {
                        cell @ Cell::Con(_) => cell,
                        cell => {
                            // Source: https://www.thefreelibrary.com/Garbage+collection+for+Prolog+based+on+WAM.-a06752023
                            if self.b > self.e {
                                self.trail(Addr::Stack(n))
                            }
                            cell
                        }
                    };
                    self.stack[n] = cell
                }
            },
            Get::Value(v, i) => {
                let v_n = match v {
                    Rg::X(n) => Addr::Reg(n),
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        Addr::Stack(n)
                    }
                };
                self.unify(v_n, Addr::Reg(i));
            }
            /*
            Get::UnsafeVariable(v, i) => match v {
                Rg::X(n) => self.registers[n] = self.registers[i].clone(),
                Rg::Y(n) => {
                    let e = self.e;
                    let idx = e + 3 + n;
                    *self.stack[idx].cell_mut().unwrap() =
                        self.registers[i].clone()
                }
            }
            // */
            Get::Structure(pi0, i) => {
                let a0 = self.deref(Addr::Reg(i));
                match *self.store(a0) {
                    Cell::Ref(_) => {
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(pi0));
                        self.bind(a0, Addr::Heap(h));
                        self.h += 2;
                        self.mode = Mode::Write;
                    }
                    Cell::Str(a) => {
                        if let Cell::Fn(pi) = &self.heap[a] {
                            if *pi == pi0 {
                                self.s = a + 1;
                                self.mode = Mode::Read;
                            } else {
                                self.fail = true;
                            }
                        } else {
                            unreachable!()
                        }
                    }
                    _ => self.fail = true,
                }
            }
            Get::List(i) => {
                let addr = self.deref(Addr::Reg(i));
                match *self.store(addr) {
                    Cell::Ref(_) => {
                        let h = self.h;
                        self.heap.push(Cell::Lis(h + 1));
                        self.bind(addr, Addr::Heap(h));
                        self.h += 1;
                        self.mode = Mode::Write;
                    }
                    Cell::Lis(a) => {
                        self.s = a;
                        self.mode = Mode::Read;
                    }
                    _ => self.fail = true,
                }
            }
            Get::Constant(c, i) => {
                let a = self.deref(Addr::Reg(i));
                match *self.store(a) {
                    Cell::Ref(_) => {
                        *self.store_mut(a) = Cell::Con(c);
                        self.trail(a);
                    }
                    Cell::Con(ref c1) => self.fail = c != *c1,
                    _ => self.fail = true,
                }
            }
        }
        self.p += 1;
    }

    // Page 14 and 23 of wambook.
    pub fn execute_set(&mut self, instr: Set) {
        match instr {
            Set::Variable(v) => {
                let h = self.h;
                self.heap.push(Cell::Ref(Addr::Heap(h)));
                match v {
                    Rg::X(n) => self.registers[n] = self.heap[h].clone(),
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        let cell = match self.heap[h].clone() {
                            cell @ Cell::Con(_) => cell,
                            cell => {
                                // Source: https://www.thefreelibrary.com/Garbage+collection+for+Prolog+based+on+WAM.-a06752023
                                if self.b > self.e {
                                    self.trail(Addr::Stack(n))
                                }
                                cell
                            }
                        };
                        self.stack[n] = cell
                    }
                }
                self.h += 1;
            }
            Set::Value(v) => {
                let cell = match v {
                    Rg::X(n) => &self.registers[n],
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        &self.stack[n]
                    }
                };
                self.heap.push(cell.clone());
                self.h += 1;
            }
            Set::LocalValue(v) => {
                let v_n = match v {
                    Rg::X(n) => Addr::Reg(n),
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        Addr::Stack(n)
                    }
                };
                let addr = self.deref(v_n);
                // self.trail(v_n); // More powerful trail.
                let h = self.h;
                if addr < Addr::Heap(h) {
                    match addr {
                        // TODO: Investigate why.
                        Addr::Reg(i) => {
                            self.heap.push(self.registers[i].clone())
                        }
                        Addr::Heap(a) => self.heap.push(self.heap[a].clone()),
                        _ => unreachable!(),
                    }
                } else {
                    self.heap.push(Cell::Ref(Addr::Heap(h)));
                    self.bind(addr, Addr::Heap(h));
                }
                self.h += 1;
            }
            Set::Constant(c) => {
                self.heap.push(Cell::Con(c));
                self.h += 1;
            }
            Set::Void(n) => {
                let h = self.h;
                self.heap
                    .extend((h..).take(n).map(Addr::Heap).map(Cell::Ref));
                self.h += n;
            }
        }
        self.p += 1;
    }

    // Page 18 and 23 of wambook.
    pub fn execute_unify(&mut self, instr: Unify) {
        match instr {
            Unify::Variable(v) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        match v {
                            Rg::X(n) => {
                                self.registers[n] = self.heap[s].clone()
                            }
                            Rg::Y(n) => {
                                let i = self.e.unwrap();
                                let n = match self.frames[i] {
                                    Frame::Environment { es, .. } => es + n,
                                    _ => unreachable!(),
                                };
                                let cell = match self.heap[s].clone() {
                                    cell @ Cell::Con(_) => cell,
                                    cell => {
                                        // Source: https://www.thefreelibrary.com/Garbage+collection+for+Prolog+based+on+WAM.-a06752023
                                        if self.b > self.e {
                                            self.trail(Addr::Stack(n))
                                        }
                                        cell
                                    }
                                };
                                self.stack[n] = cell
                            }
                        }
                    }
                    Mode::Write => {
                        let h = self.h;
                        self.heap.push(Cell::Ref(Addr::Heap(h)));
                        match v {
                            Rg::X(n) => {
                                self.registers[n] = self.heap[h].clone()
                            }
                            Rg::Y(n) => {
                                let i = self.e.unwrap();
                                let n = match self.frames[i] {
                                    Frame::Environment { es, .. } => es + n,
                                    _ => unreachable!(),
                                };
                                let cell = match self.heap[h].clone() {
                                    cell @ Cell::Con(_) => cell,
                                    cell => {
                                        // Source: https://www.thefreelibrary.com/Garbage+collection+for+Prolog+based+on+WAM.-a06752023
                                        if self.b > self.e {
                                            self.trail(Addr::Stack(n))
                                        }
                                        cell
                                    }
                                };
                                self.stack[n] = cell
                            }
                        }
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
            Unify::Value(v) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        match v {
                            Rg::X(n) => self.unify(Addr::Reg(n), Addr::Heap(s)),
                            Rg::Y(n) => {
                                let i = self.e.unwrap();
                                let n = match self.frames[i] {
                                    Frame::Environment { es, .. } => es + n,
                                    _ => unreachable!(),
                                };
                                self.unify(Addr::Stack(n), Addr::Heap(s))
                            }
                        }
                    }
                    Mode::Write => {
                        let cell = match v {
                            Rg::X(n) => &self.registers[n],
                            Rg::Y(n) => {
                                let i = self.e.unwrap();
                                let n = match self.frames[i] {
                                    Frame::Environment { es, .. } => es + n,
                                    _ => unreachable!(),
                                };
                                &self.stack[n]
                            }
                        };
                        self.heap.push(cell.clone());
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
            Unify::LocalValue(v) => {
                let v_n = match v {
                    Rg::X(n) => Addr::Reg(n),
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        Addr::Stack(n)
                    }
                };
                // self.trail(v_n); // More powerful trail.
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        self.unify(v_n, Addr::Heap(s))
                    }
                    Mode::Write => {
                        let addr = self.deref(v_n);
                        let h = self.h;
                        if addr < Addr::Heap(h) {
                            match addr {
                                // TODO: Investigate why.
                                Addr::Reg(i) => {
                                    self.heap.push(self.registers[i].clone())
                                }
                                Addr::Heap(a) => {
                                    self.heap.push(self.heap[a].clone())
                                }
                                _ => unreachable!(),
                            }
                        } else {
                            self.heap.push(Cell::Ref(Addr::Heap(h)));
                            self.bind(addr, Addr::Heap(h));
                        }
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
            Unify::Constant(c) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        let a = self.deref(Addr::Heap(s));
                        match *self.store(a) {
                            Cell::Ref(_) => {
                                *self.store_mut(a) = Cell::Con(c);
                                self.trail(a);
                            }
                            Cell::Con(ref c1) => self.fail = c != *c1,
                            _ => self.fail = true,
                        }
                    }
                    Mode::Write => {
                        self.heap.push(Cell::Con(c));
                        self.h += 1;
                    }
                }
                self.s += 1; // From wamerratum.txt
            }
            Unify::Void(n) => match self.mode {
                Mode::Read => self.s += n,
                Mode::Write => {
                    let h = self.h;
                    self.heap
                        .extend((h..).take(n).map(Addr::Heap).map(Cell::Ref));
                    self.h += n
                }
            },
        }
        self.p += 1;
    }

    // Page 21, 26 and 30 of wambook.
    pub fn execute_control(&mut self, instr: Control) {
        match instr {
            Control::Allocate(n) => {
                // Using `push`, so no arithmetic.
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let i = self.e.unwrap();
                        let (n, es) = match self.frames[i] {
                            Frame::Environment { n, es, .. } => (n, es),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(es + n);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Greater => {
                        let i = self.b.unwrap();
                        let (noa, bs) = match self.frames[i] {
                            Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(bs + noa);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Equal => {
                        assert!(self.b.is_none() && self.e.is_none())
                    }
                }
                let e = Some(self.frames.len());
                let es = self.stack.len();
                self.stack
                    .extend((es..).take(n).map(Addr::Stack).map(Cell::Ref));
                self.frames.push(Frame::Environment {
                    ce: self.e,
                    cp: self.cp,
                    n,
                    es,
                });
                self.e = e;
                self.p += 1;
            }
            Control::Deallocate => {
                let i = self.e.unwrap();
                let (ce, cp, es) = match self.frames[i] {
                    Frame::Environment { ce, cp, es, .. } => (ce, cp, es),
                    _ => unreachable!(),
                };
                if self.b < self.e {
                    self.stack.truncate(es);
                    self.frames.truncate(i);
                }
                self.cp = cp;
                self.e = ce;
                /* Delay
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let i = self.e.unwrap();
                        let (n, es) = match self.frames[i] {
                            Frame::Environment { n, es, .. } => (n, es),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(es + n);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Greater => {
                        let i = self.b.unwrap();
                        let (noa, bs) = match self.frames[i] {
                            Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(bs + noa);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Equal => {
                        assert!(self.b.is_none() && self.e.is_none())
                    }
                }
                self.tidy_trail();
                // */
                self.p += 1;
            }
            Control::Call(pi, n) => {
                self.noa = pi.arity();
                if self.b < self.e {
                    let i = self.e.unwrap();
                    match &mut self.frames[i] {
                        Frame::Environment { n: m, es, .. } => {
                            *m = n;
                            self.stack.truncate(*es + n)
                        }
                        _ => unreachable!(),
                    }
                }
                self.cp = self.p + 1;
                /*
                match pr {
                    Pr::Extrinsinc(p, noa) => {
                        self.noa = noa;
                        match p {
                            p if p >= isize::MAX as usize => {
                                let pi =
                                    self.unknown.get(self.p).unwrap().clone();
                                self.pi_code.get(pi).cloned().map(|pr| {
                                    self.code[self.p] =
                                        Instr::from(Control::Call(pr, n))
                                });
                                self.p = self.cp;
                                self.call(pi)
                            }
                            p => self.p = p,
                        }
                    }
                    Pr::Intrinsinc(f, noa) => {
                        self.noa = noa;
                        self.p = self.cp;
                        f(self)
                    }
                }
                // */
                self.call(pi);
                #[cfg(feature = "gc_memory")]
                {
                    self.gc(false);
                }
                // #[cfg(feature = "interrupt")]
                // {
                //     self.interrupt_handler();
                // }
            }
            Control::Execute(pi) => {
                self.noa = pi.arity();
                /*
                match pr {
                    Pr::Extrinsinc(p, noa) => {
                        self.noa = noa;
                        match p {
                            p if p >= isize::MAX as usize => {
                                let pi =
                                    self.unknown.get(self.p).unwrap().clone();
                                self.pi_code.get(pi).cloned().map(|pr| {
                                    self.code[self.p] =
                                        Instr::from(Control::Execute(pr))
                                });
                                self.p = self.cp;
                                self.call(pi)
                            }
                            p => self.p = p,
                        }
                    }
                    Pr::Intrinsinc(f, noa) => {
                        self.noa = noa;
                        self.p = self.cp;
                        f(self)
                    }
                }
                // */
                self.call(pi);
                #[cfg(feature = "gc_memory")]
                {
                    self.gc(false);
                }
                // #[cfg(feature = "interrupt")]
                // {
                //     self.interrupt_handler();
                // }
            }
            Control::Proceed => self.p = self.cp,
        }
    }

    // Page 39 of wambook.
    pub fn execute_choice(&mut self, instr: Choice) {
        match instr {
            Choice::TryMeElse(l) => {
                // Using `push`, so no arithmetic.
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let i = self.e.unwrap();
                        let (n, es) = match self.frames[i] {
                            Frame::Environment { n, es, .. } => (n, es),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(es + n);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Greater => {
                        let i = self.b.unwrap();
                        let (noa, bs) = match self.frames[i] {
                            Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(bs + noa);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Equal => {
                        assert!(self.b.is_none() && self.e.is_none())
                    }
                }
                let b = Some(self.frames.len());
                let bs = self.stack.len();
                let noa = self.noa;
                self.stack.extend(self.registers[..noa].iter().cloned());
                self.frames.push(Frame::ChoicePoint {
                    noa,
                    ce: self.e,
                    cp: self.cp,
                    b: self.b,
                    bp: self.p + l,
                    tr: self.tr,
                    h: self.h,
                    b0: self.b0,
                    bs,
                });
                self.b = b;
                self.hb = self.h;
                self.p += 1;
            }
            Choice::RetryMeElse(l) => {
                let i = self.b.unwrap();
                let (noa, ce, cp, b, tr, h, bs) = match &mut self.frames[i] {
                    Frame::ChoicePoint {
                        noa,
                        ce,
                        cp,
                        b,
                        bp,
                        tr,
                        h,
                        bs,
                        ..
                    } => {
                        *bp = self.p + l;
                        (*noa, *ce, *cp, *b, *tr, *h, *bs)
                    }
                    _ => unreachable!(),
                };
                self.noa = noa;
                self.registers[..noa]
                    .clone_from_slice(&self.stack[bs..][..noa]);
                self.e = ce;
                self.cp = cp;
                //
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = h;
                match b {
                    None => self.hb = 0,
                    Some(i) => {
                        // From wamerratum.txt
                        let hb = match self.frames[i] {
                            Frame::ChoicePoint { h, .. } => h,
                            _ => unreachable!(),
                        };
                        self.hb = hb
                    }
                }
                self.stack.truncate(bs + noa);
                self.frames.truncate(i + 1);
                self.heap.truncate(self.h);
                self.p += 1;
            }
            Choice::TrustMe => {
                let i = self.b.unwrap();
                let (noa, ce, cp, b, tr, h, bs) = match self.frames[i] {
                    Frame::ChoicePoint {
                        noa,
                        ce,
                        cp,
                        b,
                        tr,
                        h,
                        bs,
                        ..
                    } => (noa, ce, cp, b, tr, h, bs),
                    _ => unreachable!(),
                };
                self.noa = noa;
                self.registers[..noa]
                    .clone_from_slice(&self.stack[bs..][..noa]);
                self.e = ce;
                self.cp = cp;
                //
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = h;
                self.b = b;
                match b {
                    None => self.hb = 0,
                    Some(i) => {
                        // From wamerratum.txt
                        let hb = match self.frames[i] {
                            Frame::ChoicePoint { h, .. } => h,
                            _ => unreachable!(),
                        };
                        self.hb = hb
                    }
                }
                self.stack.truncate(bs);
                self.frames.truncate(i);
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let i = self.e.unwrap();
                        let (n, es) = match self.frames[i] {
                            Frame::Environment { n, es, .. } => (n, es),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(es + n);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Greater => {
                        let i = self.b.unwrap();
                        let noa = match self.frames[i] {
                            Frame::ChoicePoint { noa, .. } => noa,
                            _ => unreachable!(),
                        };
                        self.stack.truncate(bs + noa);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Equal => {
                        assert!(self.b.is_none() && self.e.is_none())
                    }
                }
                self.heap.truncate(self.h);
                self.p += 1;
            }
            Choice::Try(l) => {
                // Using `push`, so no arithmetic.
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let i = self.e.unwrap();
                        let (n, es) = match self.frames[i] {
                            Frame::Environment { n, es, .. } => (n, es),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(es + n);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Greater => {
                        let i = self.b.unwrap();
                        let (noa, bs) = match self.frames[i] {
                            Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(bs + noa);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Equal => {
                        assert!(self.b.is_none() && self.e.is_none())
                    }
                }
                let b = Some(self.frames.len());
                let bs = self.stack.len();
                let noa = self.noa;
                self.stack.extend(self.registers[..noa].iter().cloned());
                self.frames.push(Frame::ChoicePoint {
                    noa,
                    ce: self.e,
                    cp: self.cp,
                    b: self.b,
                    bp: self.p + 1,
                    tr: self.tr,
                    h: self.h,
                    b0: self.b0,
                    bs,
                });
                self.b = b;
                self.hb = self.h;
                self.p += l;
            }
            Choice::Retry(l) => {
                let i = self.b.unwrap();
                let (noa, ce, cp, b, tr, h, bs) = match &mut self.frames[i] {
                    Frame::ChoicePoint {
                        noa,
                        ce,
                        cp,
                        b,
                        bp,
                        tr,
                        h,
                        bs,
                        ..
                    } => {
                        *bp = self.p + 1;
                        (*noa, *ce, *cp, *b, *tr, *h, *bs)
                    }
                    _ => unreachable!(),
                };
                self.noa = noa;
                self.registers[..noa]
                    .clone_from_slice(&self.stack[bs..][..noa]);
                self.e = ce;
                self.cp = cp;
                //
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = h;
                match b {
                    None => self.hb = 0,
                    Some(i) => {
                        // From wamerratum.txt
                        let hb = match self.frames[i] {
                            Frame::ChoicePoint { h, .. } => h,
                            _ => unreachable!(),
                        };
                        self.hb = hb
                    }
                }
                self.stack.truncate(bs + noa);
                self.frames.truncate(i + 1);
                self.heap.truncate(self.h);
                self.p += l;
            }
            Choice::Trust(l) => {
                let i = self.b.unwrap();
                let (noa, ce, cp, b, tr, h, bs) = match self.frames[i] {
                    Frame::ChoicePoint {
                        noa,
                        ce,
                        cp,
                        b,
                        tr,
                        h,
                        bs,
                        ..
                    } => (noa, ce, cp, b, tr, h, bs),
                    _ => unreachable!(),
                };
                self.noa = noa;
                self.registers[..noa]
                    .clone_from_slice(&self.stack[bs..][..noa]);
                self.e = ce;
                self.cp = cp;
                //
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = h;
                self.b = b;
                match b {
                    None => self.hb = 0,
                    Some(i) => {
                        // From wamerratum.txt
                        let hb = match self.frames[i] {
                            Frame::ChoicePoint { h, .. } => h,
                            _ => unreachable!(),
                        };
                        self.hb = hb
                    }
                }
                self.stack.truncate(bs);
                self.frames.truncate(i);
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let i = self.e.unwrap();
                        let (n, es) = match self.frames[i] {
                            Frame::Environment { n, es, .. } => (n, es),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(es + n);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Greater => {
                        let i = self.b.unwrap();
                        let (noa, bs) = match self.frames[i] {
                            Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                            _ => unreachable!(),
                        };
                        self.stack.truncate(bs + noa);
                        self.frames.truncate(i + 1);
                    }
                    Ordering::Equal => {
                        assert!(self.b.is_none() && self.e.is_none())
                    }
                }
                self.heap.truncate(self.h);
                self.p += l;
            }
        }
    }

    // Based on page 111 of wambook.
    pub fn execute_indexing(&mut self, instr: Indexing) {
        match instr {
            Indexing::SwitchOnTerm(n, v, c, l, s) => {
                let a = self.deref(Addr::Reg(n as _));
                let m = match self.store(a) {
                    Cell::Ref(_) => v,
                    Cell::Con(_) => c,
                    Cell::Lis(_) => l,
                    Cell::Str(_) => s,
                    Cell::Fn(_) => unreachable!(),
                };
                self.p += m;
                self.fail = m == 0;
            }
            Indexing::SwitchOnConstant(n, table) => {
                let a = self.deref(Addr::Reg(n));
                let constant = match self.store(a) {
                    Cell::Con(ref c) => c,
                    _ => unreachable!(),
                };
                match table.get(constant) {
                    Some(l) => self.p += *l,
                    None => self.fail = true,
                }
            }
            Indexing::SwitchOnStructure(n, table) => {
                let a = self.deref(Addr::Reg(n));
                let pi = match *self.store(a) {
                    Cell::Str(v) => match self.heap[v] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                match table.get(pi) {
                    Some(l) => self.p += *l,
                    None => self.fail = true,
                }
            }
        }
    }

    // Based on page 111 of wambook.
    pub fn execute_cut(&mut self, instr: Cut) {
        match instr {
            Cut::Block => self.b0 = self.b,
            Cut::Neck => {
                if self.b > self.b0 {
                    self.b = self.b0;
                    match self.b {
                        None => self.hb = 0,
                        Some(i) => {
                            // From wamerratum.txt
                            let hb = match self.frames[i] {
                                Frame::ChoicePoint { h, .. } => h,
                                _ => unreachable!(),
                            };
                            self.hb = hb
                        }
                    }
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let i = self.e.unwrap();
                            let (n, es) = match self.frames[i] {
                                Frame::Environment { n, es, .. } => (n, es),
                                _ => unreachable!(),
                            };
                            self.stack.truncate(es + n);
                            self.frames.truncate(i + 1);
                        }
                        Ordering::Greater => {
                            let i = self.b.unwrap();
                            let (noa, bs) = match self.frames[i] {
                                Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                                _ => unreachable!(),
                            };
                            self.stack.truncate(bs + noa);
                            self.frames.truncate(i + 1);
                        }
                        Ordering::Equal => {
                            assert!(self.b.is_none() && self.e.is_none())
                        }
                    }
                    self.tidy_trail();
                }
            }
            Cut::Get(v) => {
                let b0 = match self.b0 {
                    Some(b0) => b0 as isize,
                    None => -1,
                };
                let number = Number::from(b0);
                let constant = Constant::Number(Num::from(number));
                let cell = Cell::Con(constant);
                match v {
                    Rg::X(n) => self.registers[n] = cell,
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        self.stack[n] = cell
                    }
                }
            }
            Cut::Set(v) => {
                let cell = match v {
                    Rg::X(n) => &self.registers[n],
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        &self.stack[n]
                    }
                };
                let b0 = match cell {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => n.to_usize(),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                self.b0 = b0;
            }
            Cut::Cut(v) => {
                let cell = match v {
                    Rg::X(n) => &self.registers[n],
                    Rg::Y(n) => {
                        let i = self.e.unwrap();
                        let n = match self.frames[i] {
                            Frame::Environment { es, .. } => es + n,
                            _ => unreachable!(),
                        };
                        &self.stack[n]
                    }
                };
                let b0 = match cell {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => n.to_usize(),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                if self.b > b0 {
                    self.b = b0;
                    match self.b {
                        None => self.hb = 0,
                        Some(i) => {
                            // From wamerratum.txt
                            let hb = match self.frames[i] {
                                Frame::ChoicePoint { h, .. } => h,
                                _ => unreachable!(),
                            };
                            self.hb = hb
                        }
                    }
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let i = self.e.unwrap();
                            let (n, es) = match self.frames[i] {
                                Frame::Environment { n, es, .. } => (n, es),
                                _ => unreachable!(),
                            };
                            self.stack.truncate(es + n);
                            self.frames.truncate(i + 1);
                        }
                        Ordering::Greater => {
                            let i = self.b.unwrap();
                            let (noa, bs) = match self.frames[i] {
                                Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                                _ => unreachable!(),
                            };
                            self.stack.truncate(bs + noa);
                            self.frames.truncate(i + 1);
                        }
                        Ordering::Equal => {
                            assert!(self.b.is_none() && self.e.is_none())
                        }
                    }
                    self.tidy_trail();
                }
            }
        }
        self.p += 1;
    }
}
