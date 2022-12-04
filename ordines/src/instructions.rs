use log;
use prolog::{Constant, Num, Number};

use crate::machine::{Addr, Cell, Machine, Mode, Pi};
use crate::stack;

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
        log::info!("query: {:?}", instructions);
        let p = self.code.len();
        self.code.extend(instructions.iter().cloned());
        self.p = p;
        self.cp = usize::MAX;
        // No interactive backtracking.
        for _i in 0.. {
            self.execute();
            // eprintln!("{} Heap({:?}) Stack({:?})", _i, self.heap, self.stack);
            // eprintln!("{:?}", self);
            // eprintln!("{:?}.", !self.fail);
            if self.b != 0 {
                self.backtrack();
            } else {
                break;
            }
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
            let instr = instr.clone();
            log::trace!("Instr: {:?} {:?}", self.p, instr);
            match instr {
                Instr::Put(instr) => self.execute_put(instr),
                Instr::Get(instr) => self.execute_get(instr),
                Instr::Set(instr) => self.execute_set(instr),
                Instr::Unify(instr) => self.execute_unify(instr),
                Instr::Control(instr) => self.execute_control(instr),
                Instr::Choice(instr) => self.execute_choice(instr),
                Instr::Indexing(instr) => self.execute_indexing(instr),
                Instr::Cut(instr) => self.execute_cut(instr),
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
                    let e = self.e;
                    let idx = e + 3 + n;
                    let cell = Cell::Ref(Addr::Stack(idx));
                    self.stack[idx] = stack::Cell::Cell(cell.clone());
                    self.registers[i] = cell;
                }
            },
            Put::Value(n, i) => match n {
                Rg::X(n) => self.registers[i] = self.registers[n].clone(),
                Rg::Y(n) => {
                    let e = self.e;
                    let idx = e + 3 + n;
                    self.registers[i] = self.stack[idx].cell().unwrap().clone();
                }
            },
            Put::UnsafeValue(n, i) => {
                let e = self.e;
                let addr = self.deref(Addr::Stack(e + 3 + n));
                if addr < Addr::Stack(e) {
                    self.registers[i] = self.store(addr).clone()
                } else if let Addr::Stack(idx) = addr {
                    let cell = self.stack[idx].cell().unwrap();
                    match cell {
                        Cell::Ref(_) => {
                            let h = self.h;
                            self.heap.push(Cell::Ref(Addr::Heap(h)));
                            self.bind(addr, Addr::Heap(h));
                            self.registers[i] = self.heap[h].clone();
                            self.h += 1;
                        }
                        cell => self.registers[i] = cell.clone(),
                    }
                } else {
                    unreachable!()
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
                    let e = self.e;
                    let idx = e + 3 + n;
                    *self.stack[idx].cell_mut().unwrap() =
                        self.registers[i].clone()
                }
            },
            Get::Value(v, i) => {
                let v_n = match v {
                    Rg::X(n) => Addr::Reg(n),
                    Rg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        Addr::Stack(idx)
                    }
                };
                self.unify(v_n, Addr::Reg(i));
            }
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
                        let e = self.e;
                        let idx = e + 3 + n;
                        *self.stack[idx].cell_mut().unwrap() =
                            self.heap[h].clone()
                    }
                }
                self.h += 1;
            }
            Set::Value(v) => {
                let cell = match v {
                    Rg::X(n) => &self.registers[n],
                    Rg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        self.stack[idx].cell().unwrap()
                    }
                };
                self.heap.push(cell.clone());
                self.h += 1;
            }
            Set::LocalValue(v) => {
                let v_n = match v {
                    Rg::X(n) => Addr::Reg(n),
                    Rg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        Addr::Stack(idx)
                    }
                };
                let addr = self.deref(v_n);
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
                    .extend((0..n).map(|i| Cell::Ref(Addr::Heap(h + i))));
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
                                let e = self.e;
                                let idx = e + 3 + n;
                                let cell = self.heap[s].clone();
                                *self.stack[idx].cell_mut().unwrap() = cell;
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
                                let e = self.e;
                                let idx = e + 3 + n;
                                let cell = self.heap[h].clone();
                                *self.stack[idx].cell_mut().unwrap() = cell;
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
                                let e = self.e;
                                let idx = e + 3 + n;
                                self.unify(Addr::Stack(idx), Addr::Heap(s))
                            }
                        }
                    }
                    Mode::Write => {
                        let cell = match v {
                            Rg::X(n) => &self.registers[n],
                            Rg::Y(n) => {
                                let e = self.e;
                                let idx = e + 3 + n;
                                self.stack[idx].cell().unwrap()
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
                        let e = self.e;
                        let idx = e + 3 + n;
                        Addr::Stack(idx)
                    }
                };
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
                        .extend((0..n).map(|i| Cell::Ref(Addr::Heap(h + i))));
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
                        let e = self.e;
                        let n = self.stack[e + 2].num().unwrap();
                        self.stack.truncate(e + 3 + n);
                    }
                    Ordering::Greater => {
                        let b = self.b;
                        let n = self.stack[b].num().unwrap();
                        self.stack.truncate(b + n + 8);
                    }
                    Ordering::Equal => (),
                }
                self.stack.push(stack::Cell::E);
                let e = self.stack.len();
                self.stack.extend_from_slice(&[
                    stack::Cell::Num(self.e),
                    stack::Cell::Num(self.cp),
                    stack::Cell::Num(n),
                ]);
                self.stack.extend((0..n).map(|i| {
                    stack::Cell::Cell(Cell::Ref(Addr::Stack(e + 3 + i)))
                }));
                self.e = e;
                self.p += 1;
            }
            Control::Deallocate => {
                let e = self.e;
                self.cp = self.stack[e + 1].num().unwrap();
                self.e = self.stack[e].num().unwrap();
                if self.b < e {
                    // For low-level query, this is required.
                    // TODO: Reset the stack and the heap at the end of `query`.
                    self.stack.truncate(e);
                    assert!(self.stack.pop().unwrap() == stack::Cell::E);
                }
                self.p += 1;
            }
            Control::Call(pi, n) => {
                self.noa = pi.arity();
                let e = self.e;
                if self.b < e {
                    *self.stack[e + 2].num_mut().unwrap() = n;
                    self.stack.truncate(e + 3 + n);
                }
                self.cp = self.p + 1;
                self.call(pi)
            }
            Control::Execute(pi) => {
                self.noa = pi.arity();
                self.call(pi)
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
                        let e = self.e;
                        let n = self.stack[e + 2].num().unwrap();
                        self.stack.truncate(e + 3 + n);
                    }
                    Ordering::Greater => {
                        let b = self.b;
                        let n = self.stack[b].num().unwrap();
                        self.stack.truncate(b + n + 8);
                    }
                    Ordering::Equal => (),
                }
                self.stack.push(stack::Cell::B);
                let b = self.stack.len();
                self.stack.push(stack::Cell::Num(self.noa));
                let n = self.noa;
                self.stack.extend(
                    self.registers[..n].iter().cloned().map(stack::Cell::Cell),
                );
                self.stack.extend_from_slice(&[
                    stack::Cell::Num(self.e),
                    stack::Cell::Num(self.cp),
                    stack::Cell::Num(self.b),
                    stack::Cell::Num(self.p + l),
                    stack::Cell::Num(self.tr),
                    stack::Cell::Num(self.h),
                    stack::Cell::Num(self.b0),
                ]);
                self.b = b;
                self.hb = self.h;
                self.p += 1;
            }
            Choice::RetryMeElse(l) => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                // This is required to allow nested Choice, especially in
                // instructions for subsequences.
                self.noa = n;
                self.registers[..n]
                    // .clone_from_slice(&self.stack[b + 1..][..n]);
                    .iter_mut()
                    .zip(self.stack[b + 1..][..n].iter())
                    .for_each(|(r, s)| *r = s.cell().unwrap().clone());
                self.e = self.stack[b + n + 1].num().unwrap();
                self.cp = self.stack[b + n + 2].num().unwrap();
                *self.stack[b + n + 4].num_mut().unwrap() = self.p + l;
                let tr = self.stack[b + n + 5].num().unwrap();
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = self.stack[b + n + 6].num().unwrap();
                self.hb = self.h;
                self.stack.truncate(b + n + 8);
                self.heap.truncate(self.h);
                self.p += 1;
            }
            Choice::TrustMe => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                self.noa = n;
                self.registers[..n]
                    // .clone_from_slice(&self.stack[b + 1..][..n]);
                    .iter_mut()
                    .zip(self.stack[b + 1..][..n].iter())
                    .for_each(|(r, s)| *r = s.cell().unwrap().clone());
                self.e = self.stack[b + n + 1].num().unwrap();
                self.cp = self.stack[b + n + 2].num().unwrap();
                let tr = self.stack[b + n + 5].num().unwrap();
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = self.stack[b + n + 6].num().unwrap();
                self.b = self.stack[b + n + 3].num().unwrap();
                self.hb = self.h;
                self.stack.truncate(b);
                assert!(self.stack.pop().unwrap() == stack::Cell::B);
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let e = self.e;
                        let n = self.stack[e + 2].num().unwrap();
                        self.stack.truncate(e + 3 + n);
                    }
                    Ordering::Greater => {
                        let b = self.b;
                        let n = self.stack[b].num().unwrap();
                        self.stack.truncate(b + n + 8);
                    }
                    Ordering::Equal => (),
                }
                self.heap.truncate(self.h);
                self.p += 1;
            }
            Choice::Try(l) => {
                // Using `push`, so no arithmetic.
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let e = self.e;
                        let n = self.stack[e + 2].num().unwrap();
                        self.stack.truncate(e + 3 + n);
                    }
                    Ordering::Greater => {
                        let b = self.b;
                        let n = self.stack[b].num().unwrap();
                        self.stack.truncate(b + n + 8);
                    }
                    Ordering::Equal => (),
                }
                self.stack.push(stack::Cell::B);
                let b = self.stack.len();
                self.stack.push(stack::Cell::Num(self.noa));
                let n = self.noa;
                self.stack.extend(
                    self.registers[..n].iter().cloned().map(stack::Cell::Cell),
                );
                self.stack.extend_from_slice(&[
                    stack::Cell::Num(self.e),
                    stack::Cell::Num(self.cp),
                    stack::Cell::Num(self.b),
                    stack::Cell::Num(self.p + 1),
                    stack::Cell::Num(self.tr),
                    stack::Cell::Num(self.h),
                    stack::Cell::Num(self.b0),
                ]);
                self.b = b;
                self.hb = self.h;
                self.p += l;
            }
            Choice::Retry(l) => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                self.noa = n;
                self.registers[..n]
                    // .clone_from_slice(&self.stack[b + 1..][..n]);
                    .iter_mut()
                    .zip(self.stack[b + 1..][..n].iter())
                    .for_each(|(r, s)| *r = s.cell().unwrap().clone());
                self.e = self.stack[b + n + 1].num().unwrap();
                self.cp = self.stack[b + n + 2].num().unwrap();
                *self.stack[b + n + 4].num_mut().unwrap() = self.p + 1;
                let tr = self.stack[b + n + 5].num().unwrap();
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = self.stack[b + n + 6].num().unwrap();
                self.hb = self.h;
                self.stack.truncate(b + n + 8);
                self.heap.truncate(self.h);
                self.p += l;
            }
            Choice::Trust(l) => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                self.noa = n;
                self.registers[..n]
                    // .clone_from_slice(&self.stack[b + 1..][..n]);
                    .iter_mut()
                    .zip(self.stack[b + 1..][..n].iter())
                    .for_each(|(r, s)| *r = s.cell().unwrap().clone());
                self.e = self.stack[b + n + 1].num().unwrap();
                self.cp = self.stack[b + n + 2].num().unwrap();
                let tr = self.stack[b + n + 5].num().unwrap();
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = self.stack[b + n + 6].num().unwrap();
                self.b = self.stack[b + n + 3].num().unwrap();
                self.hb = self.h;
                self.stack.truncate(b);
                assert!(self.stack.pop().unwrap() == stack::Cell::B);
                match self.b.cmp(&self.e) {
                    Ordering::Less => {
                        let e = self.e;
                        let n = self.stack[e + 2].num().unwrap();
                        self.stack.truncate(e + 3 + n);
                    }
                    Ordering::Greater => {
                        let b = self.b;
                        let n = self.stack[b].num().unwrap();
                        self.stack.truncate(b + n + 8);
                    }
                    Ordering::Equal => (),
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
                    // From wamerratum.txt
                    // let n = self.stack[b].num().unwrap();
                    // self.hb = self.stack[b + n + 6].num().unwrap();

                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let n = self.stack[e + 2].num().unwrap();
                            self.stack.truncate(e + 3 + n);
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let n = self.stack[b].num().unwrap();
                            self.stack.truncate(b + n + 8);
                        }
                        Ordering::Equal => (),
                    }
                    self.tidy_trail();
                }
            }
            Cut::Get(v) => {
                let b0 = self.b0;
                let number = Number::from(b0);
                let constant = Constant::Number(Num::from(number));
                let cell = Cell::Con(constant);
                match v {
                    Rg::X(n) => self.registers[n] = cell,
                    Rg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        *self.stack[idx].cell_mut().unwrap() = cell;
                    }
                }
            }
            Cut::Set(v) => {
                let cell = match v {
                    Rg::X(n) => &self.registers[n],
                    Rg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        self.stack[idx].cell().unwrap()
                    }
                };
                let b0 = match cell {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => n.to_usize().unwrap(),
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
                        let e = self.e;
                        let idx = e + 3 + n;
                        self.stack[idx].cell().unwrap()
                    }
                };
                let b0 = match cell {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => n.to_usize().unwrap(),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                if self.b > b0 {
                    self.b = b0;
                    // From wamerratum.txt
                    // let n = self.stack[b].num().unwrap();
                    // self.hb = self.stack[b + n + 6].num().unwrap();

                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let e = self.e;
                            let n = self.stack[e + 2].num().unwrap();
                            self.stack.truncate(e + 3 + n);
                        }
                        Ordering::Greater => {
                            let b = self.b;
                            let n = self.stack[b].num().unwrap();
                            self.stack.truncate(b + n + 8);
                        }
                        Ordering::Equal => (),
                    }
                    self.tidy_trail();
                }
            }
        }
        self.p += 1;
    }
}
