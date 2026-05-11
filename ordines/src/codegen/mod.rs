#![allow(dead_code)]
/// Compiler 0.
// TODO: Write better optimizer, tools (inspect, study), data structure (graph).
use prolog::{Constant, Term, Var};

pub(crate) mod clause;
pub(crate) mod query;

use crate::instructions::{
    Choice, Control, Cut, Get, Indexing, Instr, Put, Rg, Set, Table, Unify,
};
use crate::machine::{Code, Pi};
pub use clause::Clause;
pub use query::Query;

use std::cmp;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::iter;
use std::mem;

// [Allocate], Head, [Neck], [Get], Body, [Deallocate], Proceed

type Id = u32;
type Vertices = HashSet<Id>;
type Graph = HashMap<Id, Vertices>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Storage {
    Reg,
    Heap,
    Stack,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Constraint<T> {
    Put(T),
    Get(T),
}

#[derive(Debug, Clone)]
enum Wir {
    Put(Ha, Id),
    Get(Ha, Id),
    Set(Ar),
    Unify(Ar),
    // Control(Ctrl),
    Control(Control),
    Cut(Cut),
}

/// Head Argument.
#[derive(Debug, Clone, PartialEq)]
enum Ha {
    Variable(Id),
    Unsafe(Id),
    Value(Id),
    Structure(Pi),
    List,
    Constant(Constant),
}

/// Argument.
#[derive(Debug, Clone, PartialEq)]
enum Ar {
    Variable(Id), // Heap. Str/Put
    Value(Id),    // Heap. Str/Get
    Local(Id),    // From reg/stack to heap.
    Constant(Constant),
    Void(usize),
}

type Predicate = Vec<Clause>;

/// First instantiated index consecutively over clauses.
fn first_instantiated_index(predicate: &Predicate) -> Option<usize> {
    let mut index = None;
    match predicate.first() {
        Some(clause) if !clause.args().is_empty() => (),
        Some(_) | None => return index,
    }
    let mut map = HashMap::new();
    for clause in predicate.iter() {
        for (i, term) in clause.args().iter().enumerate() {
            match index {
                Some(index) if i >= index => break,
                Some(_) | None => (),
            }
            let j = map.entry(i).or_insert(0);
            match *term {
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
    let mut variable = true;
    for clause in predicate {
        match clause.args()[index] {
            Term::Variable(..) => {
                sequence.push(vec![clause]);
                variable = true
            }
            _ => {
                if variable {
                    sequence.push(vec![clause]);
                    variable = false
                } else {
                    sequence.last_mut().unwrap().push(clause)
                }
            }
        }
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
            match &clause.args()[index] {
                Term::Variable(..) => unreachable!(),
                Term::Atomic(c) => {
                    constants.entry(c.clone()).or_insert_with(Vec::new).push(i);
                }
                term @ Term::Compound(..) => {
                    let pi = term.indicator().unwrap();
                    if (&**pi.0, pi.1) == (".", 2) {
                        lists.push(i);
                    } else {
                        structures
                            .entry(Pi::from(pi))
                            .or_insert_with(Vec::new)
                            .push(i);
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
        code.extend(codes.into_iter().flat_map(|code| code.into_iter()));
        code
    }
}

pub fn compile_predicates_from_clauses(
    clauses: Vec<Clause>,
) -> Vec<(Pi, Code)> {
    let mut predicates: Vec<(_, Vec<_>)> = Vec::new();
    for clause in clauses {
        let pi = Pi::from(clause.indicator());
        match predicates.last_mut() {
            Some((pi0, clauses)) if *pi0 == pi => clauses.push(clause),
            _ => predicates.push((pi, vec![clause])),
        }
    }
    // Predicates can be compiled in parallel.
    predicates
        .into_iter()
        .map(|(pi, predicate)| (pi, compile_predicate(predicate)))
        .collect()
}

pub fn compile_query(query: Query) -> Code {
    let (head, body) = query.into();
    compile(head, body)
}

fn compile_predicate(mut predicate: Predicate) -> Code {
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

    code
}

pub fn compile_clause(clause: Clause) -> Code {
    let (head, body) = clause.into();
    compile(head, body)
}

fn compile(head: Option<Term>, body: Vec<Term>) -> Code {
    let is_cut = |term: &Term| match term {
        Term::Variable(name) => &**name == "!",
        _ => false,
    };
    let (head, mut body) = {
        let mut names = HashSet::new();
        let mut id = 0;
        let mut all_names = |term: &Term| match term {
            Term::Variable(name) => {
                let _ = names.insert(Var::clone(name));
            }
            _ => (),
        };
        match head {
            Some(ref head) => head.pre_order_walk_by_ref(&mut all_names),
            None => (),
        }
        body.iter()
            .for_each(|goal| goal.pre_order_walk_by_ref(&mut all_names));
        let mut rename = |term: Term| -> Term {
            match term {
                Term::Variable(ref name) if &**name == "_" => loop {
                    let name = format!("_{}", id);
                    if !names.contains(&*name) {
                        let name = Var::from(name);
                        names.insert(Var::clone(&name));
                        return Term::Variable(name);
                    }
                    id += 1;
                },
                term => term,
            }
        };
        let head = match head {
            Some(head) => Some(head.pre_order_walk(&mut rename)),
            None => None,
        };
        let mut body: Vec<_> = body
            .into_iter()
            .map(|goal| goal.pre_order_walk(&mut rename))
            .map(|goal| match goal {
                Term::Atomic(Constant::Atom(name)) if &*name == "!" => {
                    Term::Variable(Var::from(&*name))
                }
                term => term,
            })
            .collect();
        body.dedup_by(|t0, t1| is_cut(t0) && is_cut(t1));
        (head, body)
    };

    // Cut.
    let (body, neck_get) = match body.first() {
        Some(term) if is_cut(term) => {
            body.remove(0);
            let neck = true;
            let get = body.iter().any(is_cut);
            (body, (neck, get))
        }
        _ => {
            let neck = false;
            let get = body.iter().any(is_cut);
            (body, (neck, get))
        }
    };

    let ss = single_variables(&head, &body);
    let (ys0, yss) = permanent_terms(&head, &body);
    let allocation = body.len() > 1;
    let (hcode, codes) = generate(&head, &body, &yss, &ys0, &ss);
    let mut code = Code::new();

    // Allocate.
    if allocation {
        code.push(Instr::from(Control::Allocate(ys0.len())));
    }
    // Head.
    code.extend(hcode.into_iter());
    // Neck.
    if neck_get.0 {
        code.push(Instr::from(Cut::Neck));
    }
    // Get.
    if neck_get.1 {
        let n = ys0.iter().position(|&y| is_cut(y)).unwrap();
        code.push(Instr::from(Cut::Get(Rg::Y(n))));
    }
    // Body.
    code.extend(codes.into_iter().flat_map(|code| code.into_iter()));
    // Last call optimization.
    match code.last() {
        Some(Instr::Control(Control::Call(pi, _))) => {
            let pi = pi.clone();
            code.pop();
            code.push(Instr::from(Control::Execute(pi)))
        }
        _ => code.push(Instr::from(Control::Proceed)),
    }
    // Deallocate.
    if allocation {
        let instr = code.pop().unwrap();
        code.push(Instr::from(Control::Deallocate));
        code.push(instr);
    }
    {
        iter::empty()
            .chain(head.into_iter())
            .chain(body.into_iter())
            .for_each(Term::drop)
    }

    code
}

// TODO: This analysis can and should be done with Wir.
fn single_variables<'term>(
    head: &'term Option<Term>,
    body: &'term [Term],
) -> Vec<&'term Term> {
    let is_cut = |term: &Term| match term {
        Term::Variable(name) => &**name == "!",
        _ => false,
    };
    // Only variables in unvisited structure are collected if false.
    let revisit = false;
    let mut vcs = HashMap::new();
    let mut visited = HashSet::new();
    let mut pdl: Vec<_> = head
        .iter()
        .chain(body.iter())
        .filter_map(|term| term.args())
        .flat_map(|args| args.iter().rev())
        .rev()
        .collect();
    while let Some(term) = pdl.pop() {
        match term {
            term @ Term::Variable(..) => *vcs.entry(term).or_insert(0) += 1,
            Term::Atomic(..) => (),
            term @ Term::Compound(.., args) => {
                if revisit || visited.insert(term) {
                    pdl.extend(args.iter().rev())
                }
            }
        }
    }
    let ss: Vec<_> = vcs
        .iter()
        .filter(|(_, &v)| v <= 1)
        .filter(|(&k, _)| !is_cut(k))
        .map(|(&k, _)| k)
        .collect();

    ss
}

// TODO: This analysis could and should be done with Wir.
fn permanent_terms<'term>(
    head: &'term Option<Term>,
    body: &'term [Term],
) -> (Vec<&'term Term>, Vec<Vec<&'term Term>>) {
    let is_cut = |term: &Term| match term {
        Term::Variable(name) => &**name == "!",
        _ => false,
    };
    let cut = body.iter().find(|&term| is_cut(term));
    // Only variables are collected if true.
    let revisit = false;
    let mut tss = Vec::new();
    let mut visited = HashSet::new();
    let mut pdl: Vec<_> = iter::empty()
        .chain(cut.into_iter())
        .chain(head.iter())
        .collect();
    for term in body.iter() {
        match term {
            term @ Term::Variable(..) => pdl.push(term),
            Term::Atomic(..) => (),
            Term::Compound(.., args) => pdl.extend(args.iter()),
        }
        pdl.reverse();
        let mut ts = Vec::new();
        while let Some(term) = pdl.pop() {
            match term {
                term @ Term::Variable(..) => ts.push(term),
                Term::Atomic(..) => (),
                term @ Term::Compound(.., args) => {
                    if !revisit {
                        ts.push(term);
                    }
                    if revisit || visited.insert(term) {
                        pdl.extend(args.iter().rev())
                    }
                }
            }
        }
        tss.push(ts);
    }
    let mut us0 = Vec::new();
    let mut uss: Vec<Vec<_>> = tss
        .iter()
        .enumerate()
        .rev()
        .map(|(i, ts)| {
            ts.iter()
                .rev()
                .filter(|&t| {
                    !us0.contains(t)
                        && tss[..i].iter().rev().any(|ts| {
                            if ts.contains(t) {
                                us0.push(*t);
                                true
                            } else {
                                false
                            }
                        })
                })
                .cloned()
                .collect()
        })
        .collect();
    uss.reverse();

    (us0, uss)
}

fn generate(
    head: &Option<Term>,
    body: &[Term],
    yss: &[Vec<&Term>],
    ys0: &[&Term],
    ss: &[&Term],
) -> (Vec<Instr>, Vec<Vec<Instr>>) {
    // if head.is_none() && body.is_empty() {
    //     return (Vec::new(), Vec::new());
    // }
    assert!(head.is_some() || !body.is_empty());
    let is_cut = |term: &Term| match term {
        Term::Variable(name) => &**name == "!",
        _ => false,
    };
    let n = ys0.len();
    // let mut registers: Vec<_> = (0..n).map(|i| Some(Rg::Y(i))).collect();
    let mut registers: Vec<_> = (0..n).map(Rg::Y).map(Option::Some).collect();
    let mut tis = HashMap::new();
    let mut locality = HashMap::new();
    let (mut hwcode, hxs) = match head {
        Some(head) => {
            // let (mut wcode, xs) =
            //     head_instr2(&ys0, &mut registers, &mut tis, head);
            let (mut wcode, xs) =
                head_instr(&ys0, &mut registers, &mut tis, head);
            void_optimization(n, &tis, ss, &mut wcode);
            local_pass(n, &tis, &[], &mut locality, &mut wcode);
            (wcode, xs)
        }
        None => (Vec::new(), Vec::new()),
    };
    let mut n0 = ys0.len();
    let mut wcodexs: Vec<_> = body
        .iter()
        .enumerate()
        .map(|(i, goal)| match goal {
            term if is_cut(term) => {
                n0 -= yss[i].len();
                let n = ys0.iter().position(|&t| t == term).unwrap();
                (vec![Wir::Cut(Cut::Cut(Rg::Y(n)))], Vec::new())
            }
            goal => {
                n0 -= yss[i].len();
                let pi = Pi::from(goal.indicator().unwrap());
                let ys = &yss[i];
                // let (mut wcode, xs) =
                //     goal_instr2(&ys0, &mut registers, &mut tis, goal);
                let (mut wcode, xs) =
                    goal_instr(&ys0, &mut registers, &mut tis, goal);
                void_optimization(n, &tis, ss, &mut wcode);
                local_pass(n, &tis, ys, &mut locality, &mut wcode);
                wcode.push(Wir::Control(Control::Call(pi, n0)));
                {
                    let n = Id::try_from(n).unwrap();
                    tis.retain(|_, &mut v| v < n);
                    locality.retain(|&k, _| k < n);
                }
                // (mem::replace(&mut head, None), Some(goal))
                (wcode, xs)
            }
        })
        .collect();
    // TODO: Do "void optimization" here.
    /*
    let n = cmp::max(head.iter().count(), body.iter().count());
    iter::empty()
        .chain(iter::once(Some((hwcode, hxs))))
        .chain(iter::repeat(None))
        .zip(
            iter::empty()
                .chain(wcodexs.into_iter().map(Some))
                .chain(iter::repeat(None)),
        )
        .take(n);
    */
    // TODO: Find an alternative to this:
    let (hcode, codes) = match wcodexs.first_mut() {
        None => {
            let harity = hxs.len();
            // Constraints.
            let hcs = constraints(&registers, n, &hxs, &[], &hwcode);
            // Colors.
            let colorss = colorings(&registers, harity, &hcs);
            let colorss: Vec<HashMap<_, _>> = colorss
                .into_iter()
                .map(|colors| {
                    colors
                        .into_iter()
                        .map(|(v, i)| (v, Rg::X(i)))
                        .chain(registers.iter().enumerate().take(n).map(
                            |(v, y)| (Id::try_from(v).unwrap(), y.unwrap()),
                        ))
                        .collect()
                })
                .collect();
            // Best colors.
            let colors = colorss
                .iter()
                .map(|colors| {
                    let mut hwcode = hwcode.clone();
                    nop_optimization(&registers, colors, &mut hwcode);
                    (colors, hwcode.len())
                })
                .min_by_key(|&(_, len)| len)
                .unwrap()
                .0;
            // Code Generation.
            nop_optimization(&registers, colors, &mut hwcode);
            let hcode = hwcode
                .into_iter()
                .map(|instr| label(colors, instr))
                .collect();
            (hcode, Vec::new())
        }
        Some((wcode, xs)) => {
            let arity = xs.len();
            let hold: Vec<_> = hwcode
                .iter()
                .cloned()
                .chain(wcode.iter().cloned())
                .collect();
            // Constraints.
            let cs = constraints(&registers, n, &hxs, xs, &hold);
            // Colors.
            let colorss = colorings(&registers, arity, &cs);
            let colorss: Vec<HashMap<_, _>> = colorss
                .into_iter()
                .map(|colors| {
                    colors
                        .into_iter()
                        .map(|(v, i)| (v, Rg::X(i)))
                        .chain(registers.iter().enumerate().take(n).map(
                            |(v, y)| (Id::try_from(v).unwrap(), y.unwrap()),
                        ))
                        .collect()
                })
                .collect();
            // Best colors.
            let colors = colorss
                .iter()
                .map(|colors| {
                    let mut hold = hold.clone();
                    nop_optimization(&registers, colors, &mut hold);
                    (colors, hold.len())
                })
                .min_by_key(|&(_, len)| len)
                .unwrap()
                .0;
            // Code Generation.
            nop_optimization(&registers, colors, &mut hwcode);
            let hcode = hwcode
                .iter()
                .cloned()
                .map(|instr| label(colors, instr))
                .collect();
            let mut hold = hwcode.clone();
            hold.extend(wcode.iter().cloned());
            nop_optimization(&registers, colors, &mut hold);
            let hold: Vec<_> = hold.into_iter().skip(hwcode.len()).collect();
            let code = hold
                .iter()
                .cloned()
                .map(|instr| label(colors, instr))
                .collect();
            let mut codes = vec![code];
            codes.extend(wcodexs.into_iter().skip(1).map(|(mut wcode, xs)| {
                let arity = xs.len();
                // Constraints.
                let cs = constraints(&registers, n, &[], &xs, &wcode);
                // Colors.
                let colorss = colorings(&registers, arity, &cs);
                let colorss: Vec<HashMap<_, _>> = colorss
                    .into_iter()
                    .map(|colors| {
                        colors
                            .into_iter()
                            .map(|(v, i)| (v, Rg::X(i)))
                            .chain(registers.iter().enumerate().take(n).map(
                                |(v, y)| (Id::try_from(v).unwrap(), y.unwrap()),
                            ))
                            .collect()
                    })
                    .collect();
                // Best colors.
                let colors = colorss
                    .iter()
                    .map(|colors| {
                        let mut wcode = wcode.clone();
                        nop_optimization(&registers, colors, &mut wcode);
                        (colors, wcode.len())
                    })
                    .min_by_key(|&(_, len)| len)
                    .unwrap()
                    .0;
                // Code Generation.
                nop_optimization(&registers, colors, &mut wcode);
                wcode
                    .into_iter()
                    .map(|instr| label(&colors, instr))
                    .collect()
            }));
            (hcode, codes)
        }
    };

    (hcode, codes)
}

fn goal_instr2<'term>(
    ys0: &[&Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term Term, Id>,
    term: &'term Term,
) -> (Vec<Wir>, Vec<Id>) {
    fn put_arg<'term>(
        ys0: &[&Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term Term, Id>,
        (term, a): (&'term Term, Id),
        wcode: &mut Vec<Wir>,
    ) {
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Put(Ha::Variable(v), a))
            }
            term @ Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                wcode.push(Wir::Put(Ha::Variable(v), a));
                tis.insert(term, v);
            }
            Term::Atomic(c) => wcode.push(Wir::Put(Ha::Constant(c.clone()), a)),
            term @ Term::Compound(.., ref args) => {
                let pi = term.indicator().unwrap();
                let instr = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Put(Ha::List, a)
                } else {
                    Wir::Put(Ha::Structure(Pi::from(pi)), a)
                };
                wcode.push(instr);
                wcode.extend(
                    args.iter()
                        .map(|term| set_instr(ys0, registers, tis, term)),
                );
                tis.insert(term, a); // no hash-consing.

                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        wcode.push(Wir::Get(Ha::Variable(y), a));
                        tis.insert(term, y);
                    }
                }
                // */
            }
        }
    }
    fn put_str<'term>(
        ys0: &[&Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term Term, Id>,
        term: &'term Term,
        wcode: &mut Vec<Wir>,
    ) {
        match term {
            term if tis.contains_key(&term) => (),
            Term::Variable(..) | Term::Atomic(..) => (),
            term @ Term::Compound(.., args) => {
                let x = Id::try_from(registers.len()).unwrap();
                registers.push(None);
                let pi = term.indicator().unwrap();
                let instr = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Put(Ha::List, x)
                } else {
                    Wir::Put(Ha::Structure(Pi::from(pi)), x)
                };
                wcode.push(instr);
                wcode.extend(
                    args.iter()
                        .map(|term| set_instr(ys0, registers, tis, term)),
                );
                tis.insert(term, x); // no hash-consing.

                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        wcode.push(Wir::Get(Ha::Variable(y), x));
                        tis.insert(term, y);
                    }
                }
                // */
            }
        }
    }
    let arity = term.arity().unwrap();
    // Collect.
    let mut terms: Vec<_> = term.args().unwrap().iter().collect();
    {
        let keep = |term: &Term| -> bool {
            match term.indicator() {
                Some((_, arity)) => arity > 0,
                None => false,
            }
        };
        let mut i = 0;
        while i < terms.len() {
            match terms[i].args() {
                Some(args) => {
                    terms.extend(args.iter().filter(|&term| keep(term)))
                }
                None => (),
            }
            i += 1;
        }
    }
    // Instructions.
    let mut wcode = Vec::new();
    let mut xs = Vec::with_capacity(arity);
    for (i, term) in terms.into_iter().enumerate().rev() {
        if i < arity {
            let a = Id::try_from(registers.len()).unwrap();
            registers.push(Some(Rg::X(i)));
            xs.push(a);
            put_arg(ys0, registers, tis, (term, a), &mut wcode);
        } else {
            put_str(ys0, registers, tis, term, &mut wcode);
        }
    }

    (wcode, xs)
}

