use crate::clause;
use crate::machine;
use crate::machine::{Addr, Machine, Mode};
use crate::stack;
use prolog_number::Number;
use prolog_parser::Constant;

use std::cmp::Ordering;
use std::fmt;

// This data structure resembles `Addr`.
// An alternatives data structure `pub struct Reg(usize);` and use one bit
// for heap or stack.
// Page 27 of wambook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reg {
    X(usize), // Temporary variables: variables on the registers.
    Y(usize), // Permanent variables: local variables on the stack.
}

/*
 * Instructions's declarations and basic implementations.
 */

// This data structure adds an extra `mem::size_of::<usize>()` for the tag.
#[derive(Debug, Clone)]
pub enum Instr {
    Choice(ChoiceInstruction),
    Control(ControlInstruction),
    Cut(CutInstruction),
    Fact(FactInstruction),
    // Indexing(IndexingInstruction),
    Query(QueryInstruction),
}

impl From<ChoiceInstruction> for Instr {
    fn from(instr: ChoiceInstruction) -> Instr {
        Instr::Choice(instr)
    }
}

impl From<ControlInstruction> for Instr {
    fn from(instr: ControlInstruction) -> Instr {
        Instr::Control(instr)
    }
}

impl From<CutInstruction> for Instr {
    fn from(instr: CutInstruction) -> Instr {
        Instr::Cut(instr)
    }
}

impl From<FactInstruction> for Instr {
    fn from(instr: FactInstruction) -> Instr {
        Instr::Fact(instr)
    }
}

impl From<QueryInstruction> for Instr {
    fn from(instr: QueryInstruction) -> Instr {
        Instr::Query(instr)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ChoiceInstruction {
    TryMeElse(usize),
    RetryMeElse(usize),
    TrustMe,
}

#[derive(Debug, Clone)]
pub enum ControlInstruction {
    Call(clause::Pi),
    Proceed,
    Allocate(usize),
    Deallocate,
    Execute(clause::Pi),
}

#[derive(Debug, Clone, Copy)]
pub enum CutInstruction {
    BlockCut,
    NeckCut,
    GetLevel(Reg),
    SetLevel(Reg),
    Cut(Reg),
}

#[derive(Clone)]
pub enum FactInstruction {
    GetStructure(clause::Pi, usize),
    UnifyVariable(Reg),
    UnifyValue(Reg),
    GetVariable(Reg, usize),
    GetValue(Reg, usize),
    GetConstant(Constant, usize),
    UnifyConstant(Constant),
    GetList(usize),
    UnifyVoid(usize),
    UnifyLocalValue(Reg),
}

impl fmt::Debug for FactInstruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FactInstruction::GetStructure(pi, i) => f
                .debug_tuple("GetStructure")
                .field(pi)
                .field(&Reg::X(*i))
                .finish(),
            FactInstruction::UnifyVariable(reg) => {
                f.debug_tuple("UnifyVariable").field(reg).finish()
            }
            FactInstruction::UnifyValue(reg) => {
                f.debug_tuple("UnifyValue").field(reg).finish()
            }
            FactInstruction::GetVariable(reg, i) => f
                .debug_tuple("GetVariable")
                .field(reg)
                .field(&Reg::X(*i))
                .finish(),
            FactInstruction::GetValue(reg, i) => f
                .debug_tuple("GetValue")
                .field(reg)
                .field(&Reg::X(*i))
                .finish(),
            FactInstruction::GetConstant(c, i) => f
                .debug_tuple("GetConstant")
                .field(c)
                .field(&Reg::X(*i))
                .finish(),
            FactInstruction::UnifyConstant(c) => {
                f.debug_tuple("UnifyConstant").field(c).finish()
            }
            FactInstruction::GetList(i) => {
                f.debug_tuple("GetList").field(&Reg::X(*i)).finish()
            }
            FactInstruction::UnifyVoid(n) => {
                f.debug_tuple("UnifyVoid").field(n).finish()
            }
            FactInstruction::UnifyLocalValue(reg) => {
                f.debug_tuple("UnifyLocalValue").field(reg).finish()
            }
        }
    }
}

#[derive(Clone)]
pub enum QueryInstruction {
    PutStructure(clause::Pi, usize),
    SetVariable(Reg),
    SetValue(Reg),
    PutVariable(Reg, usize),
    PutValue(Reg, usize),
    PutConstant(Constant, usize),
    SetConstant(Constant),
    PutList(usize),
    SetVoid(usize),
    PutUnsafeValue(usize, usize),
    SetLocalValue(Reg),
}

