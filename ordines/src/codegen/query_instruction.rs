use prolog_parser::Sym;

use crate::clause;
use crate::codegen;
use crate::codegen::{CompilationTarget, TermRef};
use crate::instructions::QueryInstruction;

use std::mem;
use std::vec;

impl<'a> CompilationTarget<'a> for QueryInstruction {
    // type Iterator = vec::IntoIter<TermRef<'a>>;
    type Iterator = QueryIterator<'a>;

    fn make_iter(term: TermRef<'a>) -> Self::Iterator {
        // let mut terms = Vec::new();
        // let mut f = |term: TermRef<'a>| terms.push(term);
        // codegen::depth_first_walk1(&mut f, term);
        // terms.into_iter()
        QueryIterator::new(term)
    }

    fn structure(cell_num: usize, (atom, arity): (Sym, usize)) -> Self {
        // TODO: Where is the module?
        QueryInstruction::PutStructure(
            clause::Pi::Func((atom, atom), arity),
            cell_num,
        )
    }

    fn value(cell_num: usize) -> Self {
        QueryInstruction::SetValue(cell_num)
    }

    fn variable(cell_num: usize) -> Self {
        QueryInstruction::SetVariable(cell_num)
    }
}

pub struct QueryIterator<'a> {
    stack: Vec<TermRef<'a>>,
    stacks: Vec<Vec<TermRef<'a>>>, // Old stacks.
}

impl<'a> QueryIterator<'a> {
    fn new(term_ref: TermRef<'a>) -> QueryIterator<'a> {
        QueryIterator {
            stack: vec![term_ref],
            stacks: Vec::new(),
        }
    }
}

// Implementation of the Depth First tree walk algorithm.
impl<'a> Iterator for QueryIterator<'a> {
    type Item = TermRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        // FIXME: Make this simpler if possible.
        loop {
            return match self.stack.pop() {
                Some(term_ref) => {
                    if let TermRef::Clause(.., ref leaves) = term_ref {
                        let mut new = leaves.clone();
                        new.reverse();
                        self.stack.push(term_ref);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else {
                        Some(term_ref)
                    }
                }
                None => {
                    match self.stacks.pop() {
                        Some(stack) => {
                            self.stack = stack;
                            self.stack.pop()
                        }
                        None => None,
                    }
                }
            };
        }
    }
}
