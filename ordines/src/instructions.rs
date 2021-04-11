use crate::clause;
use crate::machine;
use crate::machine::{Addr, Machine, Mode};

/*
 * Instructions's declarations and basic implementations.
 */

#[derive(Debug, Clone)]
pub enum Instr {
    // Choice(ChoiceInstruction),
    Control(ControlInstruction),
    // Cut(CutInstruction),
    Fact(FactInstruction),
    // Indexing(IndexingInstruction),
    Query(QueryInstruction),
}

impl From<ControlInstruction> for Instr {
    fn from(instr: ControlInstruction) -> Instr {
        Instr::Control(instr)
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

#[derive(Debug, Clone)]
pub enum ControlInstruction {
    Call(clause::Pi),
    Proceed,
}

#[derive(Debug, Clone)]
pub enum FactInstruction {
    GetStructure(clause::Pi, usize),
    UnifyVariable(usize),
    UnifyValue(usize),
    GetVariable(usize, usize),
    GetValue(usize, usize),
}

#[derive(Debug, Clone)]
pub enum QueryInstruction {
    PutStructure(clause::Pi, usize),
    SetVariable(usize),
    SetValue(usize),
    PutVariable(usize, usize),
    PutValue(usize, usize),
}


/*
 * Instructions' definition.
 */

impl Machine {
    // Temporary solution.
    pub fn query<'a, 'b: 'a>(&'a mut self, instructions: &'b [Instr]) {
        for instr in instructions.iter() {
            match instr {
                Instr::Control(instr) => self.execute_control(instr),
                Instr::Query(instr) => self.execute_query(instr),
                instr => panic!("Unexpected instruction: {:?}", instr),
            }
        }
        // Continue after the call.
        self.execute();
    }

    // First attempt: This is an important method, it will define/explain
    // important choices to be made.
    pub fn execute(&mut self) {
        loop {
            let next_instr = match self.p {
                Some(i) => i,
                None => {
                    // No more instruction.
                    break;
                }
            };
            let instr = match self.codes.get(next_instr) {
                Some(instr) => instr.clone(),
                None => unreachable!(),
            };
            // eprintln!("Instr: {:?} {:?}", self.p, instr);
            match &instr {
                Instr::Control(instr) => self.execute_control(instr),
                Instr::Fact(instr) => {
                    self.execute_fact(instr);
                    match &mut self.p {
                        Some(p) => *p += 1,
                        None => unreachable!(),
                    }
                }
                Instr::Query(instr) => {
                    self.execute_query(instr);
                    match &mut self.p {
                        Some(p) => *p += 1,
                        None => unreachable!(),
                    }
                }
            }
        }
    }

    // Page 21 of wambook.
    pub fn execute_control<'a, 'b: 'a>(
        &'a mut self,
        instr: &'b ControlInstruction,
    ) {
        match *instr {
            ControlInstruction::Call(ref pi) => {
                self.p = self.code(pi);
                match self.p {
                    Some(_) => (),
                    None => self.fail = true, // If it doesn't exist.
                }
            }
            ControlInstruction::Proceed => self.p = None,
        }
    }

    // Page 14 and 23 of wambook.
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
            QueryInstruction::PutVariable(n, i) => {
                let h = self.h;
                self.heap.push(machine::Cell::Ref(Addr::Heap(h)));
                self.registers[n] = self.heap[h].clone();
                self.registers[i] = self.heap[h].clone();
                self.h += 1;
            }
            QueryInstruction::PutValue(n, i) => {
                self.registers[i] = self.registers[n].clone();
            }
        }
    }

    // Page 18 and 23 of wambook.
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
            FactInstruction::GetVariable(n, i) => {
                self.registers[n] = self.registers[i].clone();
            }
            FactInstruction::GetValue(n, i) => {
                self.unify(Addr::Reg(n), Addr::Reg(i));
            }
        }
    }
}