impl fmt::Debug for QueryInstruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryInstruction::PutStructure(pi, i) => f
                .debug_tuple("PutStructure")
                .field(pi)
                .field(&Reg::X(*i))
                .finish(),
            QueryInstruction::SetVariable(reg) => {
                f.debug_tuple("SetVariable").field(reg).finish()
            }
            QueryInstruction::SetValue(reg) => {
                f.debug_tuple("SetValue").field(reg).finish()
            }
            QueryInstruction::PutVariable(reg, i) => f
                .debug_tuple("PutVariable")
                .field(reg)
                .field(&Reg::X(*i))
                .finish(),
            QueryInstruction::PutValue(reg, i) => f
                .debug_tuple("PutValue")
                .field(reg)
                .field(&Reg::X(*i))
                .finish(),
            QueryInstruction::PutConstant(c, i) => f
                .debug_tuple("PutConstant")
                .field(c)
                .field(&Reg::X(*i))
                .finish(),
            QueryInstruction::SetConstant(c) => {
                f.debug_tuple("SetConstant").field(c).finish()
            }
            QueryInstruction::PutList(i) => {
                f.debug_tuple("PutList").field(&Reg::X(*i)).finish()
            }
            QueryInstruction::SetVoid(n) => {
                f.debug_tuple("SetVoid").field(n).finish()
            }
            QueryInstruction::PutUnsafeValue(n, i) => f
                .debug_tuple("PutUnsafeValue")
                .field(&Reg::Y(*n))
                .field(&Reg::X(*i))
                .finish(),
            QueryInstruction::SetLocalValue(reg) => {
                f.debug_tuple("SetLocalValue").field(reg).finish()
            }
        }
    }
}

/*
 * Instructions' definition.
 */

