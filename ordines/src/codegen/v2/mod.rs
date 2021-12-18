// TODO: Rewrite this once more.
// This isn't fast enough, it's inefficient.
use prolog_parser::{Atom, Constant, Term, Var};

use crate::instructions::{
    Choice, Control, Cut, Get, Indexing, Instr, Put, Rg, Set, Table, Unify,
};
use crate::machine::Code;
use crate::predicate::{self, Clause, Pi, Predicate};

use std::cmp;
use std::collections::{HashMap, HashSet};
use std::convert::TryInto;
use std::fmt::Debug;
use std::hash::Hash;
use std::mem;
use std::vec;

// [Allocate], Head, [Neck], [GetLevel], Body, [Deallocate], Proceed

type Id = usize;

#[derive(Debug, Clone)]
enum TermIr {
    Variable(Id, Var),
    Atomic(Id, Constant),
    Compound(Id, Atom, Vec<TermIr>),
}

impl TermIr {
    fn from(term: Term) -> TermIr {
        TermIr::from_(&mut HashMap::new(), &mut 0, term)
    }

    fn from_(
        visited: &mut HashMap<Var, usize>,
        id: &mut usize,
        term: Term,
    ) -> TermIr {
        /*
        let _id = match visited.get(&term).cloned() {
            Some(id) => id,
            None => {
                let _id = *id;
                visited.insert(term.clone(), _id);
                *id += 1;
                _id
            }
        };
        // */
        /*
        match term {
            Term::Variable(name) => match visited.get(&name).cloned() {
                Some(id) => TermIr::Variable(id, name),
                None => {
                    let term = TermIr::Variable(*id, name.clone());
                    visited.insert(name, *id);
                    *id += 1;
                    term
                }
            },
            Term::Atomic(constant) => {
                let term = TermIr::Atomic(*id, constant);
                *id += 1;
                term
            }
            Term::Compound(atom, args) => {
                let args = args
                    .into_iter()
                    .map(|term| TermIr::from_(visited, id, term))
                    .collect();
                let term = TermIr::Compound(*id, atom, args);
                *id += 1;
                term
            }
        }
        // */
        let mut pairs = Vec::new();
        let mut indices = Vec::new();
        let mut input = vec![term];
        let mut output = Vec::new();
        loop {
            match (pairs.last(), indices.last()) {
                (Some((_, arity)), Some(i)) => {
                    let arity = *arity;
                    let i = *i;
                    let len = output[i..].len();
                    if len == arity {
                        let _ = indices.pop();
                        let (atom, _) = pairs.pop().unwrap();
                        let args = output.split_off(i);
                        let term = TermIr::Compound(*id, atom, args);
                        *id += 1;
                        output.push(term);
                        continue;
                    } else if len > arity {
                        unreachable!()
                    }
                }
                (None, None) => (),
                _ => unreachable!(),
            }
            let term = match input.pop() {
                Some(term) => term,
                None => break,
            };
            match term {
                Term::Variable(name) => match visited.get(&name).cloned() {
                    Some(id) => output.push(TermIr::Variable(id, name)),
                    None => {
                        let term = TermIr::Variable(*id, name.clone());
                        visited.insert(name, *id);
                        *id += 1;
                        output.push(term)
                    }
                },
                Term::Atomic(constant) => {
                    let term = TermIr::Atomic(*id, constant);
                    *id += 1;
                    output.push(term)
                }
                Term::Compound(atom, args) => {
                    pairs.push((atom, args.len()));
                    indices.push(output.len());
                    input.extend(args.into_iter().rev());
                }
            }
        }
        assert!(output.len() == 1);
        output.pop().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Storage {
    Heap,
    Stack,
}

// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
enum Either<T, U>
where
    T: Debug + Clone + PartialEq,
    U: Debug + Clone + PartialEq,
{
    Left(T),
    Right(U),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Ku {
    Known(Rg),
    Unknown(Id),
}

impl From<Rg> for Ku {
    fn from(rg: Rg) -> Ku {
        Ku::Known(rg)
    }
}

// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[derive(Debug, Clone)]
enum Wir {
    Put(Ha, Ku),
    Get(Ha, Ku),
    Set(Ar),
    Unify(Ar),
    Instr(Instr),
}

/// Head Argument.
#[derive(Debug, Clone, PartialEq)]
enum Ha {
    Variable(Ku),
    Value(Ku),
    Structure(Pi),
    List,
}

/// Argument.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Ar {
    Variable(Ku), // Heap. Str/Put
    Value(Ku),    // Heap. Str/Get
    Local(Ku),    // From stack to heap.
}

// void_pass: independent, local_pass: all

/*
#[allow(dead_code)]
fn term_pre_order_tree_walk<'a, F>(f: &mut F, term: &'a Term)
where
    F: FnMut(&'a Term),
{
    /*
    f(term);
    match term {
        Term::Variable(..) => (),
        Term::Atomic(..) => (),
        Term::Compound(.., args) => {
            args.iter().for_each(|l| term_pre_order_tree_walk(f, l))
        }
    }
    // */
    let mut terms = vec![term];
    while let Some(term) = terms.pop() {
        f(term);
        match term {
            Term::Variable(..) => (),
            Term::Atomic(..) => (),
            Term::Compound(.., args) => terms.extend(args.iter().rev()),
        }
    }
}

#[allow(dead_code)]
fn walk<F, T>(f: &mut F, term: Term) -> T
where
    F: FnMut(Term) -> T,
{
    f(term)
}
// */

fn first_instantiated_index(predicate: &Predicate) -> Option<usize> {
    let mut index = None;
    match predicate.first() {
        Some(clause) if clause.args().is_some() => (),
        Some(_) | None => return index,
    }
    for clause in predicate.iter() {
        let args = clause.args().unwrap();
        for (i, arg) in args.iter().enumerate() {
            if let Some(index) = index {
                if i >= index {
                    break;
                }
            }
            match *arg {
                Term::Variable(..) => (),
                _ => {
                    index = Some(i);
                    break;
                }
            }
        }
    }

    index
}

fn split_clauses(index: usize, predicate: Predicate) -> Vec<Vec<Clause>> {
    let mut sequence = Vec::new();
    let mut subsequence = Vec::new();
    for clause in predicate {
        match clause.args().unwrap()[index] {
            Term::Variable(_) => {
                if !subsequence.is_empty() {
                    sequence.push(subsequence);
                    subsequence = Vec::new();
                }
                sequence.push(vec![clause]);
            }
            _ => subsequence.push(clause),
        }
    }
    if !subsequence.is_empty() {
        sequence.push(subsequence);
    }
    sequence
}

fn choice_code(codes: &[Code], mut labels: Vec<usize>) -> Code {
    let index_code = |i| -> usize {
        1 + codes[..i].iter().map(|code| code.len()).sum::<usize>()
    };
    let mut code = Code::with_capacity(labels.len());
    let last = labels.pop().unwrap();
    let mut iter = labels.into_iter();

    let first = iter.next().unwrap();
    let l = index_code(first);
    code.push(Instr::from(Choice::Try(l + 1)));
    for l in iter.map(index_code) {
        code.push(Instr::from(Choice::Retry(l + 1)));
    }
    let l = index_code(last);
    code.push(Instr::from(Choice::Trust(l + 1)));

    code
}

fn shifts_code_table<T: Eq + Hash + Ord>(
    shift: usize,
    tshift: usize,
    codes: &[Code],
    table: HashMap<T, Vec<usize>>,
) -> (Code, Table<T, usize>) {
    let index_code = |i| -> usize {
        1 + codes[..i].iter().map(|code| code.len()).sum::<usize>()
    };
    let mut code = Code::new();
    let mut acc = tshift + 1; // It's for try, retry, trust.
    let mut table: Vec<_> = table.into_iter().collect();
    table.sort();
    let table: HashMap<_, _> = table
        .into_iter()
        .map(|(key, mut labels)| {
            let len = labels.len();
            if len > 1 {
                code.extend(choice_code(codes, labels));

                let i = acc;
                acc += len;
                (key, i)
            } else {
                let i = labels.pop().unwrap();
                let l = index_code(i) + 1 + shift;
                (key, l)
            }
        })
        .collect();
    let table = Table::from(table);
    (code, table)
}

fn compile_subsequence(index: usize, mut subsequence: Vec<Clause>) -> Code {
    if subsequence.len() == 1 {
        let clause = subsequence.pop().unwrap();
        compile_clause(clause)
    } else {
        let mut constants = HashMap::new();
        let mut structures = HashMap::new();
        let mut lists = Vec::new();
        subsequence.iter().enumerate().for_each(|(i, clause)| {
            match &clause.args().unwrap()[index] {
                Term::Variable(_) => unreachable!(),
                Term::Atomic(c) => {
                    constants.entry(c.clone()).or_insert_with(Vec::new).push(i);
                }
                Term::Compound(atom, args) => {
                    if &**atom == "." && args.len() == 2 {
                        lists.push(i);
                    } else {
                        let pi = Pi(atom.clone(), args.len());
                        structures.entry(pi).or_insert_with(Vec::new).push(i);
                    }
                }
            }
        });
        let mut codes = Vec::with_capacity(subsequence.len());
        {
            let last = subsequence.pop().unwrap();
            let mut iter = subsequence.into_iter();
            let first = iter.next().unwrap();
            let mut code = compile_clause(first);
            code.insert(0, Instr::from(Choice::TryMeElse(code.len() + 1)));
            codes.push(code);
            for clause in iter {
                let mut code = compile_clause(clause);
                let instr = Instr::from(Choice::RetryMeElse(code.len() + 1));
                code.insert(0, instr);
                codes.push(code);
            }
            let mut code = compile_clause(last);
            code.insert(0, Instr::from(Choice::TrustMe));
            codes.push(code);
        }

        let c_size: usize = constants
            .values()
            .filter(|vec| vec.len() > 1)
            .map(|vec| vec.len())
            .sum();
        let l_size = lists.len();
        let s_size: usize = structures
            .values()
            .filter(|vec| vec.len() > 1)
            .map(|vec| vec.len())
            .sum();

        let mut shift2 = 0;
        let size = {
            let mut size = 0;
            if c_size > 1 {
                shift2 += 1;
                size += c_size;
            } else if constants.len() > 1 {
                shift2 += 1;
            }
            if l_size > 1 {
                size += l_size;
            }
            if s_size > 1 {
                shift2 += 1;
                size += s_size;
            } else if structures.len() > 1 {
                shift2 += 1;
            }
            size
        };
        let v = shift2 + size;
        let index_code = |i| -> usize {
            1 + codes[..i].iter().map(|code| code.len()).sum::<usize>()
        };

        // eprintln!("cls: {:?} {:?} {:?}", constants, lists, structures);
        // eprintln!("{} {} {}  {} {}", c_size, l_size, s_size, shift2, size);

        let mut code = Code::new();
        let n = index.try_into().unwrap();
        code.push(Instr::from(Indexing::SwitchOnTerm(n, 0, 0, 0, 0)));

        // Constant.
        let c = if c_size > 1 || constants.len() > 1 {
            let c = code.len();
            let _shift = shift2 - c;
            let (_code, table) =
                shifts_code_table(v - c, _shift, &codes[..], constants);
            code.push(Instr::from(Indexing::SwitchOnConstant(index, table)));
            (c, _code)
        } else if constants.len() == 1 {
            let i = constants.into_values().next().unwrap().pop().unwrap();
            (1 + v + index_code(i), Code::new())
        } else {
            (0, Code::new())
        };

        // Structure.
        let s = if s_size > 1 || structures.len() > 1 {
            let s = code.len();
            let _shift = size - if s_size > 1 { s_size } else { 0 };
            let (_code, table) =
                shifts_code_table(v - s, _shift, &codes[..], structures);
            code.push(Instr::from(Indexing::SwitchOnStructure(index, table)));
            (s, _code)
        } else if structures.len() == 1 {
            let i = structures.into_values().next().unwrap().pop().unwrap();
            (1 + v + index_code(i), Code::new())
        } else {
            (0, Code::new())
        };

        // List.
        let l = if l_size > 1 {
            let _code = choice_code(&codes[..], lists);
            (code.len() + c.1.len(), _code)
        } else if l_size == 1 {
            let i = lists.pop().unwrap();
            (1 + v + index_code(i), Code::new())
        } else {
            (0, Code::new())
        };

        let [c, l, s] = [c, l, s].map(|(l, _code)| {
            code.extend(_code);
            l
        });
        code[0] = Instr::from(Indexing::SwitchOnTerm(n, v + 1, c, l, s));

        for (i, instr) in code.iter_mut().rev().enumerate() {
            match instr {
                Instr::Choice(instr) => match instr {
                    Choice::Try(ref mut l)
                    | Choice::Retry(ref mut l)
                    | Choice::Trust(ref mut l) => *l += i,
                    _ => (),
                },
                _ => (),
            }
        }
        codes.into_iter().for_each(|_code| code.extend(_code));
        // code.iter().for_each(|instr| eprintln!("{:?}", instr));
        code
    }
}

pub fn compile_predicates_from_clauses(
    clauses: Vec<Clause>,
) -> Vec<(Pi, Code)> {
    let predicates = predicate::gather_from_clauses(clauses);
    let mut pi_code = Vec::with_capacity(predicates.len());
    // Predicates can be compiled in parallel.
    for predicate in predicates {
        // let pi = predicate.pi();
        // let pi = predicate[0].pi();
        let atom = predicate[0].name().clone();
        let arity = predicate[0].arity();
        let pi = Pi(atom, arity);
        let code = compile_predicate(predicate);
        pi_code.push((pi, code));
    }
    pi_code
}

pub fn compile_predicate(mut predicate: Predicate) -> Code {
    let mut code = vec![Instr::from(Cut::Block)];
    match first_instantiated_index(&predicate) {
        None => {
            if predicate.len() == 1 {
                let clause = predicate.pop().unwrap();
                code.extend(compile_clause(clause));
            } else {
                let last = predicate.pop().unwrap();
                let mut iter = predicate.into_iter();
                let first = iter.next().unwrap();
                let _code = compile_clause(first);
                code.push(Instr::from(Choice::TryMeElse(_code.len() + 1)));
                code.extend(_code);
                for clause in iter {
                    let _code = compile_clause(clause);
                    let instr =
                        Instr::from(Choice::RetryMeElse(_code.len() + 1));
                    code.push(instr);
                    code.extend(_code);
                }
                code.push(Instr::from(Choice::TrustMe));
                code.extend(compile_clause(last));
            }
        }
        Some(index) => {
            let mut sequence = split_clauses(index, predicate);
            if sequence.len() == 1 {
                let subsequence = sequence.pop().unwrap();
                code.extend(compile_subsequence(index, subsequence));
            } else {
                // sequence
                //     .iter()
                //     .for_each(|subsequence| eprint!(" {}", subsequence.len()));
                // eprintln!("\nsequence");
                let last = sequence.pop().unwrap();
                let mut iter = sequence.into_iter();
                let first = iter.next().unwrap();
                let _code = compile_subsequence(index, first);
                code.push(Instr::from(Choice::TryMeElse(_code.len() + 1)));
                code.extend(_code);
                for subsequence in iter {
                    let _code = compile_subsequence(index, subsequence);
                    let instr =
                        Instr::from(Choice::RetryMeElse(_code.len() + 1));
                    code.push(instr);
                    code.extend(_code);
                }
                code.push(Instr::from(Choice::TrustMe));
                code.extend(compile_subsequence(index, last));
            }
        }
    }
    code
}

pub fn compile_clause(clause: Clause) -> Code {
    let consecutive_cut = |t0: &mut Term, t1: &mut Term| -> bool {
        let b0 = match t0 {
            Term::Atomic(Constant::Atom(atom)) if &**atom == "!" => true,
            _ => false,
        };
        let b1 = match t1 {
            Term::Atomic(Constant::Atom(atom)) if &**atom == "!" => true,
            _ => false,
        };
        b0 & b1
    };
    let mut old_new = HashMap::new();
    let mut id = 0;
    let mut rename = |term: Term| -> Term {
        match term {
            Term::Variable(old) => match old_new.get(&old).cloned() {
                Some(new) => Term::Variable(new),
                None => {
                    let new = Var::from(format!("_{}", id));
                    id += 1;
                    if &*old != "_" {
                        old_new.insert(old, new.clone());
                    }
                    Term::Variable(new)
                }
            },
            term => term,
        }
    };
    let (head, body) = match clause {
        Clause::Fact(term) => match term {
            Term::Variable(_) => unreachable!(),
            // TODO: Handle query elsewhere.
            Term::Compound(atom, mut args)
                if &*atom == "?-" && args.len() == 1 =>
            {
                let mut body = args.pop().unwrap().unfold_by_pi((",", 2));
                body.dedup_by(consecutive_cut);
                let body: Vec<_> = body
                    .into_iter()
                    .map(|term| term.pre_order_walk(&mut rename))
                    .collect();
                (None, Some(body))
            }
            head => {
                let head = head.pre_order_walk(&mut rename);
                (Some(head), None)
            }
        },
        Clause::Rule(head, mut body) => {
            body.dedup_by(consecutive_cut);
            let head = head.pre_order_walk(&mut rename);
            let body: Vec<_> = body
                .into_iter()
                .map(|term| term.pre_order_walk(&mut rename))
                .collect();
            (Some(head), Some(body))
        }
    };
    let mut head_vs = Vec::new();
    if let Some(ref head) = head {
        head.pre_order_walk_by_ref(&mut |term: &Term| match term {
            Term::Variable(var) => head_vs.push(var.clone()),
            _ => (),
        });
        // head_vs.reverse();
    }
    let mut body_vss = Vec::new();
    if let Some(ref body) = body {
        let iter = match &body[0] {
            Term::Atomic(Constant::Atom(atom)) if &**atom == "!" => {
                let mut iter = body.iter();
                let _ = iter.next();
                iter
            }
            _ => body.iter(),
        };
        for goal in iter {
            let mut body_vs = Vec::new();
            match goal {
                Term::Atomic(Constant::Atom(atom)) if &**atom == "!" => {
                    body_vs.push(atom.clone())
                }
                _ => {
                    goal.pre_order_walk_by_ref(&mut |term: &Term| match term {
                        Term::Variable(var) => body_vs.push(var.clone()),
                        _ => (),
                    });
                }
            }
            // body_vs.reverse();
            body_vss.push(body_vs);
        }
    }

    // eprintln!("{:?}", old_new);
    // eprintln!("Head: {:?}", head_vs);
    // eprintln!("Body: {:?}", body_vss);

    let mut ys = Vec::new();
    let mut vs_num: HashMap<Var, usize> = HashMap::new();
    if body_vss.len() > 0 {
        let mut vs0 = head_vs.clone();
        vs0.extend_from_slice(&body_vss[0]);
        let mut yss = vec![&vs0];
        yss.extend(body_vss[1..].iter());
        // yss.reverse();
        // eprintln!("yss: {:?}", yss);
        for i in (0..yss.len()).rev() {
            yss[i].iter().rev().for_each(|v| {
                let v = v.clone();
                *vs_num.entry(v.clone()).or_insert(0) += 1;
                if !ys.contains(&v) {
                    if &*v != "!" {
                        yss[..i].iter().rev().any(|body_vs| {
                            if body_vs.contains(&v) {
                                ys.push(v.clone());
                                true
                            } else {
                                false
                            }
                        });
                    } else {
                        ys.push(v);
                    }
                }
            });
        }
        /*
        for vs in [&body_vss[0], &head_vs].iter() {
            vs.iter().for_each(|v| {
                let v = v.clone();
                *vs_num.entry(v.clone()).or_insert(0) += 1;
                if !ys.contains(&v) {
                    if &*v != "!" {
                        body_vss.iter().skip(1).any(|body_vs| {
                            if body_vs.contains(&v) {
                                ys.push(v.clone());
                                true
                            } else {
                                false
                            }
                        });
                    } else {
                        ys.push(v);
                    }
                }
            });
        }
        for i in 1..body_len {
            body_vss[i].iter().for_each(|v| {
                let v = v.clone();
                *vs_num.entry(v.clone()).or_insert(0) += 1;
                if !ys.contains(&v) {
                    if &*v != "!" {
                        body_vss.iter().skip(i + 1).any(|body_vs| {
                            if body_vs.contains(&v) {
                                ys.push(v.clone());
                                true
                            } else {
                                false
                            }
                        });
                    } else {
                        ys.push(v);
                    }
                }
            });
        }
        // */
        // ys.reverse();
    } else {
        // Head only case.
        head_vs
            .iter()
            .for_each(|v| *vs_num.entry(v.clone()).or_insert(0) += 1);
    }
    let singletons: Vec<_> = vs_num
        .iter()
        .filter(|(_, v)| **v == 1)
        .filter(|(k, _)| &***k != "!")
        .map(|(k, _)| k.clone())
        // .filter_map(|(k, v)| if *v == 1 { Some(k.clone()) } else { None })
        .collect();

    // eprintln!("ys: {:?}", ys);
    // eprintln!("vs_num: {:?}", vs_num);
    // eprintln!("singletons: {:?}", singletons);

    let allocate_cuts = |goals: &[Term]| -> (bool, bool, bool) {
        let allocated;
        let is_cut = |term: &Term| match term {
            Term::Atomic(Constant::Atom(atom)) if &**atom == "!" => true,
            _ => false,
        };
        let has_deep_cut = goals.iter().skip(1).any(|term| is_cut(term));
        let has_neck_cut = is_cut(&goals[0]);
        if has_deep_cut {
            allocated = true;
        } else if has_neck_cut {
            allocated = goals.len() > 2;
        } else {
            allocated = goals.len() > 1;
        }
        (allocated, has_neck_cut, has_deep_cut)
    };
    match (head, body) {
        (Some(head), None) => {
            let head = TermIr::from(head);
            // eprintln!("{:?}", head);
            let code = generate_fact_instr(head, &singletons[..], &ys[..]);
            // code.iter().for_each(|instr| eprintln!("{:?}", instr));
            code
        }
        (Some(head), Some(goals)) => {
            let (allocate, neck_cut, cut) = allocate_cuts(&goals[..]);
            let mut visited = HashMap::new();
            let mut id = 0;
            let head = TermIr::from_(&mut visited, &mut id, head);
            let goals: Vec<_> = goals
                .into_iter()
                .map(|goal| TermIr::from_(&mut visited, &mut id, goal))
                .collect();
            // eprintln!("{:?} {:?}", head, goals);
            let code = compile_body(
                Some(head),
                goals,
                &singletons[..],
                &ys[..],
                neck_cut,
                cut,
                allocate,
            );
            // code.iter().for_each(|instr| eprintln!("{:?}", instr));
            code
        }
        // TODO: Handle query elsewhere.
        (None, Some(goals)) => {
            let (allocate, neck_cut, cut) = allocate_cuts(&goals[..]);
            let mut visited = HashMap::new();
            let mut id = 0;
            let goals: Vec<_> = goals
                .into_iter()
                .map(|goal| TermIr::from_(&mut visited, &mut id, goal))
                .collect();
            // eprintln!("{:?}", goals);
            let code = compile_body(
                None,
                goals,
                &singletons[..],
                &ys[..],
                neck_cut,
                cut,
                allocate,
            );
            // code.iter().for_each(|instr| eprintln!("{:?}", instr));
            code
        }
        (None, None) => unreachable!(),
    }
}

fn generate_head_instr<'term, I>(
    iter: I,
    singletons: &[Var],
    ys: &[Var],
) -> Vec<Wir>
where
    I: Iterator<Item = &'term TermIr>,
{
    let mut wcode = Vec::new();
    let mut next = Vec::new();
    let unify_instr = |term: &_, ys: &[_]| -> Wir {
        match term {
            TermIr::Variable(id, name) => {
                let v = match ys.iter().position(|n| n == name) {
                    Some(n) => Ku::Known(Rg::Y(n)),
                    None => Ku::Unknown(*id),
                };
                Wir::Unify(Ar::Variable(v))
            }
            TermIr::Atomic(_, c) => {
                let instr = Instr::from(Unify::Constant(c.clone()));
                Wir::Instr(instr)
            }
            TermIr::Compound(id, ..) => {
                Wir::Unify(Ar::Variable(Ku::Unknown(*id)))
            }
        }
    };
    let unify_void_instr = |singletons: &[Var],
                            wcode: &mut Vec<_>,
                            instr: &mut Option<_>,
                            term: &_|
     -> bool {
        match term {
            TermIr::Variable(_, name) if singletons.contains(&name) => {
                match instr {
                    None => *instr = Some(Unify::Void(1)),
                    Some(Unify::Void(ref mut n)) => *n += 1,
                    Some(_) => unreachable!(),
                }
                return true;
            }
            _ => (),
        };
        match instr {
            Some(_instr) => {
                wcode.push(Wir::Instr(Instr::from(_instr.clone())));
                *instr = None
            }
            None => (),
        }
        false
    };
    for (i, term) in iter.enumerate() {
        match term {
            TermIr::Variable(_, name) if singletons.contains(&name) => (),
            TermIr::Variable(id, name) => {
                let v = match ys.iter().position(|n| n == name) {
                    Some(n) => Ku::Known(Rg::Y(n)),
                    None => Ku::Unknown(*id),
                };
                let a = Ku::Known(Rg::X(i));
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            TermIr::Atomic(_, c) => {
                let instr = Instr::from(Get::Constant(c.clone(), i));
                wcode.push(Wir::Instr(instr));
            }
            TermIr::Compound(_, atom, args) => {
                let instr = if &**atom == "." && args.len() == 2 {
                    Instr::from(Get::List(i))
                } else {
                    let pi = Pi(atom.clone(), args.len());
                    Instr::from(Get::Structure(pi, i))
                };
                wcode.push(Wir::Instr(instr));
                next.extend(args.iter());
                // use Scan to maintain state.
                let mut void = None;
                for term in args.iter() {
                    let is_void = unify_void_instr(
                        singletons, &mut wcode, &mut void, term,
                    );
                    if is_void {
                        continue;
                    }
                    let instr = unify_instr(term, ys);
                    wcode.push(instr);
                }
                match void {
                    Some(instr) => wcode.push(Wir::Instr(Instr::from(instr))),
                    None => (),
                }
            }
        }
    }
    let mut terms = next;
    while !terms.is_empty() {
        let mut next = Vec::new();
        for term in terms.into_iter() {
            match term {
                TermIr::Compound(id, atom, args) => {
                    let instr = if &**atom == "." && args.len() == 2 {
                        Wir::Get(Ha::List, Ku::Unknown(*id))
                    } else {
                        let pi = Pi(atom.clone(), args.len());
                        Wir::Get(Ha::Structure(pi), Ku::Unknown(*id))
                    };
                    wcode.push(instr);
                    next.extend(args.iter());
                    let mut void = None;
                    // use Scan to maintain state.
                    for term in args.iter() {
                        if unify_void_instr(
                            singletons, &mut wcode, &mut void, term,
                        ) {
                            continue;
                        }
                        let instr = unify_instr(term, ys);
                        wcode.push(instr);
                    }
                    match void {
                        Some(instr) => {
                            wcode.push(Wir::Instr(Instr::from(instr)))
                        }
                        None => (),
                    }
                }
                _ => (),
            }
        }
        terms = next;
    }
    wcode
}

fn put_arg_instr<'term, I>(iter: I, singletons: &[Var], ys: &[Var]) -> Vec<Wir>
where
    I: Iterator<Item = &'term TermIr>,
{
    let mut wcode = Vec::new();
    for (i, term) in iter.enumerate() {
        match term {
            TermIr::Variable(_, name) if singletons.contains(&name) => {
                let instr = Instr::from(Put::Variable(Rg::X(i), i));
                wcode.push(Wir::Instr(instr));
            }
            TermIr::Variable(id, name) => {
                let v = match ys.iter().position(|n| n == name) {
                    Some(n) => Ku::Known(Rg::Y(n)),
                    None => Ku::Unknown(*id),
                };
                let a = Ku::Known(Rg::X(i));
                wcode.push(Wir::Put(Ha::Variable(v), a))
            }
            TermIr::Atomic(_, c) => {
                let instr = Instr::from(Put::Constant(c.clone(), i));
                wcode.push(Wir::Instr(instr));
            }
            TermIr::Compound(_, atom, args) => {
                let pi = Pi(atom.clone(), args.len());
                put_instr(args.iter(), &mut wcode, singletons, ys);
                let instr = if pi.pair() == (".", 2) {
                    Instr::from(Put::List(i))
                } else {
                    Instr::from(Put::Structure(pi, i))
                };
                wcode.push(Wir::Instr(instr));
                let mut void = None;
                // use Scan to maintain state.
                for term in args.iter() {
                    let is_void =
                        set_void_instr(singletons, &mut wcode, &mut void, term);
                    if is_void {
                        continue;
                    }
                    let instr = set_instr(term, ys);
                    wcode.push(instr);
                }
                match void {
                    Some(instr) => wcode.push(Wir::Instr(Instr::from(instr))),
                    None => (),
                }
            }
        }
    }
    wcode
}

fn put_instr<'term, I>(
    iter: I,
    wcode: &mut Vec<Wir>,
    singletons: &[Var],
    ys: &[Var],
) where
    I: Iterator<Item = &'term TermIr>,
{
    for term in iter {
        match term {
            TermIr::Compound(id, atom, args) => {
                put_instr(args.iter(), wcode, singletons, ys);
                let instr = if &**atom == "." && args.len() == 2 {
                    Wir::Put(Ha::List, Ku::Unknown(*id))
                } else {
                    let pi = Pi(atom.clone(), args.len());
                    Wir::Put(Ha::Structure(pi), Ku::Unknown(*id))
                };
                wcode.push(instr);
                let mut void = None;
                // use Scan to maintain state.
                for term in args.iter() {
                    if set_void_instr(singletons, wcode, &mut void, term) {
                        continue;
                    }
                    let instr = set_instr(term, ys);
                    wcode.push(instr);
                }
                match void {
                    Some(instr) => wcode.push(Wir::Instr(Instr::from(instr))),
                    None => (),
                }
            }
            _ => (),
        }
    }
}

