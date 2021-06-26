use prolog_parser::{Atom, Constant, Term};

use crate::clause;
#[allow(unused_imports)]
use crate::codegen;
use crate::codegen::{TermCompilation, TermIr};
use crate::instructions::{ControlInstruction, Instr, QueryInstruction, Reg};

use std::mem;
use std::vec;

impl TermCompilation for QueryInstruction {
    // type Iterator = vec::IntoIter<TermIr<'a>>;
    type Iterator = QueryIterator;

    fn into_iter(term: TermIr) -> Self::Iterator {
        // let mut terms = Vec::new();
        // let mut f = |term: &TermIr<'a>| terms.push(term.clone());
        // codegen::post_order_tree_walk(&mut f, &term);
        // terms.pop(); // Remove the last element.
        // terms.into_iter()
        QueryIterator::new(term)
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
        Instr::Query(QueryInstruction::PutStructure(pi, i))
    }

    fn variable(i: Reg) -> Instr {
        Instr::Query(QueryInstruction::SetVariable(i))
    }

    fn value(i: Reg) -> Instr {
        Instr::Query(QueryInstruction::SetValue(i))
    }

    fn unsafe_value(i: Reg) -> Instr {
        Instr::Query(QueryInstruction::SetLocalValue(i))
    }

    fn constant(c: Constant) -> Instr {
        Instr::Query(QueryInstruction::SetConstant(c))
    }

    fn void(n: usize) -> Instr {
        Instr::Query(QueryInstruction::SetVoid(n))
    }

    fn list(i: usize) -> Instr {
        Instr::Query(QueryInstruction::PutList(i))
    }

    fn arg_variable(n: Reg, i: usize) -> Instr {
        Instr::Query(QueryInstruction::PutVariable(n, i))
    }

    fn arg_value(n: Reg, i: usize) -> Instr {
        Instr::Query(QueryInstruction::PutValue(n, i))
    }

    fn arg_unsafe_value(n: Reg, i: usize) -> Instr {
        let n = match n {
            Reg::X(_) => {
                panic!("Query: Unexpected register for unsafe variable")
            }
            Reg::Y(n) => n,
        };
        Instr::Query(QueryInstruction::PutUnsafeValue(n, i))
    }

    fn arg_constant(c: Constant, i: usize) -> Instr {
        Instr::Query(QueryInstruction::PutConstant(c, i))
    }

    fn is_query() -> bool {
        true
    }
}

pub struct QueryIterator {
    stack: Vec<TermIr>,
    stacks: Vec<Vec<TermIr>>, // Old stacks.
}

impl QueryIterator {
    fn new(term_ir: TermIr) -> QueryIterator {
        let stack = match term_ir {
            TermIr::Compound(.., ref args) => {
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
impl Iterator for QueryIterator {
    type Item = TermIr;

    fn next(&mut self) -> Option<Self::Item> {
        // FIXME: Make this simpler if possible.
        loop {
            return match self.stack.pop() {
                Some(term_ir) => {
                    if let TermIr::Compound(.., ref args) = term_ir {
                        let mut new = args.clone();
                        new.reverse();
                        self.stack.push(term_ir);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else if let TermIr::Cons(.., ref left, ref right) =
                        term_ir
                    {
                        let new = vec![*right.clone(), *left.clone()];
                        self.stack.push(term_ir);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else {
                        Some(term_ir)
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