fn head_instr2<'term>(
    ys0: &[&Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term Term, Id>,
    term: &'term Term,
) -> (Vec<Wir>, Vec<Id>) {
    fn get_arg<'term>(
        ys0: &[&Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term Term, Id>,
        visited: &mut HashSet<&'term Term>,
        (term, a): (&'term Term, Id),
        wcode: &mut Vec<Wir>,
    ) {
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            term @ Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            Term::Atomic(c) => wcode.push(Wir::Get(Ha::Constant(c.clone()), a)),
            term @ Term::Compound(.., ref args) => {
                visited.insert(term);
                //* hash-consing.
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a));
                // */
                // tis.insert(term, a); // no hash-consing.
                let pi = term.indicator().unwrap();
                let instr = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Get(Ha::List, a)
                } else {
                    Wir::Get(Ha::Structure(Pi::from(pi)), a)
                };
                wcode.push(instr);
                wcode.extend(
                    args.iter()
                        .map(|term| unify_instr(ys0, registers, tis, term)),
                );
            }
        }
    }
    fn get_str<'term>(
        ys0: &[&Term],
        registers: &mut Vec<Option<Rg>>,
        tis: &mut HashMap<&'term Term, Id>,
        visited: &mut HashSet<&'term Term>,
        term: &'term Term,
        wcode: &mut Vec<Wir>,
    ) {
        match term {
            Term::Variable(..) | Term::Atomic(..) => (),
            term @ Term::Compound(..) if !visited.insert(term) => (),
            term @ Term::Compound(.., ref args) => {
                let x = *tis.get(&term).unwrap();
                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        tis.insert(term, y);
                        wcode.push(Wir::Get(Ha::Variable(y), x))
                    }
                }
                // */
                let pi = term.indicator().unwrap();
                let instr = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Get(Ha::List, x)
                } else {
                    Wir::Get(Ha::Structure(Pi::from(pi)), x)
                };
                wcode.push(instr);
                wcode.extend(
                    args.iter()
                        .map(|term| unify_instr(ys0, registers, tis, term)),
                );
            }
        }
    }
    // Collect.
    let mut terms: Vec<_> = term.args().unwrap().iter().collect();
    {
        let keep = |term: &Term| -> bool {
            match term.indicator() {
                Some((_, arity)) => arity > 0,
                None => false,
            }
        };
        let mut i = 0;
        while i < terms.len() {
            match terms[i].args() {
                Some(args) => {
                    terms.extend(args.iter().filter(|&term| keep(term)))
                }
                None => (),
            }
            i += 1;
        }
    }
    // Instructions.
    let mut wcode = Vec::new();
    let arity = term.arity().unwrap();
    let mut xs = Vec::with_capacity(arity);
    let mut visited = HashSet::new();
    for (i, term) in terms.into_iter().enumerate() {
        if i < arity {
            let a = Id::try_from(registers.len()).unwrap();
            registers.push(Some(Rg::X(i)));
            xs.push(a);
            get_arg(ys0, registers, tis, &mut visited, (term, a), &mut wcode);
        } else {
            get_str(ys0, registers, tis, &mut visited, term, &mut wcode);
        }
    }

    (wcode, xs)
}