fn set_void_instr(
    singletons: &[Var],
    wcode: &mut Vec<Wir>,
    void: &mut Option<Set>,
    term: &TermIr,
) -> bool {
    match term {
        TermIr::Variable(_, name) if singletons.contains(&name) => {
            match void {
                None => *void = Some(Set::Void(1)),
                Some(Set::Void(ref mut n)) => *n += 1,
                Some(_) => unreachable!(),
            }
            return true;
        }
        _ => (),
    };
    match void {
        Some(instr) => {
            wcode.push(Wir::Instr(Instr::from(instr.clone())));
            *void = None
        }
        None => (),
    }
    false
}

fn set_instr(term: &TermIr, ys: &[Var]) -> Wir {
    match term {
        TermIr::Variable(id, name) => {
            let v = match ys.iter().position(|n| n == name) {
                Some(n) => Ku::Known(Rg::Y(n)),
                None => Ku::Unknown(*id),
            };
            Wir::Set(Ar::Variable(v))
        }
        TermIr::Atomic(_, c) => {
            let instr = Instr::from(Set::Constant(c.clone()));
            Wir::Instr(instr)
        }
        TermIr::Compound(id, ..) => Wir::Set(Ar::Value(Ku::Unknown(*id))),
    }
}

fn goal_instr<'term, I>(iter: I, singletons: &[Var], ys: &[Var]) -> Vec<Wir>
where
    I: Iterator<Item = &'term TermIr>,
{
    put_arg_instr(iter, singletons, ys)
}

