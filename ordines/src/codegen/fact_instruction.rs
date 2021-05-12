use prolog_parser::{Constant, Sym, Term};

use crate::clause;
use crate::codegen::{Reg, TermCompilation, TermRef};
use crate::instructions::{ControlInstruction, FactInstruction, Instr};

use std::mem;
use std::vec;

impl<'term, 'sym: 'term> TermCompilation<'term, 'sym>
    for FactInstruction<'sym>
{
    type Iterator = FactIterator<'term, 'sym>;

    fn into_iter(term_ref: TermRef<'term, 'sym>) -> Self::Iterator {
        FactIterator::new(term_ref)
    }

    fn structure((atom, arity): (Sym<'sym>, usize), reg: Reg) -> Instr {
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

    fn variable(i: Reg) -> Instr<'sym> {
        Instr::Fact(FactInstruction::UnifyVariable(i))
    }

    fn value(i: Reg) -> Instr<'sym> {
        Instr::Fact(FactInstruction::UnifyValue(i))
    }

    fn unsafe_value(i: Reg) -> Instr<'sym> {
        Instr::Fact(FactInstruction::UnifyLocalValue(i))
    }

    fn constant(c: Constant<'sym>) -> Instr<'sym> {
        Instr::Fact(FactInstruction::UnifyConstant(c))
    }

    fn void(n: usize) -> Instr<'sym> {
        Instr::Fact(FactInstruction::UnifyVoid(n))
    }

    fn list(i: usize) -> Instr<'sym> {
        Instr::Fact(FactInstruction::GetList(i))
    }

    fn arg_variable(n: Reg, i: usize) -> Instr<'sym> {
        Instr::Fact(FactInstruction::GetVariable(n, i))
    }

    fn arg_value(n: Reg, i: usize) -> Instr<'sym> {
        Instr::Fact(FactInstruction::GetValue(n, i))
    }

    fn arg_constant(c: Constant<'sym>, i: usize) -> Instr<'sym> {
        Instr::Fact(FactInstruction::GetConstant(c, i))
    }

    fn is_fact() -> bool {
        true
    }

    fn control(term: &'term Term<'sym>) -> Option<Instr<'sym>> {
        match term {
            Term::Atomic(Constant::Atom(_)) | Term::Compound(..) => {
                Some(Instr::from(ControlInstruction::Proceed))
            }
            _ => None,
        }
    }
}

pub struct FactIterator<'term, 'sym: 'term> {
    stack: Vec<TermRef<'term, 'sym>>,
}

impl<'term, 'sym: 'term> FactIterator<'term, 'sym> {
    fn new(term_ref: TermRef<'term, 'sym>) -> FactIterator<'term, 'sym> {
        let stack = match term_ref {
            TermRef::Compound(.., ref args) => {
                args.iter().cloned().rev().collect()
            }
            _ => Vec::new(),
        };
        FactIterator { stack }
    }
}

// Implementation of the Breadth First tree walk algorithm.
impl<'term, 'sym: 'term> Iterator for FactIterator<'term, 'sym> {
    type Item = TermRef<'term, 'sym>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.stack.pop() {
            None => None,
            Some(term_ref) => {
                if let TermRef::Compound(.., ref args) = term_ref {
                    let mut new = args.clone();
                    new.reverse();
                    mem::swap(&mut self.stack, &mut new);
                    self.stack.append(&mut new);
                } else if let TermRef::Cons(.., ref left, ref right) = term_ref
                {
                    let mut new = vec![*right.clone(), *left.clone()];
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