fn goal_instr<'term>(
    ys0: &[&Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term Term, Id>,
    term: &'term Term,
) -> (Vec<Wir>, Vec<Id>) {
    let arity = term.arity().unwrap();
    let mut wcode = Vec::new();
    let mut xs = Vec::with_capacity(arity);
    let mut terms = Vec::new();
    for (i, term) in term.args().unwrap().iter().enumerate() {
        let a = Id::try_from(registers.len()).unwrap();
        registers.push(Some(Rg::X(i)));
        xs.push(a);
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Put(Ha::Variable(v), a))
            }
            term @ Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                wcode.push(Wir::Put(Ha::Variable(v), a));
                tis.insert(term, v);
            }
            Term::Atomic(c) => wcode.push(Wir::Put(Ha::Constant(c.clone()), a)),
            term @ Term::Compound(.., ref args) => {
                {
                    let mut pdl: Vec<_> = args.iter().collect();
                    while let Some(term) = pdl.pop() {
                        match term {
                            Term::Variable(..) | Term::Atomic(..) => (),
                            term @ Term::Compound(.., args) => {
                                if tis.contains_key(&term) {
                                    continue;
                                }
                                pdl.extend(args.iter());
                                terms.push(term)
                            }
                        }
                    }
                    for term in terms.drain(..).rev() {
                        if !match term {
                            Term::Variable(..) | Term::Atomic(..) => false,
                            term @ Term::Compound(..) => {
                                !tis.contains_key(&term)
                            }
                        } {
                            continue;
                        }
                        let x = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        let pi = term.indicator().unwrap();
                        let instr = if (&**pi.0, pi.1) == (".", 2) {
                            Wir::Put(Ha::List, x)
                        } else {
                            Wir::Put(Ha::Structure(Pi::from(pi)), x)
                        };
                        wcode.push(instr);
                        wcode.extend(
                            term.args().unwrap().iter().map(|term| {
                                set_instr(ys0, registers, tis, term)
                            }),
                        );
                        tis.insert(term, x); // no hash-consing.

                        //* hash-consing.
                        match ys0.iter().position(|&t| t == term) {
                            None => (),
                            Some(y) => {
                                let y = Id::try_from(y).unwrap();
                                wcode.push(Wir::Get(Ha::Variable(y), x));
                                tis.insert(term, y);
                            }
                        }
                        // */
                    }
                }
                let pi = term.indicator().unwrap();
                let instr = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Put(Ha::List, a)
                } else {
                    Wir::Put(Ha::Structure(Pi::from(pi)), a)
                };
                wcode.push(instr);
                wcode.extend(
                    args.iter()
                        .map(|term| set_instr(ys0, registers, tis, term)),
                );
                tis.insert(term, a); // no hash-consing.

                //* hash-consing.
                match ys0.iter().position(|&t| t == term) {
                    None => (),
                    Some(y) => {
                        let y = Id::try_from(y).unwrap();
                        wcode.push(Wir::Get(Ha::Variable(y), a));
                        tis.insert(term, y);
                    }
                }
                // */
            }
        }
    }

    (wcode, xs)
}