fn nop_instr(code: &mut Vec<Instr>) {
    code.retain(|instr| match instr {
        Instr::Put(instr) => match instr {
            Put::Value(Rg::X(n), i) => n != i,
            _ => true,
        },
        Instr::Get(instr) => match instr {
            Get::Variable(Rg::X(n), i) => n != i,
            _ => true,
        },
        _ => true,
    });
    /*
    code.into_iter()
        .filter(|instr| match instr {
            Instr::Put(instr) => match instr {
                Put::Value(Rg::X(n), i) => n != i,
                _ => true,
            }
            Instr::Get(instr) => match instr {
                Get::Variable(Rg::X(n), i) => n != i,
                _ => true,
            }
            _ => true,
        })
        .collect()
    // */
}

fn local_instr<I>(
    locality: &mut HashMap<Ku, Storage>,
    is_last: bool,
    iter: I,
) -> Vec<Wir>
where
    I: Iterator<Item = Wir>,
{
    iter.map(|instr| match instr {
        Wir::Put(Ha::Variable(r), a) if !locality.contains_key(&r) => match r {
            Ku::Known(v @ Rg::Y(_)) => {
                let i = match a {
                    Ku::Known(Rg::X(i)) => i,
                    _ => unreachable!(),
                };
                let instr = Instr::from(Put::Variable(v, i));
                locality.insert(r.clone(), Storage::Stack);
                Wir::Instr(instr)
            }
            _ => {
                locality.insert(r.clone(), Storage::Heap);
                Wir::Put(Ha::Variable(r), a)
            }
        },
        Wir::Put(
            Ha::Variable(r @ Ku::Known(Rg::Y(n))),
            Ku::Known(Rg::X(i)),
        ) if is_last => match locality.get_mut(&r).unwrap() {
            s @ Storage::Stack => {
                *s = Storage::Heap;
                Wir::Instr(Instr::from(Put::UnsafeValue(n, i)))
            }
            _ => Wir::Instr(Instr::from(Put::Value(Rg::Y(n), i))),
        },
        Wir::Put(Ha::Variable(Ku::Known(v @ Rg::Y(_))), a) => {
            let i = match a {
                Ku::Known(Rg::X(i)) => i,
                _ => unreachable!(),
            };
            let instr = Instr::from(Put::Value(v, i));
            Wir::Instr(instr)
        }
        Wir::Put(Ha::Variable(r), a) => Wir::Put(Ha::Value(r), a),
        instr @ Wir::Put(..) => instr,
        Wir::Get(Ha::Variable(r), a) if !locality.contains_key(&r) => {
            locality.insert(r.clone(), Storage::Stack);
            let i = match a {
                Ku::Known(Rg::X(i)) => i,
                _ => unreachable!(),
            };
            match r {
                Ku::Known(v @ Rg::Y(_)) => {
                    let instr = Instr::from(Get::Variable(v, i));
                    Wir::Instr(instr)
                }
                r => Wir::Get(Ha::Variable(r), a),
            }
        }
        Wir::Get(Ha::Variable(Ku::Known(v @ Rg::Y(_))), a) => {
            let i = match a {
                Ku::Known(Rg::X(i)) => i,
                _ => unreachable!(),
            };
            let instr = Instr::from(Get::Value(v, i));
            Wir::Instr(instr)
        }
        Wir::Get(Ha::Variable(r), a) => Wir::Get(Ha::Value(r), a),
        instr @ Wir::Get(..) => instr,
        Wir::Set(Ar::Variable(r)) if !locality.contains_key(&r) => {
            locality.insert(r.clone(), Storage::Heap);
            match r {
                Ku::Known(v @ Rg::Y(_)) => {
                    let instr = Instr::from(Set::Variable(v));
                    Wir::Instr(instr)
                }
                r => Wir::Set(Ar::Variable(r)),
            }
        }
        Wir::Set(Ar::Variable(r)) => match locality[&r] {
            Storage::Stack => {
                locality.insert(r.clone(), Storage::Heap);
                match r {
                    Ku::Known(v @ Rg::Y(_)) => {
                        let instr = Instr::from(Set::LocalValue(v));
                        Wir::Instr(instr)
                    }
                    r => Wir::Set(Ar::Local(r)),
                }
            }
            Storage::Heap => match r {
                Ku::Known(v @ Rg::Y(_)) => {
                    let instr = Instr::from(Set::Value(v));
                    Wir::Instr(instr)
                }
                r => Wir::Set(Ar::Value(r)),
            },
        },
        Wir::Set(Ar::Value(Ku::Known(v @ Rg::Y(_)))) => {
            Wir::Instr(Instr::from(Set::Value(v)))
        }
        instr @ Wir::Set(Ar::Value(_)) => instr,
        instr @ Wir::Set(Ar::Local(_)) => {
            panic!("Unexpected local: {:?}", instr)
        }
        instr @ Wir::Unify(Ar::Value(_) | Ar::Local(_)) => {
            panic!("Unexpected local: {:?}", instr)
        }
        Wir::Unify(Ar::Variable(r)) if !locality.contains_key(&r) => {
            locality.insert(r.clone(), Storage::Heap);
            match r {
                Ku::Known(v @ Rg::Y(_)) => {
                    let instr = Instr::from(Unify::Variable(v));
                    Wir::Instr(instr)
                }
                r => Wir::Unify(Ar::Variable(r)),
            }
        }
        Wir::Unify(Ar::Variable(r)) => match locality[&r] {
            Storage::Stack => {
                locality.insert(r.clone(), Storage::Heap);
                match r {
                    Ku::Known(v @ Rg::Y(_)) => {
                        let instr = Instr::from(Unify::LocalValue(v));
                        Wir::Instr(instr)
                    }
                    r => Wir::Unify(Ar::Local(r)),
                }
            }
            Storage::Heap => match r {
                Ku::Known(v @ Rg::Y(_)) => {
                    let instr = Instr::from(Unify::Value(v));
                    Wir::Instr(instr)
                }
                r => Wir::Unify(Ar::Value(r)),
            },
        },
        instr @ Wir::Instr(_) => instr,
    })
    .collect()
}

