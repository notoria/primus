use crate::clause;
use crate::machine;
use crate::machine::{Addr, Machine, Mode};

#[derive(Clone)]
pub enum Instr {
    // Choice(ChoiceInstruction),
    // Control(ControlInstruction),
    // Cut(CutInstruction),
    Fact(FactInstruction),
    // Indexing(IndexingInstruction),
    Query(QueryInstruction),
}

#[derive(Debug, Clone)]
pub enum FactInstruction {
    GetStructure(clause::Pi, usize),
    UnifyVariable(usize),
    UnifyValue(usize),
}

#[derive(Debug, Clone)]
pub enum QueryInstruction {
    PutStructure(clause::Pi, usize),
    SetVariable(usize),
    SetValue(usize),
}

impl Machine {
    pub fn execute_query<'a, 'b: 'a>(
        &'a mut self,
        instr: &'b QueryInstruction,
    ) {
        match *instr {
            QueryInstruction::PutStructure(ref pi, i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Str(h + 1));
                self.heap.push(machine::Cell::StrFunc(pi.clone()));
                self.registers[i] = self.heap[h].clone();
                self.h += 2;
            }
            QueryInstruction::SetVariable(i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                self.registers[i] = self.heap[h].clone();
                self.h += 1;
            }
            QueryInstruction::SetValue(i) => {
                self.heap.push(self.registers[i].clone());
                self.h += 1;
            }
        }
    }

    pub fn execute_fact<'a, 'b: 'a>(&'a mut self, instr: &'b FactInstruction) {
        match *instr {
            FactInstruction::GetStructure(ref pi0, i) => {
                let a0 = self.deref(Addr::Reg(i));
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
                        self.registers[i] = self.heap[s].clone();
                    }
                    Mode::Write => {
                        let h = self.h;
                        self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                        self.registers[i] = self.heap[h].clone();
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
            FactInstruction::UnifyValue(i) => {
                match self.mode {
                    Mode::Read => {
                        let s = self.s;
                        self.unify(Addr::Reg(i), Addr::Heap(s))
                    }
                    Mode::Write => {
                        self.heap.push(self.registers[i].clone());
                        self.h += 1;
                    }
                }
                self.s += 1;
            }
        }
    }
}