fn set_instr<'term>(
    ys0: &[&Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term Term, Id>,
    term: &'term Term,
) -> Wir {
    match term {
        term if tis.contains_key(&term) => {
            let v = *tis.get(&term).unwrap();
            Wir::Set(Ar::Variable(v))
        }
        term @ Term::Variable(..) => {
            let v = match ys0.iter().position(|&t| t == term) {
                Some(y) => Id::try_from(y).unwrap(),
                None => {
                    let v = Id::try_from(registers.len()).unwrap();
                    registers.push(None);
                    v
                }
            };
            tis.insert(term, v);
            Wir::Set(Ar::Variable(v))
        }
        Term::Atomic(c) => Wir::Set(Ar::Constant(c.clone())),
        Term::Compound(..) => unreachable!(),
    }
}

fn head_instr<'term>(
    ys0: &[&Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term Term, Id>,
    term: &'term Term,
) -> (Vec<Wir>, Vec<Id>) {
    let arity = term.arity().unwrap();
    let mut wcode = Vec::new();
    let mut xs = Vec::with_capacity(arity);
    let mut visited = HashSet::new();
    let mut terms = Vec::new();
    for (i, term) in term.args().unwrap().iter().enumerate() {
        let a = Id::try_from(registers.len()).unwrap();
        registers.push(Some(Rg::X(i)));
        xs.push(a);
        match term {
            term if tis.contains_key(&term) => {
                let v = *tis.get(&term).unwrap();
                wcode.push(Wir::Get(Ha::Variable(v), a))
            }
            term @ Term::Variable(..) => {
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a));
            }
            Term::Atomic(c) => wcode.push(Wir::Get(Ha::Constant(c.clone()), a)),
            term @ Term::Compound(.., ref args) => {
                visited.insert(term);
                //* hash-consing.
                let v = match ys0.iter().position(|&t| t == term) {
                    Some(y) => Id::try_from(y).unwrap(),
                    None => {
                        let v = Id::try_from(registers.len()).unwrap();
                        registers.push(None);
                        v
                    }
                };
                tis.insert(term, v);
                wcode.push(Wir::Get(Ha::Variable(v), a));
                // */
                // tis.insert(term, a); // no hash-consing.
                let pi = term.indicator().unwrap();
                let instr = if (&**pi.0, pi.1) == (".", 2) {
                    Wir::Get(Ha::List, a)
                } else {
                    Wir::Get(Ha::Structure(Pi::from(pi)), a)
                };
                wcode.push(instr);
                wcode.extend(
                    args.iter()
                        .map(|term| unify_instr(ys0, registers, tis, term)),
                );
                {
                    let mut pdl: Vec<_> = args.iter().rev().collect();
                    while let Some(term) = pdl.pop() {
                        match term {
                            Term::Variable(..) | Term::Atomic(..) => (),
                            term @ Term::Compound(.., args) => {
                                // Doesn't make sense, work.
                                // if tis.contains_key(&term) {
                                //     continue
                                // }
                                pdl.extend(args.iter().rev());
                                terms.push(term)
                            }
                        }
                    }
                    for term in terms.drain(..) {
                        if !match term {
                            Term::Variable(..) | Term::Atomic(..) => false,
                            term @ Term::Compound(..) => visited.insert(term),
                        } {
                            continue;
                        }
                        let x = *tis.get(&term).unwrap();
                        //* hash-consing.
                        match ys0.iter().position(|&t| t == term) {
                            None => (),
                            Some(y) => {
                                let y = Id::try_from(y).unwrap();
                                tis.insert(term, y);
                                wcode.push(Wir::Get(Ha::Variable(y), x))
                            }
                        }
                        // */
                        let pi = term.indicator().unwrap();
                        let instr = if (&**pi.0, pi.1) == (".", 2) {
                            Wir::Get(Ha::List, x)
                        } else {
                            Wir::Get(Ha::Structure(Pi::from(pi)), x)
                        };
                        wcode.push(instr);
                        wcode.extend(term.args().unwrap().iter().map(|term| {
                            unify_instr(ys0, registers, tis, term)
                        }));
                    }
                }
            }
        }
    }

    (wcode, xs)
}

