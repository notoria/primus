use crate::clause;
use crate::machine;
use crate::machine::{Addr, Machine, Mode};
use crate::stack::Frame;

use std::mem;

// This data structure resembles `Addr`.
// An alternatives data structure `pub struct Reg(usize);` and use one bit
// for heap or stack.
// Page 27 of wambook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reg {
    // A(usize), // Temporary variables: variables on the registers.
    X(usize), // Temporary variables: variables on the heap or register.
    Y(usize), // Permanent variables: local variables on the stack.
}

/*
 * Instructions's declarations and basic implementations.
 */

#[derive(Debug, Clone)]
pub enum Instr<'sym> {
    // Choice(ChoiceInstruction),
    Control(ControlInstruction<'sym>),
    // Cut(CutInstruction),
    Fact(FactInstruction<'sym>),
    // Indexing(IndexingInstruction),
    Query(QueryInstruction<'sym>),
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
pub enum ControlInstruction<'sym> {
    Call(clause::Pi<'sym>),
    Proceed,
    Allocate(usize),
    Deallocate,
}

#[derive(Debug, Clone)]
pub enum FactInstruction<'sym> {
    GetStructure(clause::Pi<'sym>, Reg),
    UnifyVariable(Reg),
    UnifyValue(Reg),
    GetVariable(Reg, usize),
    GetValue(Reg, usize),
}

#[derive(Debug, Clone)]
pub enum QueryInstruction<'sym> {
    PutStructure(clause::Pi<'sym>, Reg),
    SetVariable(Reg),
    SetValue(Reg),
    PutVariable(Reg, usize),
    PutValue(Reg, usize),
}

/*
 * Instructions' definition.
 */

impl<'sym> Machine<'sym> {
    // Temporary solution.
    pub fn query<'a, 'b: 'a>(&'a mut self, instructions: &'b [Instr<'sym>]) {
        // TODO: Implement a code pointer.
        let cp = self.codes.len();
        // eprintln!("instr: {:?}", instructions);
        // let first_instr = instructions.first().unwrap();
        // match first_instr {
        //     Instr::Control(ControlInstruction::Allocate(_)) => (),
        //     _ => self.codes.push(Instr::from(ControlInstruction::Allocate(0))),
        // }
        self.codes.extend(instructions.iter().cloned());
        // match first_instr {
        //     Instr::Control(ControlInstruction::Allocate(_)) => (),
        //     _ => self.codes.push(Instr::from(ControlInstruction::Deallocate)),
        // }
        debug_assert!(self.p == cp);
        // eprintln!("codes: {:?}", self.codes);
        self.cp = self.codes.len();
        self.execute();
        self.codes.truncate(cp);
        self.p = cp;
    }

    // First attempt: This is an important method, it will define/explain
    // important choices to be made.
    pub fn execute(&mut self) {
        loop {
            let instr = match self.codes.get(self.p) {
                Some(instr) => instr.clone(), // TODO: Fix the clone issue.
                None => {
                    // No more instruction.
                    break;
                }
            };
            // eprintln!("Instr: {:?} {:?}", self.p, instr);
            match &instr {
                Instr::Control(instr) => self.execute_control(instr),
                Instr::Fact(instr) => self.execute_fact(instr),
                Instr::Query(instr) => self.execute_query(instr),
            }
            // eprintln!("{:?}", self);
        }
    }

    // Page 21, 26 and 30 of wambook.
    pub fn execute_control<'a, 'b: 'a>(
        &'a mut self,
        instr: &'b ControlInstruction<'sym>,
    ) {
        match *instr {
            ControlInstruction::Call(ref pi) => {
                self.cp = self.p + 1;
                match self.code(pi) {
                    Some(p) => self.p = p,
                    None => self.fail = true, // If it doesn't exist.
                }
            }
            ControlInstruction::Proceed => self.p = self.cp,
            ControlInstruction::Allocate(n) => {
                let ce = self.e;
                let cp = self.cp;
                let variables = (0..)
                    .take(n)
                    .map(|i| machine::Cell::Ref(Addr::Stack(i)))
                    .collect();
                let frame = Frame {
                    ce,
                    cp,
                    n,
                    variables,
                };
                self.stack.push(frame);
                let new_e = self.stack.len() - 1;

                self.e = new_e;
                self.p += 1;
            }
            ControlInstruction::Deallocate => {
                let e = self.e;
                self.p = self.stack[e].cp;
                self.e = self.stack[e].ce;
                self.stack.pop();
            }
        }
    }

    // Page 14 and 23 of wambook.
    pub fn execute_query<'a, 'b: 'a>(
        &'a mut self,
        instr: &'b QueryInstruction<'sym>,
    ) {
        match *instr {
            QueryInstruction::PutStructure(ref pi, i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Str(h + 1));
                self.heap.push(machine::Cell::StrFunc(pi.clone()));
                // self.registers[i] = self.heap[h].clone();
                *self.register_mut(i) = self.heap[h].clone();
                self.h += 2;
            }
            QueryInstruction::SetVariable(i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                // self.registers[i] = self.heap[h].clone();
                *self.register_mut(i) = self.heap[h].clone();
                self.h += 1;
            }
            QueryInstruction::SetValue(i) => {
                // self.heap.push(self.registers[i].clone());
                self.heap.push(self.register(i).clone());
                self.h += 1;
            }
            QueryInstruction::PutVariable(n, i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                // self.registers[n] = self.heap[h].clone();
                // self.registers[i] = self.heap[h].clone();
                *self.register_mut(n) = self.heap[h].clone();
                *self.register_mut(Reg::X(i)) = self.heap[h].clone();
                self.h += 1;
            }
            QueryInstruction::PutValue(n, i) => {
                // self.registers[i] = self.registers[n].clone();
                *self.register_mut(Reg::X(i)) = self.register(n).clone();
            }
        }
        self.p += 1;
    }

    // Page 18 and 23 of wambook.
    pub fn execute_fact<'a, 'b: 'a>(
        &'a mut self,
        instr: &'b FactInstruction<'sym>,
    ) {
        match *instr {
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
            FactInstruction::UnifyVariable(i) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        // self.registers[i] = self.heap[s].clone();
                        *self.register_mut(i) = self.heap[s].clone();
                    }
                    Mode::Write => {
                        let h = self.h;
                        self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                        // self.registers[i] = self.heap[h].clone();
                        *self.register_mut(i) = self.heap[h].clone();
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
                            Reg::Y(i) => {
                                self.unify(Addr::Stack(i), Addr::Heap(s))
                            }
                        }
                    }
                    Mode::Write => {
                        // self.heap.push(self.registers[i].clone());
                        self.heap.push(self.register(r).clone());
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
            FactInstruction::GetVariable(n, i) => {
                // self.registers[n] = self.registers[i].clone();
                *self.register_mut(n) = self.register(Reg::X(i)).clone();
            }
            FactInstruction::GetValue(n, i) => {
                // self.unify(Addr::Reg(n), Addr::Reg(i));
                let a = match n {
                    Reg::X(n) => Addr::Reg(n), // Or heap?
                    Reg::Y(n) => Addr::Stack(n),
                };
                self.unify(a, Addr::Reg(i));
            }
        }
        self.p += 1;
    }
}
