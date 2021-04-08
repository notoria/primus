use prolog_parser::Sym;

use crate::clause;
use crate::codegen;
use crate::codegen::{CompilationTarget, TermRef};
use crate::instructions::FactInstruction;

use std::mem;
use std::vec;

impl<'a> CompilationTarget<'a> for FactInstruction {
    type Iterator = FactIterator<'a>;

    fn make_iter(term_ref: TermRef<'a>) -> Self::Iterator {
        FactIterator::new(term_ref)
    }

    fn structure(cell_num: usize, (atom, arity): (Sym, usize)) -> Self {
        // TODO: Where is the module?
        FactInstruction::GetStructure(
            clause::Pi::Func((atom, atom), arity),
            cell_num,
        )
    }

    fn value(cell_num: usize) -> Self {
        FactInstruction::UnifyValue(cell_num)
    }

    fn variable(cell_num: usize) -> Self {
        FactInstruction::UnifyVariable(cell_num)
    }
}

pub struct FactIterator<'a> {
    stack: Vec<TermRef<'a>>,
}

impl<'a> FactIterator<'a> {
    fn new(term_ref: TermRef<'a>) -> FactIterator<'a> {
        FactIterator {
            stack: vec![term_ref],
        }
    }
}

// Implementation of the Breadth First tree walk algorithm.
impl<'a> Iterator for FactIterator<'a> {
    type Item = TermRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.stack.pop() {
            None => None,
            Some(term_ref) => {
                if let TermRef::Clause(.., ref leaves) = term_ref {
                    let mut new = leaves.clone();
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