fn unify_instr<'term>(
    ys0: &[&Term],
    registers: &mut Vec<Option<Rg>>,
    tis: &mut HashMap<&'term Term, Id>,
    term: &'term Term,
) -> Wir {
    match term {
        term if tis.contains_key(&term) => {
            let v = *tis.get(&term).unwrap();
            Wir::Unify(Ar::Variable(v))
        }
        term @ Term::Variable(..) => {
            let v = match ys0.iter().position(|&t| t == term) {
                Some(y) => Id::try_from(y).unwrap(),
                None => {
                    let v = Id::try_from(registers.len()).unwrap();
                    registers.push(None);
                    v
                }
            };
            tis.insert(term, v);
            Wir::Unify(Ar::Variable(v))
        }
        Term::Atomic(c) => Wir::Unify(Ar::Constant(c.clone())),
        term @ Term::Compound(..) => {
            let x = Id::try_from(registers.len()).unwrap();
            registers.push(None);
            tis.insert(term, x);
            Wir::Unify(Ar::Variable(x))
        }
    }
}

fn void_optimization(
    n: usize,
    tis: &HashMap<&Term, Id>,
    ss: &[&Term],
    wcode: &mut Vec<Wir>,
) {
    let n = Id::try_from(n).unwrap();
    let ss: HashSet<_> = tis
        .iter()
        .filter(|(&term, &v)| v >= n && ss.contains(&term))
        .map(|(_, &x)| x)
        .collect();
    let mut previous = None;
    let mut iter = mem::replace(wcode, Vec::new()).into_iter();
    loop {
        match match (previous, iter.next()) {
            (None, None) => break,
            (instr, Some(Wir::Put(Ha::Variable(v), a))) if ss.contains(&v) => {
                (instr, Some(Wir::Put(Ha::Variable(a), a)))
            }
            (instr, Some(Wir::Get(Ha::Variable(v), _))) if ss.contains(&v) => {
                (instr, None)
            }
            (Some(Wir::Set(Ar::Void(n))), Some(Wir::Set(Ar::Variable(v))))
                if ss.contains(&v) =>
            {
                (None, Some(Wir::Set(Ar::Void(n + 1))))
            }
            (instr, Some(Wir::Set(Ar::Variable(v)))) if ss.contains(&v) => {
                (instr, Some(Wir::Set(Ar::Void(1))))
            }
            (
                Some(Wir::Unify(Ar::Void(n))),
                Some(Wir::Unify(Ar::Variable(v))),
            ) if ss.contains(&v) => (None, Some(Wir::Unify(Ar::Void(n + 1)))),
            (instr, Some(Wir::Unify(Ar::Variable(v)))) if ss.contains(&v) => {
                (instr, Some(Wir::Unify(Ar::Void(1))))
            }
            s => s,
        } {
            (instr, next) => {
                previous = next;
                match instr {
                    Some(instr) => wcode.push(instr),
                    None => (),
                }
            }
        }
    }
}

