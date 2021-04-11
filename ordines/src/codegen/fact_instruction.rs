use prolog_parser::{Constant, Sym, Term};

use crate::clause;
use crate::codegen;
use crate::codegen::{TermCompilation, TermRef};
use crate::instructions::{ControlInstruction, FactInstruction, Instr};

use std::mem;
use std::vec;

impl<'a> TermCompilation<'a> for FactInstruction {
    type Iterator = FactIterator<'a>;

    fn into_iter(term_ref: TermRef<'a>) -> Self::Iterator {
        FactIterator::new(term_ref)
    }

    fn structure((atom, arity): (Sym, usize), i: usize) -> Instr {
        // TODO: Where is the module?
        let pi = clause::Pi::new(atom, arity);
        Instr::Fact(FactInstruction::GetStructure(pi, i))
    }

    fn variable(i: usize) -> Instr {
        Instr::Fact(FactInstruction::UnifyVariable(i))
    }

    fn value(i: usize) -> Instr {
        Instr::Fact(FactInstruction::UnifyValue(i))
    }

    fn arg_variable(n: usize, i: usize) -> Instr {
        Instr::Fact(FactInstruction::GetVariable(n, i))
    }

    fn arg_value(n: usize, i: usize) -> Instr {
        Instr::Fact(FactInstruction::GetValue(n, i))
    }

    fn control(term: &'a Term) -> Option<Instr> {
        match term {
            Term::Constant(Constant::Atom(_)) | Term::Clause(..) => {
                Some(Instr::from(ControlInstruction::Proceed))
            }
            _ => None,
        }
    }
}

pub struct FactIterator<'a> {
    stack: Vec<TermRef<'a>>,
}

impl<'a> FactIterator<'a> {
    fn new(term_ref: TermRef<'a>) -> FactIterator<'a> {
        let stack = match term_ref {
            TermRef::Clause(.., ref args) => {
                args.iter().cloned().rev().collect()
            }
            _ => Vec::new(),
        };
        FactIterator { stack }
    }
}

// Implementation of the Breadth First tree walk algorithm.
impl<'a> Iterator for FactIterator<'a> {
    type Item = TermRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.stack.pop() {
            None => None,
            Some(term_ref) => {
                if let TermRef::Clause(.., ref args) = term_ref {
                    let mut new = args.clone();
                    new.reverse();
                    mem::swap(&mut self.stack, &mut new);
                    self.stack.append(&mut new);
                }
                Some(term_ref)
            }
        }
    }
}

// impl<'a> From<TermRef<'a>> for FactIterator<'a> {
//     fn from(term_ref: TermRef<'a>) -> FactIterator<'a> {
//         FactIterator::new(term_ref)
//     }
// }
