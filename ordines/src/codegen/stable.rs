/// Compiler 0.
// TODO: Write better optimizer, tools (inspect, study), data structure (graph).
use prolog::{Atom, Constant, Term, Var};

use crate::instructions::{
    Choice, Control, Cut, Get, Indexing, Instr, Put, Rg, Set, Table, Unify,
};
use crate::machine::{Code, Pi};
use crate::predicate::{self, Clause, Predicate};

use std::cmp;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::mem;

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

    fn from_head_body(head: Term, body: Vec<Term>) -> (TermIr, Vec<TermIr>) {
        let mut visited = HashMap::new();
        let mut id = 0;
        let head = TermIr::from_(&mut visited, &mut id, head);
        let body = body
            .into_iter()
            .map(|goal| TermIr::from_(&mut visited, &mut id, goal))
            .collect();
        (head, body)
    }

    // HACK
    fn from_query(body: Vec<Term>) -> Vec<TermIr> {
        let mut visited = HashMap::new();
        let mut id = 0;
        body.into_iter()
            .map(|goal| TermIr::from_(&mut visited, &mut id, goal))
            .collect()
    }

    fn from_(
        visited: &mut HashMap<Var, usize>,
        id: &mut usize,
        term: Term,
    ) -> TermIr {
        let mut stack = Vec::new();
        let mut pdl = vec![term];
        let mut output = Vec::new();
        loop {
            match stack.last() {
                Some(&(_, arity, i)) => {
                    let len = output[i..].len();
                    if len == arity {
                        let (atom, _, _) = stack.pop().unwrap();
                        let args = output.split_off(i);
                        let term = TermIr::Compound(*id, atom, args);
                        *id += 1;
                        output.push(term);
                        continue;
                    } else if len > arity {
                        unreachable!()
                    }
                }
                None => (),
            }
            let term = match pdl.pop() {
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
                    stack.push((atom, args.len(), output.len()));
                    pdl.extend(args.into_iter().rev());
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
    Stack(bool), // Is argument?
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

#[derive(Debug, Clone)]
enum Wir {
    Put(Ha, Ku),
    Get(Ha, Ku),
    Set(Ar),
    Unify(Ar),
    // Control(Ctrl),
    Control(Control),
    Cut(Cut),
}

/// Head Argument.
#[derive(Debug, Clone, PartialEq)]
enum Ha {
    Variable(Ku),
    Unsafe(Rg),
    Value(Ku),
    Structure(Pi),
    List,
    Constant(Constant),
}

/// Argument.
#[derive(Debug, Clone, PartialEq)]
enum Ar {
    Variable(Ku), // Heap. Str/Put
    Value(Ku),    // Heap. Str/Get
    Local(Ku),    // From stack to heap.
    Constant(Constant),
    Void(usize),
}

/// First instantiated index consecutively over clauses.
fn first_instantiated_index(predicate: &Predicate) -> Option<usize> {
    let mut index = None;
    match predicate.first() {
        Some(clause) if clause.args().is_some() => (),
        Some(_) | None => return index,
    }
    let mut map = HashMap::new();
    for clause in predicate.iter() {
        let args = clause.args().unwrap();
        for (i, arg) in args.iter().enumerate() {
            match index {
                Some(index) if i >= index => break,
                Some(_) | None => (),
            }
            let j = map.entry(i).or_insert(0);
            match *arg {
                Term::Variable(..) => *j = 0,
                _ => {
                    *j += 1;
                    if *j < 2 {
                        continue;
                    }
                    map.retain(|&k, _| k < i);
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
        // +1 to skip try_me_else/retry_me_else/trust_me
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
        // +1 to skip try_me_else/retry_me_else/trust_me
        1 + codes[..i].iter().map(|code| code.len()).sum::<usize>()
    };
    let mut code = Code::new();
    let mut acc = tshift + 1; // +1 for switch_on_constant/switch_on_structure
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
                let l = index_code(i) + shift;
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
                    let arity = args.len();
                    if &**atom == "." && arity == 2 {
                        lists.push(i);
                    } else {
                        let pi = Pi(atom.clone(), arity);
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

        // Number of indexing instruction.
        let mut shift2 = 0;
        // Number of choice instruction.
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
        // Size of indexing section.
        let v = 1 + shift2 + size;
        let index_code = |i| -> usize {
            // +1 to skip try_me_else/retry_me_else/trust_me
            1 + codes[..i].iter().map(|code| code.len()).sum::<usize>()
        };

        // eprintln!("cls: {:?} {:?} {:?}", constants, lists, structures);
        // eprintln!("{} {} {}  {} {}", c_size, l_size, s_size, shift2, size);

        let mut code = Code::new();
        let n = index.try_into().unwrap();
        code.push(Instr::from(Indexing::SwitchOnTerm(n, 0, 0, 0, 0)));

        // The order is constant, list, structure.
        let mut _shift2 = 0;
        let mut _size = 0;

        // Constant.
        let c = if c_size > 1 || constants.len() > 1 {
            _shift2 += 1;
            let c = code.len();
            let _shift = shift2 - _shift2 + _size;
            let (_code, table) =
                shifts_code_table(v - c, _shift, &codes[..], constants);
            _size += c_size;
            code.push(Instr::from(Indexing::SwitchOnConstant(index, table)));
            (c, _code)
        } else if constants.len() == 1 {
            let i = constants.into_values().next().unwrap().pop().unwrap();
            (v + index_code(i), Code::new())
        } else {
            (0, Code::new())
        };

        // List.
        let l = if l_size > 1 {
            let l = code.len() + _size;
            let _code = choice_code(&codes[..], lists);
            _size += l_size;
            (l, _code)
        } else if l_size == 1 {
            let i = lists.pop().unwrap();
            (v + index_code(i), Code::new())
        } else {
            (0, Code::new())
        };

        // Structure.
        let s = if s_size > 1 || structures.len() > 1 {
            _shift2 += 1;
            let s = code.len();
            let _shift = shift2 - _shift2 + _size;
            let (_code, table) =
                shifts_code_table(v - s, _shift, &codes[..], structures);
            _size += s_size;
            code.push(Instr::from(Indexing::SwitchOnStructure(index, table)));
            (s, _code)
        } else if structures.len() == 1 {
            let i = structures.into_values().next().unwrap().pop().unwrap();
            (v + index_code(i), Code::new())
        } else {
            (0, Code::new())
        };

        debug_assert!(_size == size);
        debug_assert!(_shift2 == shift2);

        let [c, l, s] = [c, l, s].map(|(l, _code)| {
            code.extend(_code);
            l
        });
        code[0] = Instr::from(Indexing::SwitchOnTerm(n, v, c, l, s));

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
        code
    }
}

pub fn compile_predicates_from_clauses(
    clauses: Vec<Clause>,
) -> Vec<(Pi, Code)> {
    let predicates = predicate::gather_from_clauses(clauses);
    // Predicates can be compiled in parallel.
    predicates.into_iter().map(compile_predicate).collect()
}

pub fn compile_predicate(mut predicate: Predicate) -> (Pi, Code) {
    // let pi = predicate[0].functor();
    // let pi = predicate.functor();
    let atom = predicate[0].name().clone();
    let arity = predicate[0].arity();
    let pi = Pi(atom, arity);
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
    (pi, code)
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
    /*
    let names = HashSet::new();
    term.pre_order_walk_by_ref(|term: Term| {
        match term {
            Term::Variable(v) => {
                let _ = names.insert((*v).clone());
            }
            _ => (),
        }
    });
    let term = term.pre_order_walk(|term: Term| -> Term {
        match term {
            Term::Variable(ref name) if *name == "_" => {
                let mut name = format!("_{}", id);
                while names.contains(&name) {
                    id += 1;
                    name = format!("_{}", id);
                }
                // loop {
                //     name = format!("_{}", id);
                //     if !names.contains(&name) {
                //         break;
                //     }
                //     id += 1;
                // }
                let term = Term::Variable(Var::from(name));
                term
            }
            term => term,
        }
    });
    // */
    let mut old_new = HashMap::new();
    let mut id = 0;
    let mut rename = move |term: Term| -> Term {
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
            Term::Variable(_) => {
                panic!("Unexpected variable as fact: {:?}", term)
            }
            head @ Term::Atomic(Constant::Number(_)) => {
                panic!("Unexpected number as fact: {:?}", head)
            }
            // HACK: For the time being, query is being handled here.
            Term::Compound(atom, mut args)
                if &*atom == "?-" && args.len() == 1 =>
            {
                let mut body = args.pop().unwrap().unfold_by_pi((",", 2));
                body.dedup_by(consecutive_cut);
                let body: Vec<_> = body
                    .into_iter()
                    .map(|term| term.pre_order_walk(&mut rename))
                    .collect();
                let _ = rename;
                (None, Some(body))
            }
            head => {
                let head = head.pre_order_walk(&mut rename);
                let _ = rename;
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
            let _ = rename;
            (Some(head), Some(body))
        }
    };

    // Collect variables and cut.
    let mut head_vs = Vec::new();
    if let Some(ref head) = head {
        head.pre_order_walk_by_ref(&mut |term: &Term| match term {
            Term::Variable(var) => head_vs.push(var.clone()),
            _ => (),
        });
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
                    body_vs.push(Var::from(&**atom))
                }
                _ => {
                    goal.pre_order_walk_by_ref(&mut |term: &Term| match term {
                        Term::Variable(var) => body_vs.push(var.clone()),
                        _ => (),
                    });
                }
            }
            body_vss.push(body_vs);
        }
    }

    let mut vs_num: HashMap<Var, usize> = HashMap::new();
    let (ns, ys) = if !body_vss.is_empty() {
        let mut ys = Vec::new();
        let mut vs0 = head_vs.clone();
        vs0.extend_from_slice(&body_vss[0]);
        let mut yss = vec![&vs0];
        yss.extend(body_vss[1..].iter());
        // yss.reverse();
        // eprintln!("yss: {:?}", yss);
        for (i, vs) in yss.iter().enumerate().rev() {
            vs.iter()
                .rev() // Comment the `rev`
                .for_each(|v| {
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
        let mut visited = HashSet::new();
        let mut ns: Vec<_> = body_vss
            .iter()
            .rev()
            .map(|vs| {
                vs.iter()
                    .filter(|&v| ys.contains(v))
                    .filter(|&v| visited.insert(v))
                    .count()
            })
            // .rev() // Not possible.
            .collect();
        {
            let mut sum = 0;
            for n in ns.iter_mut() {
                let m = *n;
                *n = sum;
                sum += m;
            }
        }
        ns.reverse();
        (Some(ns), ys)
    } else {
        // Head only case.
        head_vs
            .iter()
            .for_each(|v| *vs_num.entry(v.clone()).or_insert(0) += 1);
        (None, Vec::new())
    };
    let singletons: Vec<_> = vs_num
        .iter()
        .filter(|(_, v)| **v == 1)
        .filter(|(k, _)| &***k != "!")
        .map(|(k, _)| k.clone())
        // .filter_map(|(k, v)| if *v == 1 { Some(k.clone()) } else { None })
        .collect();

    // eprintln!("ys: {:?}", ys);
    // eprintln!("ns: {:?}", ns);
    // eprintln!("vs_num: {:?}", vs_num);
    // eprintln!("singletons: {:?}", singletons);

    let allocate_cuts = |goals: &[Term]| -> (bool, bool, bool) {
        let is_cut = |term: &Term| match term {
            Term::Atomic(Constant::Atom(atom)) if &**atom == "!" => true,
            _ => false,
        };
        let has_deep_cut = goals.iter().skip(1).any(|term| is_cut(term));
        let has_neck_cut = is_cut(&goals[0]);
        let allocate =
            has_deep_cut || goals.len() > 1 + if has_neck_cut { 1 } else { 0 };
        (allocate, has_neck_cut, has_deep_cut)
    };
    match (head, body) {
        (Some(head), None) => {
            let head = TermIr::from(head);
            let code = fact_instr(head, &singletons[..], &ys[..]);
            // code.iter().for_each(|instr| eprintln!("{:?}", instr));
            code
        }
        (Some(head), Some(goals)) => {
            let (allocate, neck_cut, cut) = allocate_cuts(&goals[..]);
            let (head, goals) = TermIr::from_head_body(head, goals);
            let ns = if let Some(ref ns) = ns { &ns[..] } else { &[] };
            let code = body_instr(
                Some(head),
                goals,
                &singletons[..],
                &ys[..],
                ns,
                neck_cut,
                cut,
                allocate,
            );
            // code.iter().for_each(|instr| eprintln!("{:?}", instr));
            code
        }
        // HACK: For the time being, query is being handled here.
        (None, Some(goals)) => {
            let (allocate, neck_cut, cut) = allocate_cuts(&goals[..]);
            let goals = TermIr::from_query(goals);
            let code = body_instr(
                None,
                goals,
                &singletons[..],
                &ys[..],
                &ns.unwrap(),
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

fn fact_instr(term: TermIr, singletons: &[Var], ys: &[Var]) -> Vec<Instr> {
    let mut code = Vec::new();
    // Head.
    match term {
        TermIr::Variable(..) => unreachable!(),
        TermIr::Atomic(..) => (),
        TermIr::Compound(_, _, args) => {
            let arity = args.len();
            let iter =
                get_arg_instr(singletons, ys, args.into_iter()).into_iter();
            let mut locality = HashMap::new();
            let wcode = local_instr(&mut locality, &[], iter);
            let (edges, singletons) = graph(0, &wcode[..]);
            let graph = expand_graph(&edges, &singletons);
            let labels = label_graph(arity, &graph);
            // Coloration.
            let mut codes: Vec<_> = labels
                .into_iter()
                .map(|label| {
                    let mut code = label_instr(&wcode[..], label);
                    nop_instr(&mut code);
                    code
                })
                .collect();
            // Smallest code.
            codes.sort_by_key(|code: &Vec<_>| code.len());
            code = codes.swap_remove(0);
        }
    }
    code.push(Instr::from(Control::Proceed));
    code
}

fn body_instr(
    head: Option<TermIr>,
    body: Vec<TermIr>,
    singletons: &[Var],
    ys: &[Var],
    ns: &[usize],
    has_neck_cut: bool,
    has_deep_cut: bool,
    has_allocation: bool,
) -> Vec<Instr> {
    let cut = ys.iter().position(|n| &**n == "!");
    let mut hwcode = Vec::new();
    if has_allocation {
        hwcode.push(Wir::Control(Control::Allocate(ys.len())));
    }
    // Head.
    if let Some(head) = head {
        match head {
            TermIr::Variable(..) => unreachable!(),
            TermIr::Atomic(..) => (),
            TermIr::Compound(_, _, args) => {
                hwcode.extend(get_arg_instr(singletons, ys, args.into_iter()));
            }
        }
    }
    if has_neck_cut {
        hwcode.push(Wir::Cut(Cut::Neck));
    }
    if has_deep_cut {
        let v = Rg::Y(cut.unwrap());
        hwcode.push(Wir::Cut(Cut::GetLevel(v)));
    }
    // Body.
    let n = if has_neck_cut { 1 } else { 0 };
    let mut wcodes: Vec<_> = body
        .into_iter()
        .skip(n)
        .enumerate()
        .map(|(i, goal)| match goal {
            TermIr::Variable(..) => unreachable!(),
            TermIr::Atomic(_, Constant::Atom(atom)) if &*atom == "!" => {
                (vec![Wir::Cut(Cut::Cut(Rg::Y(cut.unwrap())))], 0)
            }
            TermIr::Atomic(id, constant) => match constant {
                Constant::Atom(atom) => {
                    let pi = Pi(atom, 0);
                    (vec![Wir::Control(Control::Call(pi, ns[i]))], 0)
                }
                Constant::Number(_) => {
                    let goal = TermIr::Atomic(id, constant);
                    panic!("Unexpected goal: {:?}", goal)
                }
            },
            TermIr::Compound(_, atom, args) => {
                let arity = args.len();
                let mut wcode = put_arg_instr(singletons, ys, args.into_iter());
                let pi = Pi(atom, arity);
                wcode.push(Wir::Control(Control::Call(pi, ns[i])));
                (wcode, arity)
            }
        })
        .collect();
    match wcodes.first_mut() {
        None => wcodes.push((hwcode, 0)),
        Some(first) => {
            mem::swap(&mut hwcode, &mut first.0);
            first.0.extend(hwcode);
        }
    }

    // Last call optimization.
    let (ref mut last, _) = wcodes.last_mut().unwrap();
    match last.last_mut().unwrap() {
        Wir::Control(ref mut instr) => {
            match *instr {
                Control::Call(ref pi, _) => {
                    let pi = pi.clone();
                    *instr = Control::Execute(pi)
                }
                ref instr => panic!("Unexpected instruction: {:?}", instr),
            }
            if has_allocation {
                let instr = last.pop().unwrap();
                last.push(Wir::Control(Control::Deallocate));
                last.push(instr);
            }
        }
        Wir::Cut(Cut::Cut(_)) => {
            if has_allocation {
                last.push(Wir::Control(Control::Deallocate));
            }
            last.push(Wir::Control(Control::Proceed));
        }
        Wir::Cut(Cut::Neck) => {
            debug_assert!(!has_allocation);
            last.push(Wir::Control(Control::Proceed));
        }
        instr => panic!("Unexpected instruction: {:?}", instr),
    }

    let mut locality = HashMap::new();
    let yss: Vec<_> = wcodes
        .iter()
        .map(|(wcode, _)| {
            let mut buffer = Vec::new();
            wcode
                .iter()
                .for_each(|instr| instr_register(instr, &mut buffer));
            buffer
                .into_iter()
                .filter_map(|r| match r {
                    Ku::Known(Rg::Y(n)) => Some(n),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let codes: Vec<_> = wcodes
        .into_iter()
        .enumerate()
        .map(|(i, (wcode, arity))| {
            let wcode =
                local_instr(&mut locality, &yss[i + 1..], wcode.into_iter());
            (wcode, arity)
        })
        .map(|(wcode, arity)| {
            let (edges, singletons) = graph(arity, &wcode[..]);
            let graph = expand_graph(&edges, &singletons);
            // dump_graphviz("/tmp/graph.gv", &graph);
            let labels = label_graph(arity, &graph);
            // Coloration.
            let mut codes: Vec<_> = labels
                .into_iter()
                .map(|label| {
                    let mut code = label_instr(&wcode[..], label);
                    nop_instr(&mut code);
                    code
                })
                .collect();
            // Smallest code.
            codes.sort_by_key(|code: &Vec<_>| code.len());
            codes.swap_remove(0)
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
    writeln!(file, "strict graph G {{").unwrap();
    writeln!(file, "    graph [bgcolor=black];").unwrap();
    writeln!(file, "    node [color=white fontcolor=white];").unwrap();
    writeln!(file, "    edge [color=white];\n").unwrap();
    for (v0, vertices) in graph.iter() {
        writeln!(file, "    \"{:?}\" [label=\"{:?}\"];", v0, v0).unwrap();
        for v1 in vertices.iter() {
            writeln!(file, "    \"{:?}\" -- \"{:?}\";", v0, v1).unwrap();
        }
    }
    writeln!(file, "}}").unwrap();
}

fn put_arg_instr<I>(singletons: &[Var], ys: &[Var], iter: I) -> Vec<Wir>
where
    I: Iterator<Item = TermIr>,
{
    let mut wcode = Vec::new();
    for (i, term) in iter.enumerate() {
        match term {
            TermIr::Variable(_, ref name) if singletons.contains(name) => {
                let ku = Ku::from(Rg::X(i));
                wcode.push(Wir::Put(Ha::Variable(ku), ku))
            }
            TermIr::Variable(id, ref name) => {
                let ku0 = match ys.iter().position(|n| n == name) {
                    Some(n) => Ku::Known(Rg::Y(n)),
                    None => Ku::Unknown(id),
                };
                wcode.push(Wir::Put(Ha::Variable(ku0), Ku::Known(Rg::X(i))))
            }
            TermIr::Atomic(_, c) => {
                wcode.push(Wir::Put(Ha::Constant(c), Ku::from(Rg::X(i))));
            }
            TermIr::Compound(_, atom, args) => {
                put_instr(singletons, ys, args.iter(), &mut wcode);
                let arity = args.len();
                let ha = if &*atom == "." && arity == 2 {
                    Ha::List
                } else {
                    let pi = Pi(atom, arity);
                    Ha::Structure(pi)
                };
                wcode.push(Wir::Put(ha, Ku::from(Rg::X(i))));
                {
                    let mut void = None;
                    for term in args.iter() {
                        if void_instr(
                            Wir::Set,
                            singletons,
                            &mut wcode,
                            &mut void,
                            term,
                        ) {
                            continue;
                        }
                        wcode.push(set_instr(term, ys));
                    }
                    match void {
                        Some(n) => wcode.push(Wir::Set(Ar::Void(n))),
                        None => (),
                    }
                }
            }
        }
    }
    wcode
}

fn put_instr<'term, I>(
    singletons: &[Var],
    ys: &[Var],
    iter: I,
    wcode: &mut Vec<Wir>,
) where
    I: Iterator<Item = &'term TermIr>,
{
    for term in iter {
        match term {
            TermIr::Compound(id, atom, args) => {
                put_instr(singletons, ys, args.iter(), wcode);
                let arity = args.len();
                let ha = if &**atom == "." && arity == 2 {
                    Ha::List
                } else {
                    let pi = Pi(atom.clone(), arity);
                    Ha::Structure(pi)
                };
                wcode.push(Wir::Put(ha, Ku::Unknown(*id)));
                {
                    let mut void = None;
                    for term in args.iter() {
                        if void_instr(
                            Wir::Set,
                            singletons,
                            wcode,
                            &mut void,
                            term,
                        ) {
                            continue;
                        }
                        wcode.push(set_instr(term, ys));
                    }
                    match void {
                        Some(n) => wcode.push(Wir::Set(Ar::Void(n))),
                        None => (),
                    }
                }
            }
            _ => (),
        }
    }
}

fn get_arg_instr<I>(singletons: &[Var], ys: &[Var], iter: I) -> Vec<Wir>
where
    I: Iterator<Item = TermIr>,
{
    let mut wcode = Vec::new();
    let mut next = Vec::new();
    for (i, term) in iter.enumerate() {
        match term {
            TermIr::Variable(_, ref name) if singletons.contains(name) => (),
            TermIr::Variable(id, ref name) => {
                let ku0 = match ys.iter().position(|n| n == name) {
                    Some(n) => Ku::Known(Rg::Y(n)),
                    None => Ku::Unknown(id),
                };
                wcode.push(Wir::Get(Ha::Variable(ku0), Ku::Known(Rg::X(i))))
            }
            TermIr::Atomic(_, c) => {
                wcode.push(Wir::Get(Ha::Constant(c), Ku::from(Rg::X(i))));
            }
            TermIr::Compound(_, atom, args) => {
                let arity = args.len();
                let ha = if &*atom == "." && arity == 2 {
                    Ha::List
                } else {
                    let pi = Pi(atom, arity);
                    Ha::Structure(pi)
                };
                wcode.push(Wir::Get(ha, Ku::from(Rg::X(i))));
                {
                    let mut void = None;
                    for term in args.iter() {
                        if void_instr(
                            Wir::Unify,
                            singletons,
                            &mut wcode,
                            &mut void,
                            term,
                        ) {
                            continue;
                        }
                        wcode.push(unify_instr(term, ys));
                    }
                    match void {
                        Some(n) => wcode.push(Wir::Unify(Ar::Void(n))),
                        None => (),
                    }
                }
                next.extend(args.into_iter());
            }
        }
    }
    // `get_instr`
    let mut terms = next;
    let mut next = Vec::new();
    while !terms.is_empty() {
        next.clear();
        for term in terms.drain(..) {
            match term {
                TermIr::Compound(id, atom, args) => {
                    let arity = args.len();
                    let ha = if &*atom == "." && arity == 2 {
                        Ha::List
                    } else {
                        let pi = Pi(atom, arity);
                        Ha::Structure(pi)
                    };
                    wcode.push(Wir::Get(ha, Ku::Unknown(id)));
                    {
                        let mut void = None;
                        for term in args.iter() {
                            if void_instr(
                                Wir::Unify,
                                singletons,
                                &mut wcode,
                                &mut void,
                                term,
                            ) {
                                continue;
                            }
                            wcode.push(unify_instr(term, ys));
                        }
                        match void {
                            Some(n) => wcode.push(Wir::Unify(Ar::Void(n))),
                            None => (),
                        }
                    }
                    next.extend(args.into_iter());
                }
                _ => (),
            }
        }
        mem::swap(&mut terms, &mut next);
    }
    wcode
}

fn set_instr(term: &TermIr, ys: &[Var]) -> Wir {
    match term {
        TermIr::Variable(id, name) => {
            let ku = match ys.iter().position(|n| n == name) {
                Some(n) => Ku::Known(Rg::Y(n)),
                None => Ku::Unknown(*id),
            };
            Wir::Set(Ar::Variable(ku))
        }
        TermIr::Atomic(_, c) => Wir::Set(Ar::Constant(c.clone())),
        TermIr::Compound(id, ..) => Wir::Set(Ar::Value(Ku::Unknown(*id))),
    }
}

fn unify_instr(term: &TermIr, ys: &[Var]) -> Wir {
    match term {
        TermIr::Variable(id, name) => {
            let ku = match ys.iter().position(|n| n == name) {
                Some(n) => Ku::Known(Rg::Y(n)),
                None => Ku::Unknown(*id),
            };
            Wir::Unify(Ar::Variable(ku))
        }
        TermIr::Atomic(_, c) => Wir::Unify(Ar::Constant(c.clone())),
        TermIr::Compound(id, ..) => Wir::Unify(Ar::Variable(Ku::Unknown(*id))),
    }
}

// void_pass: independent
fn void_instr<F>(
    f: F,
    singletons: &[Var],
    wcode: &mut Vec<Wir>,
    void: &mut Option<usize>,
    term: &TermIr,
) -> bool
where
    F: Fn(Ar) -> Wir,
{
    match term {
        TermIr::Variable(_, name) if singletons.contains(name) => {
            match void {
                None => *void = Some(1),
                Some(ref mut n) => *n += 1,
            }
            return true;
        }
        _ => (),
    };
    match mem::replace(void, None) {
        Some(n) => wcode.push(f(Ar::Void(n))),
        None => (),
    }
    false
}

// local_pass: all
fn local_instr<I>(
    locality: &mut HashMap<Ku, Storage>,
    yss: &[Vec<usize>],
    iter: I,
) -> Vec<Wir>
where
    I: Iterator<Item = Wir>,
{
    let wcode = iter
        .map(|instr| match instr {
            Wir::Put(Ha::Variable(r), a) if !locality.contains_key(&r) => {
                match r {
                    Ku::Known(Rg::Y(_)) => {
                        locality.insert(r.clone(), Storage::Stack(false));
                        Wir::Put(Ha::Variable(r), a)
                    }
                    _ => {
                        locality.insert(r.clone(), Storage::Heap);
                        Wir::Put(Ha::Variable(r), a)
                    }
                }
            }
            Wir::Put(Ha::Variable(r @ Ku::Known(Rg::Y(n))), a)
                if !yss.iter().any(|ys| ys.contains(&n)) =>
            {
                match locality.get_mut(&r).unwrap() {
                    s @ Storage::Stack(false) => {
                        *s = Storage::Heap;
                        Wir::Put(Ha::Unsafe(Rg::Y(n)), a)
                    }
                    _ => Wir::Put(Ha::Value(r), a),
                }
            }
            Wir::Put(Ha::Variable(r), a) => Wir::Put(Ha::Value(r), a),
            instr @ Wir::Put(..) => instr,
            Wir::Get(Ha::Variable(r), a) if !locality.contains_key(&r) => {
                locality.insert(r.clone(), Storage::Stack(true));
                Wir::Get(Ha::Variable(r), a)
            }
            Wir::Get(Ha::Variable(r), a) => Wir::Get(Ha::Value(r), a),
            instr @ Wir::Get(..) => instr,
            Wir::Set(Ar::Variable(r)) if !locality.contains_key(&r) => {
                locality.insert(r.clone(), Storage::Heap);
                Wir::Set(Ar::Variable(r))
            }
            Wir::Set(Ar::Variable(r)) => match locality[&r] {
                Storage::Stack(_) => {
                    locality.insert(r.clone(), Storage::Heap);
                    Wir::Set(Ar::Local(r))
                }
                Storage::Heap => Wir::Set(Ar::Value(r)),
            },
            instr @ Wir::Set(Ar::Value(_)) => instr,
            instr @ Wir::Set(Ar::Local(_)) => {
                panic!("Unexpected local: {:?}", instr)
            }
            instr @ Wir::Set(Ar::Constant(_) | Ar::Void(_)) => instr,
            instr @ Wir::Unify(Ar::Value(_) | Ar::Local(_)) => {
                panic!("Unexpected local: {:?}", instr)
            }
            Wir::Unify(Ar::Variable(r)) if !locality.contains_key(&r) => {
                locality.insert(r.clone(), Storage::Heap);
                Wir::Unify(Ar::Variable(r))
            }
            Wir::Unify(Ar::Variable(r)) => match locality[&r] {
                Storage::Stack(_) => {
                    locality.insert(r.clone(), Storage::Heap);
                    Wir::Unify(Ar::Local(r))
                }
                Storage::Heap => Wir::Unify(Ar::Value(r)),
            },
            instr @ Wir::Unify(Ar::Constant(_) | Ar::Void(_)) => instr,
            instr @ Wir::Control(_) => instr,
            instr @ Wir::Cut(_) => instr,
        })
        .collect();
    locality.retain(|ku, _| match ku {
        Ku::Known(Rg::Y(_)) => true,
        _ => false,
    });
    wcode
}

fn nop_instr(code: &mut Vec<Instr>) {
    code.retain(|instr| match instr {
        Instr::Put(Put::Value(Rg::X(n), i)) => n != i,
        Instr::Get(Get::Variable(Rg::X(n), i)) => n != i,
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
                        let v = match ku {
                            Ku::Known(v) => v,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Put::Variable(v, i))
                    }
                    Ha::Value(ku) => {
                        let v = match ku {
                            Ku::Known(v) => v,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Put::Value(v, i))
                    }
                    Ha::Unsafe(v) => match v {
                        v @ Rg::X(_) => {
                            let ha = Ha::Unsafe(v);
                            panic!("Unexpected unsafe: {:?}", Wir::Put(ha, ku))
                        }
                        Rg::Y(n) => Instr::from(Put::UnsafeValue(n, i)),
                    },
                    Ha::Structure(pi) => Instr::from(Put::Structure(pi, i)),
                    Ha::List => Instr::from(Put::List(i)),
                    Ha::Constant(c) => Instr::from(Put::Constant(c, i)),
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
                        let v = match ku {
                            Ku::Known(v) => v,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Get::Variable(v, i))
                    }
                    Ha::Value(ku) => {
                        let v = match ku {
                            Ku::Known(v) => v,
                            ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                        };
                        Instr::from(Get::Value(v, i))
                    }
                    ha @ Ha::Unsafe(_) => {
                        panic!("Unexpected unsafe: {:?}", Wir::Get(ha, ku))
                    }
                    Ha::Structure(pi) => Instr::from(Get::Structure(pi, i)),
                    Ha::List => Instr::from(Get::List(i)),
                    Ha::Constant(c) => Instr::from(Get::Constant(c, i)),
                }
            }
            Wir::Set(ar) => match ar {
                Ar::Variable(ku) => {
                    let v = match ku {
                        Ku::Known(v) => v,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Set::Variable(v))
                }
                Ar::Value(ku) => {
                    let v = match ku {
                        Ku::Known(v) => v,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Set::Value(v))
                }
                Ar::Local(ku) => {
                    let v = match ku {
                        Ku::Known(v) => v,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Set::LocalValue(v))
                }
                Ar::Constant(c) => Instr::from(Set::Constant(c)),
                Ar::Void(n) => Instr::from(Set::Void(n)),
            },
            Wir::Unify(ar) => match ar {
                Ar::Variable(ku) => {
                    let v = match ku {
                        Ku::Known(v) => v,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Unify::Variable(v))
                }
                Ar::Value(ku) => {
                    let v = match ku {
                        Ku::Known(v) => v,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Unify::Value(v))
                }
                Ar::Local(ku) => {
                    let v = match ku {
                        Ku::Known(v) => v,
                        ku @ Ku::Unknown(_) => Rg::X(label[&ku]),
                    };
                    Instr::from(Unify::LocalValue(v))
                }
                Ar::Constant(c) => Instr::from(Unify::Constant(c)),
                Ar::Void(n) => Instr::from(Unify::Void(n)),
            },
            Wir::Control(instr) => Instr::from(instr),
            Wir::Cut(instr) => Instr::from(instr),
        })
        .collect()
}

fn label_graph(
    arity: usize,
    graph: &HashMap<Ku, HashSet<Ku>>,
) -> Vec<HashMap<Ku, usize>> {
    // TODO: test chordality and study more.
    let mut labels = Vec::new();
    if graph.is_empty() {
        labels.push(HashMap::new());
        return labels;
    }
    // Source: https://en.wikipedia.org/wiki/Degeneracy_(graph_theory)#Algorithms
    let pog = |graph: &HashMap<Ku, HashSet<Ku>>| -> (usize, Vec<Ku>) {
        let mut d = HashMap::new();
        let mut _d = HashMap::with_capacity(graph.len());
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
            // Take the maximum from sorted list.
            let vertex = d.get_mut(&i).unwrap().pop().unwrap();
            // Reverse at the end.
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
                    let i = vertices.binary_search(w).unwrap_err();
                    vertices.insert(i, *w);
                });
        }
        l.reverse();
        (k, l)
    };
    let (k, ordering) = pog(graph);
    if (cmp::max(k + 1, 2) as f64).log2() * (graph.len() as f64) <= 20.0 {
        let min = if k > 0 { k - 1 } else { 0 };
        let max = cmp::max(arity, k) + 1;
        // TODO: Avoid brute force
        // Do some pre-coloring that would minimizes the code size.
        // Brute force.
        for n in min..max + 1 {
            _label(n, graph, &mut labels, &mut HashMap::new());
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
                let m = vertices.iter().map(|v| lambda[v]).max().unwrap();
                let vertex =
                    *vertices.iter().filter(|&v| lambda[v] == m).max().unwrap();
                    // Possible.
                    // *vertices.iter().filter(|&v| lambda[v] == m).min().unwrap();
                // This version picks a random vertex that has a maximal lambda.
                // let vertex = *vertices
                //     .iter()
                //     .max_by_key(|v| lambda[v])
                //     // .reduce(|v, u| if lambda[v] >= lambda[u] { v } else { u })
                //     .unwrap();
                sigma.insert(i, vertex);
                graph[&vertex]
                    .iter()
                    .filter(|v| vertices.contains(v))
                    .for_each(|v| *lambda.get_mut(v).unwrap() += 1);
                vertices.remove(&vertex);
            }
            sigma
        };

        let seo = mcs(graph);
        let mut sigma: Vec<_> = seo.iter().map(|(&l, &ku)| (l, ku)).collect();
        sigma.sort();
        sigma.reverse();
        let vertices: Vec<_> =
            sigma.into_iter().map(|(_, vertex)| vertex).collect();
        if ordering != vertices {
            eprintln!("graph: {:?}", graph);
            eprintln!("simplicial elimination ordering: {:?}", seo);
            eprintln!("ordering: {} {:?} {:?}", k, ordering, vertices);
        }
        // */
        let mut vertex_color = HashMap::with_capacity(graph.len());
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
                        ku => match vertex_color.get(&ku).cloned() {
                            Some(_color) => {
                                if color == _color {
                                    continue 'next;
                                }
                            }
                            None => (),
                        },
                    }
                }
                vertex_color.insert(*vertex, color);
                break;
            }
        }
        labels.push(vertex_color);
    }
    debug_assert!(!labels.iter().any(|vertex_color| vertex_color.is_empty()));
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
            for &ku0 in v.iter() {
                match ku0 {
                    Ku::Known(Rg::X(i)) => {
                        if i == color {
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
    // TODO: Make it clearer.
    let mut edges = HashSet::new();
    let mut singletons = HashSet::new();
    let mut visited = HashSet::new();
    let mut arguments = HashSet::with_capacity(n);
    let mut buffer = Vec::with_capacity(2);
    let mut hold_rg = None;
    while let Some((instr, _code)) = code.split_first() {
        code = _code;
        let ku = match *instr {
            Wir::Put(ref ha, Ku::Known(rg)) => {
                match *ha {
                    Ha::Variable(Ku::Known(_))
                    | Ha::Value(Ku::Known(_))
                    | Ha::Unsafe(_)
                    | Ha::Structure(_)
                    | Ha::List
                    | Ha::Constant(_) => {
                        match rg {
                            Rg::X(i) if i < n => {
                                arguments.insert(i);
                            }
                            _ => (),
                        }
                        continue;
                    }
                    _ => (),
                }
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
            Wir::Control(_) | Wir::Cut(_) => continue,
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
                if buf.is_empty() {
                    continue;
                }
                assert!(buf.len() == 1);
                buf.pop().unwrap()
            }
        };
        if !visited.insert(ku) {
            match hold_rg {
                Some(i) => {
                    assert!(arguments.insert(i));
                    hold_rg = None;
                }
                None => (),
            }
            continue;
        }
        buffer.clear();
        // Collect all the register between `ku`.
        extract_registers(ku, code, &mut buffer);
        buffer.retain(|&ku0| match ku0 {
            Ku::Known(Rg::Y(_)) => false,
            ku0 => ku0 != ku,
        });
        buffer.iter().for_each(|&ku0| {
            edges.insert((ku, ku0));
        });
        if buffer.is_empty() {
            singletons.insert(ku);
        }
        // Constraint with input register (Get(.., i)).
        code.iter().for_each(|instr| {
            let ku0 = match *instr {
                Wir::Get(_, ku0 @ Ku::Known(_)) => Some(ku0),
                _ => None,
            };
            match ku0 {
                Some(ku0) => {
                    edges.insert((ku, ku0));
                }
                None => (),
            }
        });
        // Constraint with the previous placed argument register.
        arguments.iter().for_each(|&i| {
            edges.insert((ku, Ku::from(Rg::X(i))));
        });
        match hold_rg {
            Some(i) => {
                assert!(arguments.insert(i));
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

fn instr_register(instr: &Wir, registers: &mut Vec<Ku>) {
    match *instr {
        Wir::Put(ref ha, ku) => match *ha {
            Ha::Variable(ku0) => registers.extend([ku0, ku]),
            Ha::Value(ku0) => registers.extend([ku0, ku]),
            Ha::Unsafe(v) => registers.extend([Ku::from(v), ku]),
            Ha::Structure(_) | Ha::List | Ha::Constant(_) => registers.push(ku),
        },
        Wir::Get(ref ha, ku) => match *ha {
            Ha::Variable(ku0) => registers.extend([ku, ku0]),
            Ha::Value(ku0) => registers.extend([ku, ku0]),
            Ha::Unsafe(_) => panic!("Unexpected unsafe: {:?}", instr),
            Ha::Structure(_) | Ha::List | Ha::Constant(_) => registers.push(ku),
        },
        Wir::Set(ref ar) | Wir::Unify(ref ar) => match *ar {
            Ar::Variable(ku) => registers.push(ku),
            Ar::Value(ku) => registers.push(ku),
            Ar::Local(ku) => registers.push(ku),
            Ar::Constant(_) | Ar::Void(_) => (),
        },
        Wir::Control(_) => (),
        Wir::Cut(ref instr) => match *instr {
            Cut::GetLevel(v) => registers.push(Ku::from(v)),
            Cut::SetLevel(v) => registers.push(Ku::from(v)),
            Cut::Cut(v) => registers.push(Ku::from(v)),
            _ => (),
        },
    }
}