fn local_pass(
    n: usize,
    tis: &HashMap<&Term, Id>,
    ys: &[&Term],
    locality: &mut HashMap<Id, Storage>,
    wcode: &mut Vec<Wir>,
) {
    let n = Id::try_from(n).unwrap();
    let ys: HashSet<_> = tis
        .iter()
        .filter_map(|(k, v)| match k {
            term if ys.contains(&term) => Some(*v),
            _ => None,
        })
        .collect();
    wcode.iter_mut().for_each(|instr| {
        *instr = match *instr {
            Wir::Put(Ha::Variable(v), _) if !locality.contains_key(&v) => {
                if v < n {
                    locality.insert(v, Storage::Stack);
                } else {
                    locality.insert(v, Storage::Heap);
                }
                return;
            }
            Wir::Put(Ha::Variable(v), a) => {
                if v < n && ys.contains(&v) && locality[&v] == Storage::Stack {
                    // locality.insert(v, Storage::Heap);
                    Wir::Put(Ha::Unsafe(v), a)
                } else {
                    Wir::Put(Ha::Value(v), a)
                }
            }
            Wir::Put(Ha::Structure(_) | Ha::List, x) => {
                locality.insert(x, Storage::Heap);
                return;
            }
            Wir::Put(Ha::Value(_) | Ha::Unsafe(_), _) => unreachable!(),
            Wir::Get(Ha::Variable(v), _) if !locality.contains_key(&v) => {
                locality.insert(v, Storage::Reg);
                return;
            }
            Wir::Get(Ha::Variable(v), a) => Wir::Get(Ha::Value(v), a),
            Wir::Get(Ha::Structure(_) | Ha::List, x) => {
                locality.insert(x, Storage::Heap);
                return;
            }
            Wir::Get(Ha::Value(_) | Ha::Unsafe(_), _) => unreachable!(),
            Wir::Set(Ar::Variable(v)) if !locality.contains_key(&v) => {
                locality.insert(v, Storage::Heap);
                return;
            }
            Wir::Set(Ar::Variable(v)) => match locality[&v] {
                Storage::Heap => Wir::Set(Ar::Value(v)),
                _ => {
                    // locality.insert(v, Storage::Heap);
                    Wir::Set(Ar::Local(v))
                }
            },
            Wir::Set(Ar::Value(_) | Ar::Local(_)) => unreachable!(),
            Wir::Unify(Ar::Variable(v)) if !locality.contains_key(&v) => {
                locality.insert(v, Storage::Heap);
                return;
            }
            Wir::Unify(Ar::Variable(v)) => match locality[&v] {
                Storage::Heap => Wir::Unify(Ar::Value(v)),
                _ => {
                    // locality.insert(v, Storage::Heap);
                    Wir::Unify(Ar::Local(v))
                }
            },
            Wir::Unify(Ar::Value(_) | Ar::Local(_)) => unreachable!(),
            _ => return,
        }
    });
}

fn constraints(
    registers: &[Option<Rg>],
    n: usize,
    has: &[Id],
    gas: &[Id],
    wcode: &[Wir],
) -> Graph {
    use std::convert::identity as id;

    let n = Id::try_from(n).unwrap();
    let p = |c| match c {
        Constraint::Put(v) if v >= n => Some(v),
        _ => None,
    };
    let g = |c| match c {
        Constraint::Get(v) if v >= n => Some(v),
        _ => None,
    };
    let mut graph = Graph::new();
    let cs0: Vec<_> = iter::empty()
        .chain(has.iter().rev().map(|&v| [None, Some(Constraint::Put(v))]))
        .chain(wcode.iter().map(|instr| constraint(registers, instr)))
        .chain(gas.iter().rev().map(|&v| [Some(Constraint::Get(v)), None]))
        .collect();
    let mut cs0 = &cs0[..];
    while let Some((c, cs)) = cs0.split_first() {
        for x in (*c).into_iter().filter_map(id).filter_map(p) {
            let vertices = graph.entry(x).or_insert_with(Vertices::new);
            let mut last = None;
            for (i, &c) in cs.iter().enumerate() {
                if c.into_iter().filter_map(id).filter_map(g).any(|v| v == x) {
                    last = Some(i);
                    continue;
                }
                if c.into_iter().filter_map(id).filter_map(p).any(|v| v == x) {
                    break;
                }
            }
            let i = match last {
                Some(i) => i,
                None => continue,
            };
            vertices.extend(
                cs[..i]
                    .iter()
                    // .flat_map(|&c| c.into_iter().filter_map(id))
                    .flat_map(|&c| {
                        if c.into_iter()
                            .filter_map(id)
                            .filter_map(g)
                            .any(|v| v == x)
                        {
                            [None, None].into_iter().filter_map(id)
                        } else {
                            c.into_iter().filter_map(id)
                        }
                    })
                    .filter_map(p)
                    .filter(|&v| v != x),
            );
        }
        cs0 = cs;
    }
    // Make it an undirected graph.
    let mut edges = HashSet::new();
    loop {
        edges.extend(
            graph
                .iter()
                .flat_map(|(v0, vs)| vs.iter().map(|v| (*v, *v0))),
        );
        if edges.iter().all(|&(v0, v)| edges.contains(&(v, v0))) {
            break;
        }
        edges.drain().for_each(|(v0, v)| {
            graph.entry(v0).or_insert_with(Vertices::new).insert(v);
        });
    }

    graph
}

