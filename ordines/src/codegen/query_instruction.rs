use prolog_parser::{Constant, Sym, Term};

use crate::clause;
use crate::codegen;
use crate::codegen::{TermCompilation, TermRef};
use crate::instructions::{ControlInstruction, Instr, QueryInstruction};

use std::mem;
use std::vec;

impl<'a> TermCompilation<'a> for QueryInstruction {
    // type Iterator = vec::IntoIter<TermRef<'a>>;
    type Iterator = QueryIterator<'a>;

    fn into_iter(term: TermRef<'a>) -> Self::Iterator {
        // let mut terms = Vec::new();
        // let mut f = |term: &TermRef<'a>| terms.push(term.clone());
        // codegen::post_order_tree_walk(&mut f, &term);
        // terms.pop(); // Remove the last element.
        // terms.into_iter()
        QueryIterator::new(term)
    }

    fn structure((atom, arity): (Sym, usize), i: usize) -> Instr {
        // TODO: Where is the module?
        let pi = clause::Pi::new(atom, arity);
        Instr::Query(QueryInstruction::PutStructure(pi, i))
    }

    fn variable(i: usize) -> Instr {
        Instr::Query(QueryInstruction::SetVariable(i))
    }

    fn value(i: usize) -> Instr {
        Instr::Query(QueryInstruction::SetValue(i))
    }

    fn arg_variable(n: usize, i: usize) -> Instr {
        Instr::Query(QueryInstruction::PutVariable(n, i))
    }

    fn arg_value(n: usize, i: usize) -> Instr {
        Instr::Query(QueryInstruction::PutValue(n, i))
    }

    fn control(term: &'a Term) -> Option<Instr> {
        match term {
            Term::Constant(Constant::Atom(sym)) => {
                let pi = clause::Pi(*sym, 0);
                Some(Instr::from(ControlInstruction::Call(pi)))
            }
            Term::Clause(sym, ref args) => {
                let pi = clause::Pi(*sym, args.len());
                Some(Instr::from(ControlInstruction::Call(pi)))
            }
            _ => None,
        }
    }
}

pub struct QueryIterator<'a> {
    stack: Vec<TermRef<'a>>,
    stacks: Vec<Vec<TermRef<'a>>>, // Old stacks.
}

impl<'a> QueryIterator<'a> {
    fn new(term_ref: TermRef<'a>) -> QueryIterator<'a> {
        let stack = match term_ref {
            TermRef::Clause(.., ref args) => {
                args.iter().cloned().rev().collect()
            }
            _ => Vec::new(),
        };
        QueryIterator {
            stack,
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
                    if let TermRef::Clause(.., ref args) = term_ref {
                        let mut new = args.clone();
                        new.reverse();
                        self.stack.push(term_ref);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else {
                        Some(term_ref)
                    }
                }
                None => match self.stacks.pop() {
                    Some(stack) => {
                        self.stack = stack;
                        self.stack.pop()
                    }
                    None => None,
                },
            };
        }
    }
}
