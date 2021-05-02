use crate::clause;
use crate::machine;
use crate::machine::{Addr, Machine, Mode};
use crate::stack;
use prolog_parser::Constant;

use std::fmt;
// use std::mem;

// This data structure resembles `Addr`.
// An alternatives data structure `pub struct Reg(usize);` and use one bit
// for heap or stack.
// Page 27 of wambook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reg {
    // A(usize), // Temporary variables: variables on the registers.
    X(usize), // Temporary variables: variables on the registers (and heap).
    Y(usize), // Permanent variables: local variables on the stack.
}

/*
 * Instructions's declarations and basic implementations.
 */

// This data structure adds an extra `mem::size_of::<usize>()` for the tag.
#[derive(Debug, Clone)]
pub enum Instr<'sym> {
    Choice(ChoiceInstruction),
    Control(ControlInstruction<'sym>),
    // Cut(CutInstruction),
    Fact(FactInstruction<'sym>),
    // Indexing(IndexingInstruction),
    Query(QueryInstruction<'sym>),
}

impl<'sym> From<ChoiceInstruction> for Instr<'sym> {
    fn from(instr: ChoiceInstruction) -> Instr<'sym> {
        Instr::Choice(instr)
    }
}

impl<'sym> From<ControlInstruction<'sym>> for Instr<'sym> {
    fn from(instr: ControlInstruction<'sym>) -> Instr<'sym> {
        Instr::Control(instr)
    }
}

impl<'sym> From<FactInstruction<'sym>> for Instr<'sym> {
    fn from(instr: FactInstruction<'sym>) -> Instr<'sym> {
        Instr::Fact(instr)
    }
}

impl<'sym> From<QueryInstruction<'sym>> for Instr<'sym> {
    fn from(instr: QueryInstruction<'sym>) -> Instr<'sym> {
        Instr::Query(instr)
    }
}

#[derive(Debug, Clone)]
pub enum ChoiceInstruction {
    TryMeElse(usize),
    RetryMeElse(usize),
    TrustMe,
}

#[derive(Debug, Clone)]
pub enum ControlInstruction<'sym> {
    Call(clause::Pi<'sym>),
    Proceed,
    Allocate(usize),
    Deallocate,
    Execute(clause::Pi<'sym>),
}

#[derive(Clone)]
pub enum FactInstruction<'sym> {
    GetStructure(clause::Pi<'sym>, Reg),
    UnifyVariable(Reg),
    UnifyValue(Reg),
    GetVariable(Reg, usize),
    GetValue(Reg, usize),
    GetConstant(Constant<'sym>, usize),
    UnifyConstant(Constant<'sym>),
    GetList(usize),
    UnifyVoid(usize),
    UnifyLocalValue(Reg),
}

impl<'sym> fmt::Debug for FactInstruction<'sym> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FactInstruction::GetStructure(pi, reg) => {
                f.debug_tuple("GetStructure").field(pi).field(reg).finish()
            }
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
pub enum QueryInstruction<'sym> {
    PutStructure(clause::Pi<'sym>, Reg),
    SetVariable(Reg),
    SetValue(Reg),
    PutVariable(Reg, usize),
    PutValue(Reg, usize),
    PutConstant(Constant<'sym>, usize),
    SetConstant(Constant<'sym>),
    PutList(usize),
    SetVoid(usize),
    PutUnsafeValue(usize, usize),
    SetLocalValue(Reg),
}

impl<'sym> fmt::Debug for QueryInstruction<'sym> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryInstruction::PutStructure(pi, reg) => {
                f.debug_tuple("PutStructure").field(pi).field(reg).finish()
            }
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

impl<'sym> Machine<'sym> {
    // Temporary solution.
    pub fn query<'a, 'b: 'a>(&'a mut self, instructions: &'b [Instr<'sym>]) {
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
                Some(instr) => instr.clone(),
                None => {
                    // No more instruction.
                    break;
                }
            };
            // eprintln!("Instr: {:?} {:?}", self.p, instr);
            match instr {
                Instr::Choice(instr) => self.execute_choice(instr),
                Instr::Control(instr) => self.execute_control(instr),
                Instr::Fact(instr) => self.execute_fact(instr),
                Instr::Query(instr) => self.execute_query(instr),
            }
            // Backtracking is moved here. This could slow down the machine.
            // TODO: Verify the effect.
            if self.fail {
                self.backtrack();
            }
            if self.fail {
                break;
            }
        }
    }

    // Page 39 of wambook.
    pub fn execute_choice(&mut self, instr: ChoiceInstruction) {
        match instr {
            ChoiceInstruction::TryMeElse(l) => {
                self.stack.push(stack::Cell::B);
                let b = self.stack.len();
                self.stack.push(stack::Cell::Num(self.noa));
                let n = self.noa;
                for i in 0..n {
                    self.stack
                        .push(stack::Cell::Cell(self.registers[i].clone()));
                }
                self.stack.push(stack::Cell::Num(self.e));
                self.stack.push(stack::Cell::Num(self.cp));
                self.stack.push(stack::Cell::Num(self.b));
                self.stack.push(stack::Cell::Num(self.p + l));
                self.stack.push(stack::Cell::Num(self.tr));
                self.stack.push(stack::Cell::Num(self.h));
                self.b = b;
                self.hb = self.h;
            }
            ChoiceInstruction::RetryMeElse(l) => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                for i in 0..n {
                    self.registers[i] =
                        self.stack[b + 1 + i].cell().unwrap().clone();
                }
                self.e = self.stack[b + n + 1].num().unwrap();
                self.cp = self.stack[b + n + 2].num().unwrap();
                *self.stack[b + n + 4].num_mut().unwrap() = self.p + l;
                let tr = self.stack[b + n + 5].num().unwrap();
                self.unwind_trail(tr, self.tr);
                self.tr = tr;
                self.trail.truncate(tr);
                self.h = self.stack[b + n + 6].num().unwrap();
                self.hb = self.h;
                self.heap.truncate(self.h);
            }
            ChoiceInstruction::TrustMe => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                for i in 0..n {
                    self.registers[i] =
                        self.stack[b + 1 + i].cell().unwrap().clone();
                }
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
                debug_assert!(self.stack.pop().unwrap() == stack::Cell::B);
                self.heap.truncate(self.h);
            }
        }
        self.p += 1;
    }

    // Page 21, 26 and 30 of wambook.
    pub fn execute_control(&mut self, instr: ControlInstruction<'sym>) {
        match instr {
            ControlInstruction::Call(pi) => {
                self.cp = self.p + 1;
                self.noa = pi.arity();
                match self.code(&pi) {
                    Some(p) => self.p = p,
                    None => self.fail = true, // If it doesn't exist.
                }
            }
            ControlInstruction::Proceed => self.p = self.cp,
            ControlInstruction::Allocate(n) => {
                // Using `push`, so no arithmetic.
                self.stack.push(stack::Cell::E);
                let e = self.stack.len();
                self.stack.push(stack::Cell::Num(self.e));
                self.stack.push(stack::Cell::Num(self.cp));
                self.stack.push(stack::Cell::Num(n));
                for i in 0..n {
                    let addr = machine::Cell::Ref(Addr::Stack(e + 3 + i));
                    self.stack.push(stack::Cell::Cell(addr));
                }
                self.e = e;
                self.p += 1;
            }
            ControlInstruction::Deallocate => {
                let e = self.e;
                self.cp = self.stack[e + 1].num().unwrap();
                // self.cp = self.stack[e + 1].num().unwrap();
                self.e = self.stack[e].num().unwrap();
                // B = E = 0 is possible.
                if self.b <= self.e {
                    self.stack.truncate(e);
                    debug_assert!(self.stack.pop().unwrap() == stack::Cell::E);
                }
                self.p += 1;
            }
            ControlInstruction::Execute(pi) => {
                self.noa = pi.arity();
                match self.code(&pi) {
                    Some(p) => self.p = p,
                    None => self.fail = true, // If it doesn't exist.
                }
            }
        }
    }

    // Page 14 and 23 of wambook.
    pub fn execute_query(&mut self, instr: QueryInstruction<'sym>) {
        match instr {
            QueryInstruction::PutStructure(pi, r) => {
                let h = self.h;
                self.heap.push(machine::Cell::Str(h + 1));
                self.heap.push(machine::Cell::StrFunc(pi.clone()));
                // self.registers[i] = self.heap[h].clone();
                // *self.register_mut(i) = self.heap[h].clone();
                match r {
                    Reg::X(i) => self.registers[i] = self.heap[h].clone(),
                    Reg::Y(_n) => unreachable!(),
                }
                self.h += 2;
            }
            QueryInstruction::SetVariable(r) => {
                let h = self.h;
                self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                // self.registers[i] = self.heap[h].clone();
                // *self.register_mut(i) = self.heap[h].clone(); // Use macro?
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
                // self.heap.push(self.registers[i].clone());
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
                // FIXME: Do without the appendix?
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
                    let addr = machine::Cell::Ref(Addr::Stack(idx));
                    self.stack[idx] = stack::Cell::Cell(addr.clone());
                    self.registers[i] = addr;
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
                    let a = match addr {
                        Addr::Heap(a) => a,
                        _ => unreachable!(),
                    };
                    self.heap.push(self.heap[a].clone());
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
    pub fn execute_fact(&mut self, instr: FactInstruction<'sym>) {
        match instr {
            FactInstruction::GetStructure(ref pi0, r) => {
                // let a0 = self.deref(Addr::Reg(i));
                let a0 = match r {
                    Reg::X(i) => self.deref(Addr::Reg(i)),
                    Reg::Y(_) => panic!("{:?}", instr), // TODO: Is it possible?
                };
                match *self.store(a0) {
                    machine::Cell::Ref(_) => {
                        let h = self.h;
                        self.heap.push(machine::Cell::Str(h + 1));
                        self.heap.push(machine::Cell::StrFunc(pi0.clone()));
                        self.bind(a0, Addr::Heap(h));
                        self.h += 2;
                        self.mode = Mode::Write;
                    }
                    machine::Cell::Str(a) => {
                        let cell = &self.heap[a];
                        if let machine::Cell::StrFunc(ref pi) = *cell {
                            if pi == pi0 {
                                self.s = a + 1;
                                self.mode = Mode::Read;
                            } else {
                                self.fail = true;
                            }
                        }
                    }
                    _ => self.fail = true,
                }
            }
            FactInstruction::UnifyVariable(r) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        // self.registers[i] = self.heap[s].clone();
                        // *self.register_mut(r) = self.heap[s].clone();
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
                        // self.registers[i] = self.heap[h].clone();
                        // *self.register_mut(r) = self.heap[h].clone();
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
                        // self.unify(Addr::Reg(i), Addr::Heap(s))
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
                        // self.heap.push(self.registers[i].clone());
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
                // self.unify(Addr::Reg(n), Addr::Reg(i));
                let a = match n {
                    Reg::X(n) => Addr::Reg(n),
                    Reg::Y(n) => {
                        let e = self.e;
                        let idx = e + 3 + n;
                        Addr::Stack(idx)
                    }
                };
                self.unify(a, Addr::Reg(i));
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
                            let a = match addr {
                                Addr::Heap(a) => a,
                                _ => unreachable!(),
                            };
                            self.heap.push(self.heap[a].clone());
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
