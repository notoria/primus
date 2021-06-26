use prolog_parser::{Atom, Constant, Term};

use crate::clause;
use crate::codegen::{Reg, TermCompilation, TermIr};
use crate::instructions::{ControlInstruction, FactInstruction, Instr};

use std::mem;
use std::vec;

impl TermCompilation for FactInstruction {
    type Iterator = FactIterator;

    fn into_iter(term_ir: TermIr) -> Self::Iterator {
        FactIterator::new(term_ir)
    }

    fn structure((atom, arity): (Atom, usize), reg: Reg) -> Instr {
        // TODO: Where is the module?
        let pi = clause::Pi::new(atom, arity);
        let i = match reg {
            Reg::X(i) => i,
            reg => {
                panic!("Unexpected register {:?} for structure {:?}", reg, pi)
            }
        };
        Instr::Fact(FactInstruction::GetStructure(pi, i))
    }

    fn variable(i: Reg) -> Instr {
        Instr::Fact(FactInstruction::UnifyVariable(i))
    }

    fn value(i: Reg) -> Instr {
        Instr::Fact(FactInstruction::UnifyValue(i))
    }

    fn unsafe_value(i: Reg) -> Instr {
        Instr::Fact(FactInstruction::UnifyLocalValue(i))
    }

    fn constant(c: Constant) -> Instr {
        Instr::Fact(FactInstruction::UnifyConstant(c))
    }

    fn void(n: usize) -> Instr {
        Instr::Fact(FactInstruction::UnifyVoid(n))
    }

    fn list(i: usize) -> Instr {
        Instr::Fact(FactInstruction::GetList(i))
    }

    fn arg_variable(n: Reg, i: usize) -> Instr {
        Instr::Fact(FactInstruction::GetVariable(n, i))
    }

    fn arg_value(n: Reg, i: usize) -> Instr {
        Instr::Fact(FactInstruction::GetValue(n, i))
    }

    fn arg_constant(c: Constant, i: usize) -> Instr {
        Instr::Fact(FactInstruction::GetConstant(c, i))
    }

    fn is_fact() -> bool {
        true
    }
}

pub struct FactIterator {
    stack: Vec<TermIr>,
}

impl FactIterator {
    fn new(term_ir: TermIr) -> FactIterator {
        let stack = match term_ir {
            TermIr::Compound(.., ref args) => {
                args.iter().cloned().rev().collect()
            }
            _ => Vec::new(),
        };
        FactIterator { stack }
    }
}

// Implementation of the Breadth First tree walk algorithm.
impl Iterator for FactIterator {
    type Item = TermIr;

    fn next(&mut self) -> Option<Self::Item> {
        match self.stack.pop() {
            None => None,
            Some(term_ir) => {
                if let TermIr::Compound(.., ref args) = term_ir {
                    let mut new = args.clone();
                    new.reverse();
                    mem::swap(&mut self.stack, &mut new);
                    self.stack.append(&mut new);
                } else if let TermIr::Cons(.., ref left, ref right) = term_ir {
                    let mut new = vec![*right.clone(), *left.clone()];
                    mem::swap(&mut self.stack, &mut new);
                    self.stack.append(&mut new);
                }
                Some(term_ir)
            }
        }
    }
}

// impl From<TermIr> for FactIterator {
//     fn from(term_ir: TermIr) -> FactIterator {
//         FactIterator::new(term_ir)
//     }
// }