fn generate_fact_instr(
    term: TermIr,
    singletons: &[Var],
    ys: &[Var],
) -> Vec<Instr> {
    let mut code = Vec::new();
    match term {
        TermIr::Variable(..) => unreachable!(),
        TermIr::Atomic(..) => (),
        TermIr::Compound(_, _, args) => {
            let iter =
                generate_head_instr(args.iter(), singletons, ys).into_iter();
            let mut locality = HashMap::new();
            let wcode = local_instr(&mut locality, false, iter);
            let (edges, singletons) = graph(0, &wcode[..]);
            // eprintln!("edges: {:?}", edges);
            let graph = expand_graph(&edges, &singletons);
            // eprintln!("graph: {:?}", graph);
            let labels = label_graph(args.len(), &graph);
            // labels.iter().for_each(|cgraph| eprintln!("cg: {:?}", cgraph));
            // Coloration
            let mut codes: Vec<_> = labels
                .into_iter()
                .map(|label| {
                    // eprintln!("label: {:?}", label);
                    let mut code = label_instr(&wcode[..], label);
                    nop_instr(&mut code);
                    // code.iter().for_each(|instr| eprintln!("{:?}", instr));
                    code
                })
                .collect();
            codes.sort_by_key(|code: &Vec<_>| code.len());
            // eprintln!("smallest code");
            // codes[0].iter().for_each(|instr| eprintln!("{:?}", instr));
            code = codes[0].clone();
        }
    }
    code.push(Instr::from(Control::Proceed));
    code
}