fn constraint(
    registers: &[Option<Rg>],
    instr: &Wir,
) -> [Option<Constraint<Id>>; 2] {
    // Copy the value of `v` in `a`.
    // Put the value of `v` in `a`.
    // -> Constraint::Get(v), Constraint::Put(a)
    // Unify the value of `a` with `v`.
    // Get the value of `a` in `v`.
    // -> Constraint::Get(a), Constraint::Put(v)
    // Read, Write.
    // Input, Output.
    match *instr {
        Wir::Put(Ha::Variable(v), a) => {
            [Some(Constraint::Put(v)), Some(Constraint::Put(a))]
        }
        Wir::Put(Ha::Value(v), a) => {
            [Some(Constraint::Get(v)), Some(Constraint::Put(a))]
        }
        Wir::Put(Ha::Unsafe(y), a) => {
            [Some(Constraint::Get(y)), Some(Constraint::Put(a))]
        }
        Wir::Put(Ha::Structure(_) | Ha::List | Ha::Constant(_), x) => {
            [None, Some(Constraint::Put(x))]
        }
        Wir::Get(Ha::Variable(v), a) => {
            [Some(Constraint::Get(a)), Some(Constraint::Put(v))]
        }
        Wir::Get(Ha::Value(v), a) => {
            [Some(Constraint::Get(a)), Some(Constraint::Get(v))]
        }
        Wir::Get(Ha::Unsafe(_), _) => panic!("Unexpected unsafe: {:?}", instr),
        Wir::Get(Ha::Structure(_) | Ha::List | Ha::Constant(_), x) => {
            [None, Some(Constraint::Get(x))]
        }
        Wir::Set(Ar::Variable(v)) => [None, Some(Constraint::Put(v))],
        Wir::Set(Ar::Value(v) | Ar::Local(v)) => {
            [None, Some(Constraint::Get(v))]
        }
        Wir::Set(Ar::Void(_) | Ar::Constant(_)) => [None, None],
        Wir::Unify(Ar::Variable(v)) => [None, Some(Constraint::Put(v))],
        Wir::Unify(Ar::Value(v) | Ar::Local(v)) => {
            [None, Some(Constraint::Get(v))]
        }
        Wir::Unify(Ar::Void(_) | Ar::Constant(_)) => [None, None],
        Wir::Cut(Cut::Block | Cut::Neck) => [None, None],
        Wir::Cut(Cut::Cut(v)) => {
            let v = registers.iter().position(|&v0| v0 == Some(v)).unwrap();
            let v = Id::try_from(v).unwrap();
            [None, Some(Constraint::Get(v))]
        }
        Wir::Cut(Cut::Get(v)) => {
            let v = registers.iter().position(|&v0| v0 == Some(v)).unwrap();
            let v = Id::try_from(v).unwrap();
            [None, Some(Constraint::Put(v))]
        }
        Wir::Cut(Cut::Set(v)) => {
            let v = registers.iter().position(|&v0| v0 == Some(v)).unwrap();
            let v = Id::try_from(v).unwrap();
            [None, Some(Constraint::Get(v))]
        }
        Wir::Control(_) => [None, None],
    }
}

