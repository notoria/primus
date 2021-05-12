use prolog_parser::{Constant, Sym, Term};

use crate::clause;
#[allow(unused_imports)]
use crate::codegen;
use crate::codegen::{TermCompilation, TermRef};
use crate::instructions::{ControlInstruction, Instr, QueryInstruction, Reg};

use std::mem;
use std::vec;

impl<'term, 'sym: 'term> TermCompilation<'term, 'sym>
    for QueryInstruction<'sym>
{
    // type Iterator = vec::IntoIter<TermRef<'a>>;
    type Iterator = QueryIterator<'term, 'sym>;

    fn into_iter(term: TermRef<'term, 'sym>) -> Self::Iterator {
        // let mut terms = Vec::new();
        // let mut f = |term: &TermRef<'a>| terms.push(term.clone());
        // codegen::post_order_tree_walk(&mut f, &term);
        // terms.pop(); // Remove the last element.
        // terms.into_iter()
        QueryIterator::new(term)
    }

    fn structure((atom, arity): (Sym<'sym>, usize), reg: Reg) -> Instr<'sym> {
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

    fn variable(i: Reg) -> Instr<'sym> {
        Instr::Query(QueryInstruction::SetVariable(i))
    }

    fn value(i: Reg) -> Instr<'sym> {
        Instr::Query(QueryInstruction::SetValue(i))
    }

    fn unsafe_value(i: Reg) -> Instr<'sym> {
        Instr::Query(QueryInstruction::SetLocalValue(i))
    }

    fn constant(c: Constant<'sym>) -> Instr<'sym> {
        Instr::Query(QueryInstruction::SetConstant(c))
    }

    fn void(n: usize) -> Instr<'sym> {
        Instr::Query(QueryInstruction::SetVoid(n))
    }

    fn list(i: usize) -> Instr<'sym> {
        Instr::Query(QueryInstruction::PutList(i))
    }

    fn arg_variable(n: Reg, i: usize) -> Instr<'sym> {
        Instr::Query(QueryInstruction::PutVariable(n, i))
    }

    fn arg_value(n: Reg, i: usize) -> Instr<'sym> {
        Instr::Query(QueryInstruction::PutValue(n, i))
    }

    fn arg_unsafe_value(n: Reg, i: usize) -> Instr<'sym> {
        let n = match n {
            Reg::X(_) => {
                panic!("Query: Unexpected register for unsafe variable")
            }
            Reg::Y(n) => n,
        };
        Instr::Query(QueryInstruction::PutUnsafeValue(n, i))
    }

    fn arg_constant(c: Constant<'sym>, i: usize) -> Instr<'sym> {
        Instr::Query(QueryInstruction::PutConstant(c, i))
    }

    fn is_query() -> bool {
        true
    }

    fn control(term: &'term Term<'sym>) -> Option<Instr<'sym>> {
        match term {
            Term::Atomic(Constant::Atom(sym)) => {
                let pi = clause::Pi(*sym, 0);
                Some(Instr::from(ControlInstruction::Call(pi)))
            }
            Term::Compound(sym, ref args) => {
                let pi = clause::Pi(*sym, args.len());
                Some(Instr::from(ControlInstruction::Call(pi)))
            }
            _ => None,
        }
    }
}

pub struct QueryIterator<'term, 'sym: 'term> {
    stack: Vec<TermRef<'term, 'sym>>,
    stacks: Vec<Vec<TermRef<'term, 'sym>>>, // Old stacks.
}

impl<'term, 'sym: 'term> QueryIterator<'term, 'sym> {
    fn new(term_ref: TermRef<'term, 'sym>) -> QueryIterator<'term, 'sym> {
        let stack = match term_ref {
            TermRef::Compound(.., ref args) => {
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
impl<'term, 'sym: 'term> Iterator for QueryIterator<'term, 'sym> {
    type Item = TermRef<'term, 'sym>;

    fn next(&mut self) -> Option<Self::Item> {
        // FIXME: Make this simpler if possible.
        loop {
            return match self.stack.pop() {
                Some(term_ref) => {
                    if let TermRef::Compound(.., ref args) = term_ref {
                        let mut new = args.clone();
                        new.reverse();
                        self.stack.push(term_ref);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else if let TermRef::Cons(.., ref left, ref right) =
                        term_ref
                    {
                        let new = vec![*right.clone(), *left.clone()];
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