// pub fn compile_query
fn compile_body(
    head: Option<TermIr>,
    body: Vec<TermIr>,
    singletons: &[Var],
    ys: &[Var],
    has_neck_cut: bool,
    has_deep_cut: bool,
    has_allocation: bool,
) -> Vec<Instr> {
    let cut = ys.iter().position(|n| &**n == "!");
    let mut hwcode = Vec::new();
    if has_allocation {
        let instr = Instr::from(Control::Allocate(ys.len()));
        hwcode.push(Wir::Instr(instr));
    }
    if let Some(head) = head {
        match head {
            TermIr::Variable(..) => unreachable!(),
            TermIr::Atomic(..) => (),
            TermIr::Compound(_, _, args) => {
                hwcode.extend(generate_head_instr(args.iter(), singletons, ys));
            }
        }
    }
    let n = if has_neck_cut { 1 } else { 0 };
    let mut wcodes: Vec<_> = body
        .iter()
        .skip(n)
        .map(|goal| match goal {
            TermIr::Variable(..) => unreachable!(),
            TermIr::Atomic(_, Constant::Atom(atom)) if &**atom == "!" => {
                let instr = Instr::from(Cut::Cut(Rg::Y(cut.unwrap())));
                (vec![Wir::Instr(instr)], 0)
            }
            TermIr::Atomic(_, constant) => match constant {
                Constant::Atom(atom) => {
                    let pi = Pi(atom.clone(), 0);
                    let instr = Instr::from(Control::Call(pi));
                    (vec![Wir::Instr(instr)], 0)
                }
                constant @ Constant::Number(_) => {
                    panic!("Unexpected goal: {:?}", constant)
                }
            },
            TermIr::Compound(_, atom, args) => {
                let arity = args.len();
                let mut wcode = goal_instr(args.iter(), singletons, ys);
                let pi = Pi(atom.clone(), arity);
                let instr = Instr::from(Control::Call(pi));
                wcode.push(Wir::Instr(instr));
                (wcode, arity)
            }
        })
        .collect();

    if has_deep_cut {
        let v = Rg::Y(cut.unwrap());
        let instr = Wir::Instr(Instr::from(Cut::GetLevel(v)));
        // wcodes[0].0.insert(0, instr);
        let mut first = vec![instr];
        mem::swap(&mut wcodes[0].0, &mut first);
        wcodes[0].0.extend(first);
    }
    if has_neck_cut {
        let instr = Wir::Instr(Instr::from(Cut::Neck));
        match wcodes.first_mut() {
            Some((wcode, _)) => wcode.insert(0, instr),
            None => wcodes.push((vec![instr], 0)),
        }
    }
    let (ref mut last, _) = wcodes.last_mut().unwrap();
    match last.last_mut().unwrap() {
        Wir::Instr(Instr::Control(ref mut instr)) => {
            match *instr {
                Control::Call(ref pi) => {
                    let pi = pi.clone();
                    *instr = Control::Execute(pi)
                }
                ref instr => panic!("Unexpected instruction: {:?}", instr),
            }
            if has_allocation {
                let instr = last.pop().unwrap();
                last.push(Wir::Instr(Instr::from(Control::Deallocate)));
                last.push(instr);
            }
        }
        Wir::Instr(Instr::Cut(Cut::Cut(_))) => {
            if has_allocation {
                last.push(Wir::Instr(Instr::from(Control::Deallocate)));
            }
            last.push(Wir::Instr(Instr::from(Control::Proceed)));
        }
        Wir::Instr(Instr::Cut(Cut::Neck)) => {
            debug_assert!(!has_allocation);
            last.push(Wir::Instr(Instr::from(Control::Proceed)));
        }
        instr => panic!("Unexpected instruction: {:?}", instr),
    }

    let mut locality = HashMap::new();
    let mut hwcode = local_instr(&mut locality, false, hwcode.into_iter());
    let (last, arity) = wcodes.pop().unwrap();
    let mut wcodes: Vec<_> = wcodes
        .into_iter()
        .map(|(goal, arity)| {
            (local_instr(&mut locality, false, goal.into_iter()), arity)
        })
        .collect();
    wcodes.push((local_instr(&mut locality, true, last.into_iter()), arity));
    mem::swap(&mut wcodes[0].0, &mut hwcode);
    wcodes[0].0.extend(hwcode);
    let codes: Vec<_> = wcodes
        .iter()
        .map(|(wcode, arity)| {
            let (edges, singletons) = graph(*arity, &wcode[..]);
            // eprintln!("edges: {:?}", edges);
            let graph = expand_graph(&edges, &singletons);
            // eprintln!("graph: {:?}", graph);
            // eprintln!("goal: {:?}", wcode);
            // dump_graphviz("/tmp/graph.gv", &graph);
            let labels = label_graph(*arity, &graph);
            // labels.iter().for_each(|cgraph| eprintln!("cg: {:?}", cgraph));
            let mut codes: Vec<_> = labels
                .into_iter()
                .map(|label| {
                    // eprintln!("label: {:?}", label);
                    // eprintln!("goal: {:?}", wcode);
                    // let mut code = label_instr(&wcode[..], label);
                    let mut code = label_instr(&wcode[..], label);
                    nop_instr(&mut code);
                    // code.iter().for_each(|instr| eprintln!("{:?}", instr));
                    code
                })
                .collect();
            codes.sort_by_key(|code: &Vec<_>| code.len());
            codes[0].clone()
        })
        .collect();
    let len = codes.iter().map(|code| code.len()).sum();
    let mut code = Vec::with_capacity(len);
    codes.into_iter().for_each(|_code| code.extend(_code));
    code
}