fn colorings(
    registers: &[Option<Rg>],
    arity: usize,
    graph: &Graph,
) -> Vec<HashMap<Id, usize>> {
    // TODO: test chordality and study more.
    let mut vcolorss = Vec::new();
    if graph.is_empty() {
        vcolorss.push(HashMap::new());
        return vcolorss;
    }
    // Source: https://en.wikipedia.org/wiki/Degeneracy_(graph_theory)#Algorithms
    let pog = |graph: &Graph| -> (usize, Vec<Id>) {
        let mut d = HashMap::new();
        let mut _d = HashMap::with_capacity(graph.len());
        for (vertex, neighbors) in graph.iter() {
            let len = neighbors.iter().count();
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
            // Take the maximum from sorted list.
            let vertex = d.get_mut(&i).unwrap().pop().unwrap();
            // Reverse at the end.
            l.push(vertex);
            // l.insert(0, vertex);
            let neighbors = &graph[&vertex];
            neighbors
                .iter()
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
    let mut vcolors = HashMap::with_capacity(graph.len());
    registers
        .iter()
        .enumerate()
        .filter_map(|(v, &rg)| match rg {
            Some(Rg::X(n)) => Some((v, n)),
            _ => None,
        })
        .for_each(|(v, c)| {
            let v = Id::try_from(v).unwrap();
            vcolors.insert(v, c);
        });
    //*
    if (cmp::max(cmp::max(arity, k) + 1, 2) as f64).log2()
        * (graph.len() as f64)
        <= 22.0
    {
        let min = if k > 0 { k - 1 } else { 0 };
        let max = cmp::max(arity, k) + 1;
        // TODO: Avoid brute force
        // Do some pre-coloring that would minimizes the code size.
        // Brute force.
        for n in min..max + 1 {
            brutec(n, graph, &mut vcolorss, &mut vcolors);
        }
    }
    // */
    if vcolorss.is_empty() {
        /*
        let mcs = |graph: &HashMap<Id, HashSet<Id>>| -> HashMap<usize, Id> {
            // Page 5 of Register Allocation via Coloring of Chordal Graphs
            let mut lambda: HashMap<_, _> =
                graph.keys().map(|&v| (v, 0)).collect();
            let mut vertices: HashSet<_> = graph.keys().cloned().collect();
            let mut sigma = HashMap::new();
            let n = graph.len();
            for i in 0..n {
                let max = vertices.iter().map(|v| lambda[v]).max().unwrap();
                let vertex = *vertices
                    .iter()
                    .filter(|&v| lambda[v] == max)
                    .max() // Alternative `min`, `next` for random order.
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
        for vertex in ordering.iter() {
            if vcolors.get(vertex).is_some() {
                continue;
            }
            for color in 0.. {
                if !graph[vertex]
                    .iter()
                    .filter_map(|v| vcolors.get(v))
                    .any(|&c| c == color)
                {
                    vcolors.insert(*vertex, color);
                    break;
                }
            }
        }
        vcolorss.push(vcolors);
    }
    debug_assert!(!vcolorss.iter().any(|vcolors| vcolors.is_empty()));
    debug_assert!(!vcolorss.iter().any(|vcolors| graph.iter().any(
        |(v, vs)| {
            let c = vcolors[v];
            vs.iter().any(|v| vcolors[v] == c)
        }
    )));

    vcolorss
}

fn brutec(
    n: usize,
    graph: &Graph,
    vcolorss: &mut Vec<HashMap<Id, usize>>,
    vcolors: &mut HashMap<Id, usize>,
) {
    match graph.iter().find(|(v, _)| vcolors.get(v).is_none()) {
        None => {
            /*
            if !graph.iter().any(|(v, vs)| {
                let c = vcolors[v];
                vs.iter().any(|v| vcolors[v] == c)
            }) && !vcolorss.iter().any(|vc| vc == vcolors)
            {
                vcolorss.push(vcolors.clone())
            }
            // */
            if !vcolorss.iter().any(|vc| vc == vcolors) {
                vcolorss.push(vcolors.clone())
            }
        }
        Some((vertex, neighbors)) => {
            for c in 0..n {
                if !neighbors
                    .iter()
                    .filter(|&v| vcolors.get(v).is_some())
                    .any(|v| vcolors[v] == c)
                {
                    vcolors.insert(*vertex, c);
                    brutec(n, graph, vcolorss, vcolors);
                }
            }
            vcolors.remove(vertex);
        }
    }
}

fn nop_optimization(
    registers: &[Option<Rg>],
    colors: &HashMap<Id, Rg>,
    wcode: &mut Vec<Wir>,
) {
    use std::convert::identity as id;

    let nop = |instr: &Wir| -> bool {
        match *instr {
            Wir::Put(Ha::Value(v), a) => colors[&v] != colors[&a],
            Wir::Get(Ha::Variable(v), a) => colors[&v] != colors[&a],
            _ => true,
        }
    };
    wcode.retain(nop);

    let p = |c| match c {
        Constraint::Put(v) => Some(v),
        _ => None,
    };
    let mut indices = Vec::new();
    for i in 0..wcode.len() {
        let (v, a) = match &wcode[i] {
            Wir::Get(Ha::Variable(v), a) => (colors[v], colors[a]),
            _ => continue,
        };
        let j = match wcode[i + 1..].iter().position(|instr| match instr {
            Wir::Put(Ha::Value(w), b) => colors[w] == v && colors[b] == a,
            _ => false,
        }) {
            Some(j) => i + j,
            None => continue,
        };
        if !wcode[i + 1..j + 1]
            .iter()
            .flat_map(|instr| {
                constraint(registers, instr).into_iter().filter_map(id)
            })
            .filter_map(p)
            .any(|v| colors[&v] == a)
        {
            indices.push(j + 1);
        }
    }
    for i in indices.into_iter().rev() {
        wcode.remove(i);
    }
}

fn label(colors: &HashMap<Id, Rg>, instr: Wir) -> Instr {
    match instr {
        Wir::Put(Ha::Variable(v), a) => {
            let v = colors[&v];
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Put::Variable(v, i))
        }
        Wir::Put(Ha::Value(v), a) => {
            let v = colors[&v];
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Put::Value(v, i))
        }
        Wir::Put(Ha::Unsafe(y), a) => {
            let n = match colors[&y] {
                Rg::Y(n) => n,
                _ => unreachable!(),
            };
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Put::UnsafeValue(n, i))
        }
        Wir::Put(Ha::Structure(pi), a) => {
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Put::Structure(pi, i))
        }
        Wir::Put(Ha::List, a) => {
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Put::List(i))
        }
        Wir::Put(Ha::Constant(c), a) => {
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Put::Constant(c, i))
        }
        Wir::Get(Ha::Variable(v), a) => {
            let v = colors[&v];
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Get::Variable(v, i))
        }
        Wir::Get(Ha::Value(v), a) => {
            let v = colors[&v];
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Get::Value(v, i))
        }
        instr @ Wir::Get(Ha::Unsafe(_), _) => {
            panic!("Unexpected instruction: {:?}", instr)
        }
        Wir::Get(Ha::Structure(pi), a) => {
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Get::Structure(pi, i))
        }
        Wir::Get(Ha::List, a) => {
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Get::List(i))
        }
        Wir::Get(Ha::Constant(c), a) => {
            let i = match colors[&a] {
                Rg::X(i) => i,
                _ => unreachable!(),
            };
            Instr::from(Get::Constant(c, i))
        }
        Wir::Set(Ar::Variable(v)) => {
            let v = colors[&v];
            Instr::from(Set::Variable(v))
        }
        Wir::Set(Ar::Value(v)) => {
            let v = colors[&v];
            Instr::from(Set::Value(v))
        }
        Wir::Set(Ar::Local(v)) => {
            let v = colors[&v];
            Instr::from(Set::LocalValue(v))
        }
        Wir::Set(Ar::Constant(c)) => Instr::from(Set::Constant(c)),
        Wir::Set(Ar::Void(n)) => Instr::from(Set::Void(n)),
        Wir::Unify(Ar::Variable(v)) => {
            let v = colors[&v];
            Instr::from(Unify::Variable(v))
        }
        Wir::Unify(Ar::Value(v)) => {
            let v = colors[&v];
            Instr::from(Unify::Value(v))
        }
        Wir::Unify(Ar::Local(v)) => {
            let v = colors[&v];
            Instr::from(Unify::LocalValue(v))
        }
        Wir::Unify(Ar::Constant(c)) => Instr::from(Unify::Constant(c)),
        Wir::Unify(Ar::Void(n)) => Instr::from(Unify::Void(n)),
        Wir::Control(instr) => Instr::from(instr),
        Wir::Cut(instr) => Instr::from(instr),
    }
}