impl Machine {
    // Temporary solution.
    pub fn query<'a, 'b: 'a>(&'a mut self, instructions: &'b [Instr]) {
        // Atom/Char could be implemented as an enum like `Number`.
        // TODO: Implement a code pointer.
        // Use one bit to distinguish query from normal code.
        let cp = self.codes.len();
        // eprintln!("instr: {:?}", instructions);
        self.codes.extend(instructions.iter().cloned());
        // self.codes
        //     .iter()
        //     .enumerate()
        //     .for_each(|c| eprintln!("{:?}", c));
        debug_assert!(self.p == cp);
        // eprintln!("codes: {:?}", self.codes);
        self.cp = self.codes.len();
        // No interactive backtracking.
        for _i in 0.. {
            self.execute();
            // eprintln!("{} Heap({:?}) Stack({:?})", _i, self.heap, self.stack);
            // eprintln!("{:?}", self);
            if self.b != 0 {
                self.backtrack();
            } else {
                break;
            }
            if self.fail {
                break;
            }
        }
        self.codes.truncate(cp);
        self.p = cp;
    }

    // First attempt: This is an important method, it will define/explain
    // important choices to be made.
    pub fn execute(&mut self) {
        loop {
            let instr = match self.codes.get(self.p) {
                // TODO: Make the instruction smaller and `Copy`.
                // The entire machine needs to be mutable when executing a
                // call instruction. A call instruction should be able to
                // change the entire machine even `codes`.
                Some(instr) => instr,
                None => {
                    // No more instruction.
                    break;
                }
            };
            let instr = instr.clone();
            /* TODO: Investigate this.
            let instr = match instr {
                Instr::Fact(instr) => Instr::Fact(instr.clone()),
                Instr::Query(instr) => Instr::Query(instr.clone()),
                Instr::Choice(instr) => Instr::Choice(*instr),
                Instr::Control(instr) => Instr::Control(*instr),
                Instr::Cut(instr) => Instr::Cut(*instr),
            };
            // */
            // eprintln!("Instr: {:?} {:?}", self.p, instr);
            match instr {
                Instr::Choice(instr) => self.execute_choice(instr),
                Instr::Control(instr) => self.execute_control(instr),
                Instr::Cut(instr) => self.execute_cut(instr),
                Instr::Fact(instr) => self.execute_fact(instr),
                Instr::Query(instr) => self.execute_query(instr),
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

    // Page 39 of wambook.
    pub fn execute_choice(&mut self, instr: ChoiceInstruction) {
        match instr {
            ChoiceInstruction::TryMeElse(l) => {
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
            }
            ChoiceInstruction::RetryMeElse(l) => {
                let b = self.b;
                let e = self.e;
                let n = self.stack[b].num().unwrap();
                self.registers[..n]
                    .iter_mut()
                    .zip(self.stack[b + 1..b + 1 + n].iter())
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
                if b < e {
                    self.stack.truncate(e);
                    assert!(self.stack.pop().unwrap() == stack::Cell::E);
                }
                self.heap.truncate(self.h);
                // if self.heap.capacity() > self.heap.len() * 2 {
                //     self.heap.shrink_to_fit()
                // }
            }
            ChoiceInstruction::TrustMe => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                self.registers[..n]
                    .iter_mut()
                    .zip(self.stack[b + 1..b + 1 + n].iter())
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
                self.heap.truncate(self.h);
                // if self.heap.capacity() > self.heap.len() * 2 {
                //     self.heap.shrink_to_fit()
                // }
            }
        }
        self.p += 1;
    }

    // Page 21, 26 and 30 of wambook.
    pub fn execute_control(&mut self, instr: ControlInstruction) {
        match instr {
            ControlInstruction::Call(pi) => {
                self.cp = self.p + 1;
                self.call(pi)
            }
            ControlInstruction::Proceed => self.p = self.cp,
            ControlInstruction::Allocate(n) => {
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
                    stack::Cell::Cell(machine::Cell::Ref(Addr::Stack(
                        e + 3 + i,
                    )))
                }));
                self.e = e;
                self.p += 1;
            }
            ControlInstruction::Deallocate => {
                let e = self.e;
                self.cp = self.stack[e + 1].num().unwrap();
                self.e = self.stack[e].num().unwrap();
                if self.b < e {
                    self.stack.truncate(e);
                    assert!(self.stack.pop().unwrap() == stack::Cell::E);
                }
                self.p += 1;
            }
            ControlInstruction::Execute(pi) => self.call(pi),
        }
    }

    // Based on page 111 of wambook.
    pub fn execute_cut(&mut self, instr: CutInstruction) {
        use std::convert::TryInto;
        // use std::cmp;

        match instr {
            CutInstruction::BlockCut => self.b0 = self.b,
            CutInstruction::NeckCut => {
                if self.b > self.b0 {
                    let mut b = self.b;
                    self.b = self.b0;
                    // From wamerratum.txt
                    // let n = self.stack[b].num().unwrap();
                    // self.hb = self.stack[b + n + 6].num().unwrap();

                    if b > self.e {
                        // self.stack.truncate(b);
                        // assert!(self.stack.pop().unwrap() == stack::Cell::B);
                        // let mut b = cmp::min(b - 1, self.b + 8);
                        // while b < self.stack.len()
                        //     && self.stack[b] != stack::Cell::B
                        // {
                        //     b += 1;
                        // }
                        loop {
                            let n = self.stack[b].num().unwrap();
                            let old_b = self.stack[b + n + 3].num().unwrap();
                            if self.b < old_b && self.e < old_b {
                                b = old_b;
                            } else {
                                break;
                            }
                        }
                        self.stack.truncate(b);
                        assert!(self.stack.pop().unwrap() == stack::Cell::B);
                    }
                    self.tidy_trail();
                }
            }
            CutInstruction::GetLevel(r) => {
                let b0: isize = self.b0.try_into().unwrap();
                let number = Number::from(b0);
                let constant = Constant::from(number);
                let cell = machine::Cell::Con(constant);
                match r {
                    Reg::X(i) => self.registers[i] = cell,
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        *self.stack[idx].cell_mut().unwrap() = cell;
                    }
                }
            }
            CutInstruction::SetLevel(r) => {
                let cell = match r {
                    Reg::X(i) => &self.registers[i],
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        self.stack[idx].cell().unwrap()
                    }
                };
                let b0 = match cell {
                    machine::Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => n.to_usize().unwrap(),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                self.b0 = b0;
            }
            CutInstruction::Cut(r) => {
                let cell = match r {
                    Reg::X(i) => &self.registers[i],
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        self.stack[idx].cell().unwrap()
                    }
                };
                let b0 = match cell {
                    machine::Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => n.to_usize().unwrap(),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                };
                if self.b > b0 {
                    let mut b = self.b;
                    self.b = b0;
                    // From wamerratum.txt
                    // let n = self.stack[b].num().unwrap();
                    // self.hb = self.stack[b + n + 6].num().unwrap();

                    if b > self.e {
                        // self.stack.truncate(b);
                        // assert!(self.stack.pop().unwrap() == stack::Cell::B);
                        // let mut b = cmp::min(b - 1, self.b + 8);
                        // while b < self.stack.len()
                        //     && self.stack[b] != stack::Cell::B
                        // {
                        //     b += 1;
                        // }
                        // self.stack.truncate(b);
                        loop {
                            let n = self.stack[b].num().unwrap();
                            let old_b = self.stack[b + n + 3].num().unwrap();
                            if self.b < old_b && self.e < old_b {
                                b = old_b;
                            } else {
                                break;
                            }
                        }
                        self.stack.truncate(b);
                        assert!(self.stack.pop().unwrap() == stack::Cell::B);
                    }
                    self.tidy_trail();
                }
            }
        }
        self.p += 1;
    }

    // Page 14 and 23 of wambook.
    pub fn execute_query(&mut self, instr: QueryInstruction) {
        match instr {
            QueryInstruction::PutStructure(pi, i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Str(h + 1));
                self.heap.push(machine::Cell::Fn(pi));
                self.registers[i] = self.heap[h].clone();
                self.h += 2;
            }
            QueryInstruction::SetVariable(r) => {
                let h = self.h;
                self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                match r {
                    Reg::X(i) => self.registers[i] = self.heap[h].clone(),
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        *self.stack[idx].cell_mut().unwrap() =
                            self.heap[h].clone()
                    }
                }
                self.h += 1;
            }
            QueryInstruction::SetValue(r) => {
                let cell = match r {
                    Reg::X(i) => &self.registers[i],
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        self.stack[idx].cell().unwrap()
                    }
                };
                self.heap.push(cell.clone());
                self.h += 1;
            }
            QueryInstruction::PutVariable(n, i) => match n {
                // Appendix B of wambook.
                Reg::X(n) => {
                    let h = self.h;
                    self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                    self.registers[n] = self.heap[h].clone();
                    self.registers[i] = self.heap[h].clone();
                    self.h += 1;
                }
                Reg::Y(n) => {
                    let e = self.e;
                    let idx = e + 3 + n;
                    let cell = machine::Cell::Ref(Addr::Stack(idx));
                    self.stack[idx] = stack::Cell::Cell(cell.clone());
                    self.registers[i] = cell;
                }
            },
            QueryInstruction::PutValue(n, i) => match n {
                Reg::X(n) => self.registers[i] = self.registers[n].clone(),
                Reg::Y(n) => {
                    let e = self.e;
                    let idx = e + 3 + n;
                    self.registers[i] = self.stack[idx].cell().unwrap().clone();
                }
            },
            QueryInstruction::PutConstant(c, i) => {
                self.registers[i] = machine::Cell::Con(c)
            }
            QueryInstruction::SetConstant(c) => {
                self.heap.push(machine::Cell::Con(c));
                self.h += 1;
            }
            QueryInstruction::PutList(i) => {
                let h = self.h;
                self.registers[i] = machine::Cell::Lis(h);
            }
            QueryInstruction::SetVoid(n) => {
                let h = self.h;
                for i in 0..n {
                    let c = machine::Cell::Ref(Addr::Heap(h + i));
                    self.heap.push(c);
                }
                self.h += n;
            }
            QueryInstruction::PutUnsafeValue(n, i) => {
                let e = self.e;
                let addr = self.deref(Addr::Stack(e + 3 + n));
                if addr < Addr::Stack(e) {
                    self.registers[i] = self.store(addr).clone();
                } else {
                    let h = self.h;
                    self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                    self.bind(addr, Addr::Heap(h));
                    self.registers[i] = self.heap[h].clone();
                    self.h += 1;
                }
            }
            QueryInstruction::SetLocalValue(n) => {
                let v_n = match n {
                    Reg::X(n) => Addr::Reg(n),
                    Reg::Y(n) => {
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
                    self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                    self.bind(addr, Addr::Heap(h));
                }
                self.h += 1;
            }
        }
        self.p += 1;
    }

    // Page 18 and 23 of wambook.
    pub fn execute_fact(&mut self, instr: FactInstruction) {
        match instr {
            FactInstruction::GetStructure(pi0, i) => {
                let a0 = self.deref(Addr::Reg(i));
                match *self.store(a0) {
                    machine::Cell::Ref(_) => {
                        let h = self.h;
                        self.heap.push(machine::Cell::Str(h + 1));
                        self.heap.push(machine::Cell::Fn(pi0));
                        self.bind(a0, Addr::Heap(h));
                        self.h += 2;
                        self.mode = Mode::Write;
                    }
                    machine::Cell::Str(a) => {
                        if let machine::Cell::Fn(pi) = &self.heap[a] {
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
            FactInstruction::UnifyVariable(r) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        match r {
                            Reg::X(i) => {
                                self.registers[i] = self.heap[s].clone()
                            }
                            Reg::Y(n) => {
                                let e = self.e;
                                let idx = e + 3 + n;
                                let cell = self.heap[s].clone();
                                *self.stack[idx].cell_mut().unwrap() = cell;
                            }
                        }
                    }
                    Mode::Write => {
                        let h = self.h;
                        self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                        match r {
                            Reg::X(i) => {
                                self.registers[i] = self.heap[h].clone()
                            }
                            Reg::Y(n) => {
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
            FactInstruction::UnifyValue(r) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        match r {
                            Reg::X(i) => {
                                self.unify(Addr::Reg(i), Addr::Heap(s))
                            }
                            Reg::Y(n) => {
                                let e = self.e;
                                let idx = e + 3 + n;
                                self.unify(Addr::Stack(idx), Addr::Heap(s))
                            }
                        }
                    }
                    Mode::Write => {
                        let cell = match r {
                            Reg::X(i) => &self.registers[i],
                            Reg::Y(n) => {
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
            FactInstruction::GetVariable(n, i) => match n {
                Reg::X(n) => self.registers[n] = self.registers[i].clone(),
                Reg::Y(n) => {
                    let e = self.e;
                    let idx = e + 3 + n;
                    *self.stack[idx].cell_mut().unwrap() =
                        self.registers[i].clone()
                }
            },
            FactInstruction::GetValue(n, i) => {
                let v_n = match n {
                    Reg::X(n) => Addr::Reg(n),
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        Addr::Stack(idx)
                    }
                };
                self.unify(v_n, Addr::Reg(i));
            }
            FactInstruction::GetConstant(c, i) => {
                let a = self.deref(Addr::Reg(i));
                match *self.store(a) {
                    machine::Cell::Ref(_) => {
                        *self.store_mut(a) = machine::Cell::Con(c);
                        self.trail(a);
                    }
                    machine::Cell::Con(ref c1) => self.fail = c != *c1,
                    _ => self.fail = true,
                }
            }
            FactInstruction::UnifyConstant(c) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        let a = self.deref(Addr::Heap(s));
                        match *self.store(a) {
                            machine::Cell::Ref(_) => {
                                *self.store_mut(a) = machine::Cell::Con(c);
                                self.trail(a);
                            }
                            machine::Cell::Con(ref c1) => self.fail = c != *c1,
                            _ => self.fail = true,
                        }
                    }
                    Mode::Write => {
                        self.heap.push(machine::Cell::Con(c));
                        self.h += 1;
                    }
                }
                self.s += 1; // From wamerratum.txt
            }
            FactInstruction::GetList(i) => {
                let addr = self.deref(Addr::Reg(i));
                match *self.store(addr) {
                    machine::Cell::Ref(_) => {
                        let h = self.h;
                        self.heap.push(machine::Cell::Lis(h + 1));
                        self.bind(addr, Addr::Heap(h));
                        self.h += 1;
                        self.mode = Mode::Write;
                    }
                    machine::Cell::Lis(a) => {
                        self.s = a;
                        self.mode = Mode::Read;
                    }
                    _ => self.fail = true,
                }
            }
            FactInstruction::UnifyVoid(n) => match self.mode {
                Mode::Read => self.s += n,
                Mode::Write => {
                    let h = self.h;
                    for i in 0..n {
                        let c = machine::Cell::Ref(Addr::Heap(h + i));
                        self.heap.push(c);
                    }
                    self.h += n
                }
            },
            FactInstruction::UnifyLocalValue(n) => {
                let v_n = match n {
                    Reg::X(n) => Addr::Reg(n),
                    Reg::Y(n) => {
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
                            self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                            self.bind(addr, Addr::Heap(h));
                        }
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
        }
        self.p += 1;
    }
}