#[allow(dead_code)]
fn dump_graphviz(path: &str, graph: &HashMap<Ku, HashSet<Ku>>) {
    use std::fs::OpenOptions;
    use std::io::Write;

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .unwrap();
    writeln!(file, "graph G {{").unwrap();
    writeln!(file, "    graph [bgcolor=black];").unwrap();
    writeln!(file, "    node [color=white fontcolor=white];").unwrap();
    writeln!(file, "    edge [color=white];\n").unwrap();
    for (v0, vertices) in graph.iter() {
        writeln!(file, "    \"{:?}\" [label=\"{:?}\"];", v0, v0).unwrap();
        for v1 in vertices.iter() {
            if v0 > v1 {
                continue;
            }
            writeln!(file, "    \"{:?}\" -- \"{:?}\";", v0, v1).unwrap();
        }
    }
    writeln!(file, "}}").unwrap();
}

fn instr_register(instr: &Wir, registers: &mut Vec<Ku>) {
    match *instr {
        Wir::Put(ref ha, ku) => match *ha {
            Ha::Variable(ku0) => registers.extend([ku0, ku]),
            Ha::Value(ku0) => registers.extend([ku0, ku]),
            Ha::Structure(_) | Ha::List => registers.push(ku),
        },
        Wir::Get(ref ha, ku) => match *ha {
            Ha::Variable(ku0) => registers.extend([ku, ku0]),
            Ha::Value(ku0) => registers.extend([ku, ku0]),
            Ha::Structure(_) | Ha::List => registers.push(ku),
        },
        Wir::Set(ar) | Wir::Unify(ar) => match ar {
            Ar::Variable(ku) => registers.push(ku),
            Ar::Value(ku) => registers.push(ku),
            Ar::Local(ku) => registers.push(ku),
        },
        Wir::Instr(ref instr) => match instr {
            Instr::Put(instr) => match *instr {
                Put::Variable(v, i) => {
                    registers.extend([Ku::from(v), Ku::from(Rg::X(i))])
                }
                Put::Value(v, i) => {
                    registers.extend([Ku::from(v), Ku::from(Rg::X(i))])
                }
                Put::Structure(_, i) => registers.push(Ku::from(Rg::X(i))),
                Put::List(i) => registers.push(Ku::from(Rg::X(i))),
                Put::Constant(_, i) => registers.push(Ku::from(Rg::X(i))),
                Put::UnsafeValue(n, i) => {
                    registers.extend([Ku::from(Rg::Y(n)), Ku::from(Rg::X(i))])
                }
            },
            Instr::Get(instr) => match *instr {
                Get::Variable(v, i) => {
                    registers.extend([Ku::from(Rg::X(i)), Ku::from(v)])
                }
                Get::Value(v, i) => {
                    registers.extend([Ku::from(Rg::X(i)), Ku::from(v)])
                }
                Get::Structure(_, i) => registers.push(Ku::from(Rg::X(i))),
                Get::List(i) => registers.push(Ku::from(Rg::X(i))),
                Get::Constant(_, i) => registers.push(Ku::from(Rg::X(i))),
            },
            Instr::Set(instr) => match *instr {
                Set::Variable(v) => registers.push(Ku::from(v)),
                Set::Value(v) => registers.push(Ku::from(v)),
                Set::LocalValue(v) => registers.push(Ku::from(v)),
                _ => (),
            },
            Instr::Unify(instr) => match *instr {
                Unify::Variable(v) => registers.push(Ku::from(v)),
                Unify::Value(v) => registers.push(Ku::from(v)),
                Unify::LocalValue(v) => registers.push(Ku::from(v)),
                _ => (),
            },
            Instr::Cut(instr) => match *instr {
                Cut::GetLevel(v) => registers.push(Ku::from(v)),
                Cut::SetLevel(v) => registers.push(Ku::from(v)),
                Cut::Cut(v) => registers.push(Ku::from(v)),
                _ => (),
            },
            _ => (),
        },
    }
}

fn label_instr(wcode: &[Wir], label: HashMap<Ku, usize>) -> Vec<Instr> {
    wcode
        .iter()
        .cloned()
        .map(|instr| match instr {
            Wir::Put(ha, ku) => {
                let i = match ku {
                    Ku::Known(Rg::X(i)) => i,
                    ku @ Ku::Unknown(_) => label[&ku],
                    _ => unreachable!(),
                };
                match ha {
                    Ha::Variable(ku) => {
                        let rg = match ku {
                            Ku::Known(rg) => rg,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Put::Variable(rg, i))
                    }
                    Ha::Value(ku) => {
                        let rg = match ku {
                            Ku::Known(rg) => rg,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Put::Value(rg, i))
                    }
                    Ha::Structure(pi) => Instr::from(Put::Structure(pi, i)),
                    Ha::List => Instr::from(Put::List(i)),
                }
            }
            Wir::Get(ha, ku) => {
                let i = match ku {
                    Ku::Known(Rg::X(i)) => i,
                    ku @ Ku::Unknown(_) => label[&ku],
                    _ => unreachable!(),
                };
                match ha {
                    Ha::Variable(ku) => {
                        let rg = match ku {
                            Ku::Known(rg) => rg,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Get::Variable(rg, i))
                    }
                    Ha::Value(ku) => {
                        let rg = match ku {
                            Ku::Known(rg) => rg,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Get::Value(rg, i))
                    }
                    Ha::Structure(pi) => Instr::from(Get::Structure(pi, i)),
                    Ha::List => Instr::from(Get::List(i)),
                }
            }
            Wir::Set(ar) => match ar {
                Ar::Variable(ku) => {
                    let rg = match ku {
                        Ku::Known(rg) => rg,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Set::Variable(rg))
                }
                Ar::Value(ku) => {
                    let rg = match ku {
                        Ku::Known(rg) => rg,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Set::Value(rg))
                }
                Ar::Local(ku) => {
                    let rg = match ku {
                        Ku::Known(rg) => rg,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Set::LocalValue(rg))
                }
            },
            Wir::Unify(ar) => match ar {
                Ar::Variable(ku) => {
                    let rg = match ku {
                        Ku::Known(rg) => rg,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Unify::Variable(rg))
                }
                Ar::Value(ku) => {
                    let rg = match ku {
                        Ku::Known(rg) => rg,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Unify::Value(rg))
                }
                Ar::Local(ku) => {
                    let rg = match ku {
                        Ku::Known(rg) => rg,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Unify::LocalValue(rg))
                }
            },
            Wir::Instr(instr) => instr,
        })
        .collect()
}

fn label_graph(
    arity: usize,
    graph: &HashMap<Ku, HashSet<Ku>>,
) -> Vec<HashMap<Ku, usize>> {
    let mut labels = Vec::new();
    let pog = |graph: &HashMap<Ku, HashSet<Ku>>| -> (usize, Vec<Ku>) {
        let mut d = HashMap::new();
        let mut _d = HashMap::new();
        for (vertex, neighbors) in graph.iter() {
            let len = neighbors
                .iter()
                .filter(|ku| match ku {
                    Ku::Known(_) => false,
                    _ => true,
                })
                .count();
            d.entry(len).or_insert_with(Vec::new).push(*vertex);
            _d.insert(*vertex, len);
        }
        d.values_mut().for_each(|vertices| vertices.sort());
        let mut l = Vec::with_capacity(graph.len());
        let mut k = 0;
        for _ in 0..graph.len() {
            let i = d
                .iter()
                .filter(|(_, vertices)| !vertices.is_empty())
                .map(|(&i, _)| i)
                .min()
                .unwrap();
            /*
            let mut i = 0;
            loop {
                match d.get(&i) {
                    Some(vertices) if !vertices.is_empty() => break,
                    Some(_) | None => i += 1,
                }
            }
            // */
            k = cmp::max(k, i);
            /*
            let vertex = {
                let vertices = d.get_mut(&i).unwrap();
                let vertex = *vertices.iter().max().unwrap();
                let j = vertices.iter().position(|v| *v == vertex).unwrap();
                let _ = vertices.swap_remove(j);
                vertex
            };
            // */
            let vertex = d.get_mut(&i).unwrap().pop().unwrap();
            l.push(vertex);
            // l.insert(0, vertex);
            let neighbors = &graph[&vertex];
            neighbors
                .iter()
                .filter(|ku| match ku {
                    Ku::Known(_) => false,
                    _ => true,
                })
                .filter(|vertex| !l.contains(vertex))
                .for_each(|w| {
                    let i = _d[w];
                    *_d.get_mut(w).unwrap() -= 1;
                    d.get_mut(&i).unwrap().retain(|v| v != w);
                    let vertices = d.entry(i - 1).or_insert_with(Vec::new);
                    // match vertices.binary_search(w) {
                    //     Ok(_) => unreachable!(),
                    //     Err(i) => vertices.insert(i, *w),
                    // }
                    let i = vertices.binary_search(w).unwrap_err();
                    vertices.insert(i, *w);
                    // vertices.push(*w);
                    // vertices.sort();
                });
        }
        l.reverse();
        (k, l)
    };
    let (k, ordering) = pog(graph);
    // let msb = |mut n| {
    //     let mut i = 0;
    //     while n != 1 {
    //         n >>= 1;
    //         i += 1;
    //     }
    //     i
    // };
    if (cmp::max(k, 2) as f64).log2() * (graph.len() as f64) <= 20.0 {
        // TODO: Avoid brute force
        // Do some pre-coloring that would minimizes the code size.
        // Brute force.
        for n in 0..6 {
            // Possible with 8.
            _label(n, graph, &mut labels, &mut HashMap::new());
            if !labels.is_empty() && n >= arity {
                break;
            }
        }
    }
    if labels.is_empty() {
        /*
        let mcs = |graph: &HashMap<Ku, HashSet<Ku>>| -> HashMap<usize, Ku> {
            // Page 5 of Register Allocation via Coloring of Chordal Graphs
            let mut lambda: HashMap<_, _> =
                graph.keys().map(|&ku| (ku, 0)).collect();
            let mut vertices: HashSet<_> = graph.keys().cloned().collect();
            let mut sigma = HashMap::new();
            let n = graph.len();
            for i in 0..n {
                let vertex = *vertices
                    .iter()
                    .reduce(|v, u| if lambda[v] >= lambda[u] { v } else { u })
                    .unwrap();
                sigma.insert(i, vertex);
                graph[&vertex]
                    .iter()
                    .filter(|v| vertices.contains(v))
                    .for_each(|v| *lambda.get_mut(v).unwrap() += 1);
                vertices.remove(&vertex);
            }
            sigma
        };

        eprintln!("simplicial elimination ordering: {:?}", mcs(graph));
        let mut sigma: Vec<_> = mcs(graph).into_iter().collect();
        sigma.sort();
        sigma.reverse();
        let vertices: Vec<_> =
            sigma.into_iter().map(|(_, vertex)| vertex).collect();
        eprintln!("ordering: {} {:?} {:?}", k, ordering, vertices);
        // */
        let mut c = HashMap::new();
        for ref vertex in ordering
        // for (vertex, neighbors) in graph.iter()
        {
            let neighbors = &graph[vertex];
            'next: for color in 0.. {
                for _vertex in neighbors.iter() {
                    match *_vertex {
                        Ku::Known(Rg::X(i)) => {
                            if color == i {
                                continue 'next;
                            }
                        }
                        ku => match c.get(&ku).cloned() {
                            Some(_color) => {
                                if color == _color {
                                    continue 'next;
                                }
                            }
                            None => (),
                        },
                    }
                }
                c.insert(*vertex, color);
                break;
            }
        }
        labels.push(c);
    }
    labels
}

fn _label(
    n: usize,
    graph: &HashMap<Ku, HashSet<Ku>>,
    colored: &mut Vec<HashMap<Ku, usize>>,
    cmap: &mut HashMap<Ku, usize>,
) {
    if graph.len() == cmap.len() {
        if colored.iter().all(|g| g != cmap) {
            colored.push(cmap.clone());
        }
        return;
    }
    let mut vertices: Vec<_> =
        graph.keys().filter(|ku| !cmap.contains_key(ku)).collect();
    // let subgraph: HashMap<_, _> = graph.iter().filter(|(ku, _)| !cmap.contains_key(ku)).collect();
    vertices.sort_by_cached_key(|ku| {
        let c = graph[ku]
            .iter()
            .filter(|ku| match ku {
                Ku::Known(_) => true,
                ku => cmap.contains_key(ku),
            })
            .count();
        let n = graph[ku]
            .iter()
            .filter(|ku| match ku {
                Ku::Known(_) => false,
                ku => !cmap.contains_key(ku),
            })
            .count();
        // (-(n as isize) * if c > 0 { 1 } else { 0 }, -(c as isize))
        (-(c as isize), -(n as isize))
        // -((c * n) as isize)
    });
    for ku in vertices
    // for (ku, v) in graph.iter().filter(|(ku, _)| !cmap.contains_key(ku))
    {
        let v = &graph[ku];
        'color: for color in 0..n {
            for ku0 in v.iter() {
                match ku0 {
                    Ku::Known(Rg::X(i)) => {
                        if *i == color {
                            continue 'color;
                        }
                    }
                    ku @ Ku::Unknown(_) => match cmap.get(&ku) {
                        Some(c) => {
                            if *c == color {
                                continue 'color;
                            }
                        }
                        None => (),
                    },
                    ku => panic!("ku: {:?}", ku),
                }
            }
            cmap.insert(*ku, color);
            _label(n, graph, colored, cmap);
            cmap.remove(ku);
        }
        break;
    }
}

fn expand_graph(
    edges: &HashSet<(Ku, Ku)>,
    singletons: &HashSet<Ku>,
) -> HashMap<Ku, HashSet<Ku>> {
    let mut graph = HashMap::new();
    singletons.iter().for_each(|&ku| {
        graph.insert(ku, HashSet::new());
    });
    edges.iter().for_each(|&(ku0, ku1)| {
        for (ku0, ku1) in [(ku0, ku1), (ku1, ku0)] {
            if let Ku::Known(_) = ku0 {
                continue;
            }
            graph.entry(ku0).or_insert_with(HashSet::new).insert(ku1);
        }
    });
    graph
}

fn graph(n: usize, mut code: &[Wir]) -> (HashSet<(Ku, Ku)>, HashSet<Ku>) {
    let mut edges = HashSet::new();
    let mut singletons = HashSet::new();
    let mut visited = HashSet::new();
    let mut arguments = HashSet::new();
    let arg = |instr: &_, n: usize, arguments: &mut HashSet<_>| match instr {
        Instr::Put(instr) => match *instr {
            Put::Variable(_, i)
            | Put::Value(_, i)
            | Put::Structure(_, i)
            | Put::List(i)
            | Put::Constant(_, i)
            | Put::UnsafeValue(_, i)
                if i < n =>
            {
                arguments.insert(i);
            }
            _ => (),
        },
        _ => (),
    };
    let mut buffer = Vec::with_capacity(2);
    let mut hold_rg = None;
    while let Some((instr, _code)) = code.split_first() {
        code = _code;
        let ku = match *instr {
            // Wir::Put(v, Ku::Known(Rg::X(i))) if v != i < n => {
            //     arguments.insert(i);
            // }
            Wir::Instr(ref instr) => {
                arg(instr, n, &mut arguments);
                continue;
            }
            Wir::Put(ref ha, Ku::Known(rg)) => {
                match rg {
                    Rg::X(i) if i < n => hold_rg = Some(i),
                    Rg::Y(_) => unreachable!(),
                    _ => (),
                }
                match *ha {
                    Ha::Variable(ku @ Ku::Unknown(_)) => ku,
                    Ha::Value(ku @ Ku::Unknown(_)) => ku,
                    _ => unreachable!(),
                }
            }
            Wir::Put(ref ha, ku @ Ku::Unknown(_)) => {
                match ha {
                    Ha::Structure(_) | Ha::List => (),
                    _ => unreachable!(),
                }
                ku
            }
            ref instr => {
                buffer.clear();
                instr_register(instr, &mut buffer);
                let mut buf: Vec<_> = buffer
                    .iter()
                    // .filter(|&ku| matches!(ku, Ku::Unknown(_)))
                    .filter(|&ku| match ku {
                        Ku::Unknown(_) => true,
                        Ku::Known(_) => false,
                    })
                    .map(|&ku| ku)
                    .collect();
                assert!(buf.len() == 1);
                buf.pop().unwrap()
            }
        };
        if visited.contains(&ku) {
            match hold_rg {
                Some(i) => {
                    arguments.insert(i);
                    hold_rg = None;
                }
                None => (),
            }
            continue;
        } else {
            visited.insert(ku);
        }
        buffer.clear();
        extract_registers(ku, code, &mut buffer);
        buffer.retain(|&ku| match ku {
            Ku::Known(Rg::Y(_)) => false,
            _ => true,
        });
        buffer.iter().filter(|&&ku0| ku0 != ku).for_each(|&ku0| {
            edges.insert((ku, ku0));
        });
        if buffer.is_empty() {
            singletons.insert(ku);
        }
        code.iter().for_each(|instr| {
            let ku0 = match *instr {
                Wir::Get(_, ku0 @ Ku::Known(_)) => Some(ku0),
                Wir::Instr(ref instr) => match instr {
                    Instr::Get(instr) => match *instr {
                        Get::Variable(_, i)
                        | Get::Value(_, i)
                        | Get::Structure(_, i)
                        | Get::List(i)
                        | Get::Constant(_, i) => Some(Ku::from(Rg::X(i))),
                    },
                    _ => None,
                },
                _ => None,
            };
            match ku0 {
                Some(ku0) => {
                    edges.insert((ku, ku0));
                }
                None => (),
            }
        });
        arguments.iter().for_each(|&i| {
            edges.insert((ku, Ku::from(Rg::X(i))));
        });
        match hold_rg {
            Some(i) => {
                arguments.insert(i);
                hold_rg = None;
            }
            None => (),
        }
    }
    (edges, singletons)
}

fn extract_registers(ku: Ku, mut code: &[Wir], registers: &mut Vec<Ku>) {
    let mut buffer = Vec::with_capacity(2 * code.len());
    while let Some((instr, _code)) = code.split_first() {
        code = _code;
        buffer.clear();
        code.iter()
            .for_each(|instr| instr_register(instr, &mut buffer));
        if !buffer.contains(&ku) {
            break;
        }
        match instr {
            Wir::Put(Ha::Value(ku0), _) if *ku0 == ku => (),
            instr => instr_register(instr, registers),
        }
    }
}
