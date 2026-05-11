use prolog::{Atom, Term, Var};

use crate::machine::{Addr, Cell, Machine, Pi};

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

impl Machine {
    pub(super) fn copy_term(&mut self, deep: bool, a0: Addr) -> Cell {
        let a0 = self.deref(a0);
        let cell = self.store(a0);
        match cell {
            Cell::Ref(_) => {
                let h = self.h;
                let cell = Cell::Ref(Addr::Heap(h));
                self.heap.push(cell.clone());
                self.h += 1;
                return cell;
            }
            Cell::Con(_) => return cell.clone(),
            Cell::Lis(_) | Cell::Str(_) if !deep && self.term_ground(a0) => {
                return cell.clone()
            }
            Cell::Lis(_) | Cell::Str(_) => (),
            Cell::Fn(_) => unreachable!(),
        }
        let ss = |start, size| start..start + size;
        let mut stack = Vec::new();
        let mut refs = HashMap::new();
        let mut pdl = vec![a0];
        let mut cell = Cell::Ref(a0);
        let h = self.h;
        loop {
            match stack.last_mut() {
                Some((arity, _)) => {
                    if *arity == 0 {
                        let h = self.h;
                        let (_, a) = stack.pop().unwrap();
                        let addrs = match *self.store(a) {
                            Cell::Ref(_) | Cell::Con(_) => unreachable!(),
                            Cell::Lis(v) => {
                                cell = Cell::Lis(h);
                                refs.insert(a, cell.clone());
                                let arity = 2;
                                ss(v, arity).map(Addr::Heap)
                            }
                            Cell::Str(v) => {
                                let pi = match self.heap[v] {
                                    Cell::Fn(ref pi) => pi.clone(),
                                    _ => unreachable!(),
                                };
                                let arity = pi.arity();
                                cell = Cell::Str(h + 1);
                                refs.insert(a, cell.clone());
                                // PutStructure
                                self.heap.push(cell.clone());
                                self.heap.push(Cell::Fn(pi));
                                self.h += 2;
                                ss(v + 1, arity).map(Addr::Heap)
                            }
                            Cell::Fn(_) => unreachable!(),
                        };
                        for a in addrs {
                            let a = self.deref(a);
                            let cell = match self.store(a) {
                                Cell::Ref(_) => {
                                    let h = self.h;
                                    let cell = Cell::Ref(Addr::Heap(h));
                                    refs.entry(a).or_insert(cell).clone()
                                    // refs.entry(a).or_insert_with(|| {
                                    //     let h = self.h;
                                    //     Cell::Ref(Addr::Heap(h))
                                    // }).clone()
                                }
                                cell @ Cell::Con(_) => cell.clone(),
                                Cell::Lis(_) | Cell::Str(_) => refs[&a].clone(),
                                Cell::Fn(_) => unreachable!(),
                            };
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        continue;
                    } else {
                        *arity -= 1
                    }
                }
                None => (),
            }
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            match *self.store(a) {
                Cell::Ref(_) | Cell::Con(_) => (),
                Cell::Lis(v) => {
                    let mut skip = false;
                    refs.entry(a)
                        .and_modify(|_| skip = true)
                        .or_insert(Cell::Ref(a));
                    if skip || (!deep && self.term_ground(a)) {
                        continue;
                    }
                    let arity = 2;
                    stack.push((arity, a));
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    let mut skip = false;
                    refs.entry(a)
                        .and_modify(|_| skip = true)
                        .or_insert(Cell::Ref(a));
                    if skip || (!deep && self.term_ground(a)) {
                        continue;
                    }
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    stack.push((arity, a));
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        self.heap[h..].iter_mut().for_each(|cell| match cell {
            Cell::Ref(a) => match refs.get(a).cloned() {
                Some(cell0) => *cell = cell0,
                None => (),
            },
            _ => (),
        });
        // eprintln!("copy_term: {:?}", &self.heap[h..]);
        cell
    }

    pub(super) fn term_cmp(&self, a0: Addr, a1: Addr) -> Ordering {
        let mut ordering = Ordering::Equal;
        let a0 = self.deref(a0);
        let a1 = self.deref(a1);
        if a0 == a1 {
            return ordering;
        }
        let mut pdl = vec![(a0, a1)];
        let mut visited = HashSet::new();
        while let Ordering::Equal = ordering {
            let (d0, d1) = match pdl.pop() {
                Some((a0, a1)) => (self.deref(a0), self.deref(a1)),
                None => break,
            };
            if d0 == d1 {
                continue;
            }
            match (self.store(d0), self.store(d1)) {
                (Cell::Fn(_), _) | (_, Cell::Fn(_)) => unreachable!(),
                (cell0, cell1) if cell0 == cell1 => (),
                (Cell::Ref(a0), Cell::Ref(a1)) => ordering = a0.cmp(a1),
                (Cell::Con(c0), Cell::Con(c1)) => ordering = c0.cmp(c1),
                (&Cell::Lis(v0), &Cell::Lis(v1)) => {
                    if !visited.insert((v0, v1)) {
                        continue;
                    }
                    pdl.extend(
                        (0..2)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                (&Cell::Str(v0), &Cell::Str(v1)) => {
                    if !visited.insert((v0, v1)) {
                        continue;
                    }
                    let (pi0, pi1) = match (&self.heap[v0], &self.heap[v1]) {
                        (Cell::Fn(pi0), Cell::Fn(pi1)) => (pi0, pi1),
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        let ((atom0, arity0), (atom1, arity1)) =
                            (pi0.into(), pi1.into());
                        ordering = (arity0, atom0).cmp(&(arity1, atom1));
                        break;
                    }
                    let n = pi0.arity();
                    pdl.extend(
                        (1..n + 1)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                (Cell::Ref(_), _) => ordering = Ordering::Less,
                (_, Cell::Ref(_)) => ordering = Ordering::Greater,
                (Cell::Con(_), _) => ordering = Ordering::Less,
                (_, Cell::Con(_)) => ordering = Ordering::Greater,
                (Cell::Str(v0), Cell::Lis(_)) => {
                    let pi0 = match self.heap[*v0] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = &Pi::from((Atom::from("."), 2));
                    if pi0 != pi1 {
                        let ((atom0, arity0), (atom1, arity1)) =
                            (pi0.into(), pi1.into());
                        ordering = (arity0, atom0).cmp(&(arity1, atom1));
                        break;
                    }
                    unreachable!()
                    // let n = pi0.arity();
                    // for i in (1..n + 1).rev() {
                    //     pdl.push(Addr::Heap(h0 + i));
                    //     pdl.push(Addr::Heap(h1 + i));
                    // }
                }
                (Cell::Lis(_), Cell::Str(v1)) => {
                    let pi0 = &Pi::from((Atom::from("."), 2));
                    let pi1 = match self.heap[*v1] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        let ((atom0, arity0), (atom1, arity1)) =
                            (pi0.into(), pi1.into());
                        ordering = (arity0, atom0).cmp(&(arity1, atom1));
                        break;
                    }
                    unreachable!()
                    // let n = pi0.arity();
                    // for i in (1..n + 1).rev() {
                    //     pdl.push(Addr::Heap(h0 + i));
                    //     pdl.push(Addr::Heap(h1 + i));
                    // }
                }
            }
        }
        ordering
    }

    // pub(super) fn term_equal(&self, a0: Addr, a1: Addr) -> Option<bool> {
    //     let mut pdl = vec![(a0, a1)];
    //     let mut visited = HashSet::new();
    //     let mut equal = Some(true);
    //     while equal != Some(false) {
    //         let (d0, d1) = match pdl.pop() {
    //             Some((a0, a1)) => (self.deref(a0), self.deref(a1)),
    //             None => break,
    //         };
    //         if d0 == d1 {
    //             continue;
    //         }
    //         let cell0 = self.store(d0);
    //         let cell1 = self.store(d1);
    //         match (cell0, cell1) {
    //             (Cell::Ref(a0), Cell::Ref(a1)) if a0 == a1 => (),
    //             (Cell::Ref(_), _) | (_, Cell::Ref(_)) => equal = None,
    //             (Cell::Con(c0), Cell::Con(c1)) => {
    //                 if c0 != c1 {
    //                     return Some(false);
    //                 }
    //             }
    //             (&Cell::Lis(v0), &Cell::Lis(v1)) => {
    //                 if v0 == v1 || !visited.insert((v0, v1)) {
    //                     continue;
    //                 }
    //                 pdl.extend(
    //                     (0..2)
    //                         .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
    //                         .rev(),
    //                 );
    //             }
    //             (&Cell::Str(v0), &Cell::Str(v1)) => {
    //                 if v0 == v1 || !visited.insert((v0, v1)) {
    //                     continue;
    //                 }
    //                 let pi0 = match self.heap[v0] {
    //                     Cell::Fn(ref pi) => pi,
    //                     _ => unreachable!(),
    //                 };
    //                 let pi1 = match self.heap[v1] {
    //                     Cell::Fn(ref pi) => pi,
    //                     _ => unreachable!(),
    //                 };
    //                 if pi0 != pi1 {
    //                     return Some(false);
    //                 }
    //                 let n = pi0.arity();
    //                 pdl.extend(
    //                     (1..n + 1)
    //                         .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
    //                         .rev(),
    //                 );
    //             }
    //             (Cell::Fn(_), _) | (_, Cell::Fn(_)) => unreachable!(),
    //             _ => return Some(false),
    //         }
    //     }

    //     equal
    // }

    pub(super) fn term_lcmp(
        &self,
        a0: Addr,
        a1: Addr,
    ) -> (Option<bool>, Option<Ordering>) {
        let mut pdl = vec![(a0, a1)];
        let mut visited = HashSet::new();
        let (mut equal, mut ordering) = (Some(true), Some(Ordering::Equal));
        while equal != Some(false) {
            let (d0, d1) = match pdl.pop() {
                Some((a0, a1)) => (self.deref(a0), self.deref(a1)),
                None => break,
            };
            if d0 == d1 {
                continue;
            }
            match (self.store(d0), self.store(d1)) {
                (Cell::Fn(_), _) | (_, Cell::Fn(_)) => unreachable!(),
                (cell0, cell1) if cell0 == cell1 => (),
                (Cell::Ref(_), _) | (_, Cell::Ref(_)) => {
                    equal = None;
                    ordering = None;
                }
                (Cell::Con(c0), Cell::Con(c1)) => {
                    equal = Some(false);
                    match ordering {
                        Some(ref mut ordering) => *ordering = c0.cmp(c1),
                        None => (),
                    }
                    break;
                }
                (&Cell::Lis(v0), &Cell::Lis(v1)) => {
                    if !visited.insert((v0, v1)) {
                        continue;
                    }
                    let arity = 2;
                    pdl.extend(
                        (0..arity)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                (&Cell::Str(v0), &Cell::Str(v1)) => {
                    if !visited.insert((v0, v1)) {
                        continue;
                    }
                    let (pi0, pi1) = match (&self.heap[v0], &self.heap[v1]) {
                        (Cell::Fn(pi0), Cell::Fn(pi1)) => (pi0, pi1),
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        equal = Some(false);
                        match ordering {
                            Some(ref mut ordering) => {
                                let ((atom0, arity0), (atom1, arity1)) =
                                    (pi0.into(), pi1.into());
                                *ordering =
                                    (arity0, atom0).cmp(&(arity1, atom1));
                            }
                            None => (),
                        }
                        break;
                    }
                    let arity = pi0.arity();
                    pdl.extend(
                        (1..arity + 1)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                (Cell::Con(_), _) => {
                    equal = Some(false);
                    ordering = Some(Ordering::Less)
                }
                (_, Cell::Con(_)) => {
                    equal = Some(false);
                    ordering = Some(Ordering::Greater)
                }
                (Cell::Str(v0), Cell::Lis(_)) => {
                    let pi0 = match self.heap[*v0] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = &Pi::from((Atom::from("."), 2));
                    if pi0 != pi1 {
                        equal = Some(false);
                        match ordering {
                            Some(ref mut ordering) => {
                                let ((atom0, arity0), (atom1, arity1)) =
                                    (pi0.into(), pi1.into());
                                *ordering =
                                    (arity0, atom0).cmp(&(arity1, atom1));
                            }
                            None => (),
                        }
                        break;
                    }
                    unreachable!()
                }
                (Cell::Lis(_), Cell::Str(v1)) => {
                    let pi0 = &Pi::from((Atom::from("."), 2));
                    let pi1 = match self.heap[*v1] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        equal = Some(false);
                        match ordering {
                            Some(ref mut ordering) => {
                                let ((atom0, arity0), (atom1, arity1)) =
                                    (pi0.into(), pi1.into());
                                *ordering =
                                    (arity0, atom0).cmp(&(arity1, atom1));
                            }
                            None => (),
                        }
                        break;
                    }
                    unreachable!()
                }
            }
        }

        (equal, ordering)
    }

    pub(super) fn term_variant(&self, a0: Addr, a1: Addr) -> bool {
        let mut pdl = vec![(a0, a1)];
        let (mut m0, mut m1) = (HashMap::new(), HashMap::new());
        let mut visited = HashSet::new();
        while let Some((a0, a1)) = pdl.pop() {
            let (d0, d1) = (self.deref(a0), self.deref(a1));
            match (self.store(d0), self.store(d1)) {
                (Cell::Ref(a0), Cell::Ref(a1)) => {
                    for (m, (a0, a)) in
                        [(&mut m0, (a0, a1)), (&mut m1, (a1, a0))]
                    {
                        if *m.entry(a0).or_insert(a) != a {
                            return false;
                        }
                    }
                }
                (Cell::Fn(_), _) | (_, Cell::Fn(_)) => unreachable!(),
                (cell0, cell1) if cell0 == cell1 => (),
                // (Cell::Ref(_), _) | (_, Cell::Ref(_)) => return false,
                // (Cell::Con(_), Cell::Con(_)) => return false,
                (&Cell::Lis(v0), &Cell::Lis(v1)) => {
                    if !visited.insert((v0, v1)) {
                        continue;
                    }
                    let arity = 2;
                    pdl.extend(
                        (0..arity)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                (&Cell::Str(v0), &Cell::Str(v1)) => {
                    if !visited.insert((v0, v1)) {
                        continue;
                    }
                    let (pi0, pi1) = match (&self.heap[v0], &self.heap[v1]) {
                        (Cell::Fn(pi0), Cell::Fn(pi1)) => (pi0, pi1),
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        return false;
                    }
                    let arity = pi0.arity();
                    pdl.extend(
                        (1..arity + 1)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                _ => return false,
            }
        }

        true
    }

    pub(super) fn term_ground(&self, a0: Addr) -> bool {
        let ss = |start, size| start..start + size;
        let mut pdl = vec![a0];
        let mut visited = HashSet::new();
        while let Some(a) = pdl.pop() {
            let a = self.deref(a);
            match *self.store(a) {
                Cell::Ref(_) => return false,
                Cell::Con(_) => (),
                Cell::Lis(v) => {
                    if !visited.insert(v) {
                        continue;
                    }
                    let arity = 2;
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    if !visited.insert(v) {
                        continue;
                    }
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        true
    }

    pub(super) fn term_variables(&self, a0: Addr) -> Vec<Addr> {
        let ss = |start, size| start..start + size;
        let mut pdl = vec![a0];
        let mut visited = HashSet::new();
        let mut unique = HashSet::new();
        let mut refs = Vec::new();
        while let Some(a) = pdl.pop() {
            let a = self.deref(a);
            match *self.store(a) {
                Cell::Ref(a) => {
                    if unique.insert(a) {
                        refs.push(a)
                    }
                }
                Cell::Con(_) => (),
                Cell::Lis(v) => {
                    if !visited.insert(v) {
                        continue;
                    }
                    let arity = 2;
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    if !visited.insert(v) {
                        continue;
                    }
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        refs
    }

    pub(super) fn terms_uniques(&self, a0: Addr) -> Vec<Addr> {
        use prolog::Constant;

        let mut sorted = Vec::new();
        let mut visited = HashSet::new();
        let mut a = self.deref(a0);
        let mut addrs = Vec::new();
        loop {
            match *self.store(a) {
                Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                Cell::Lis(v) => {
                    let z = self.deref(Addr::Heap(v));
                    a = self.deref(Addr::Heap(v + 1));
                    if visited.contains(&z) {
                        continue;
                    }
                    match sorted.binary_search_by(|&a| self.term_cmp(a, z)) {
                        Ok(_) => (),
                        Err(i) => {
                            sorted.insert(i, z);
                            visited.insert(z);
                            addrs.push(z)
                        }
                    }
                }
                _ => unreachable!(),
            }
        }

        addrs
    }

    pub(super) fn term_acyclic(&self, a0: Addr) -> bool {
        let ss = |start, size| start..start + size;
        let mut stack = Vec::new();
        let mut visited = HashSet::new();
        let mut acyclic = HashSet::new();
        let mut pdl = vec![a0];
        loop {
            match stack.last_mut() {
                Some((arity, v)) => {
                    if *arity == 0 {
                        visited.remove(v);
                        acyclic.insert(*v);
                        stack.pop();
                        continue;
                    } else {
                        *arity -= 1
                    }
                }
                None => (),
            }
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            match *self.store(a) {
                Cell::Ref(_) | Cell::Con(_) => (),
                Cell::Lis(v) => {
                    if acyclic.contains(&v) {
                        continue;
                    }
                    if !visited.insert(v) {
                        return false;
                    }
                    let arity = 2;
                    stack.push((arity, v));
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    if acyclic.contains(&v) {
                        continue;
                    }
                    if !visited.insert(v) {
                        return false;
                    }
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    stack.push((arity, v));
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        true
    }

    pub(super) fn term_cycles(&self, a0: Addr) -> Vec<Addr> {
        let mut addrs = Vec::new();
        if self.term_acyclic(a0) {
            return addrs;
        }
        let ss = |start, size| start..start + size;
        // In pre-order, find the cycles.
        let mut stack = Vec::new();
        let mut pdl = vec![a0];
        let eq = |a0, a1| self.term_cmp(a0, a1) == Ordering::Equal;
        loop {
            match stack.last_mut() {
                Some((arity, _)) => {
                    if *arity == 0 {
                        stack.pop();
                        continue;
                    } else {
                        *arity -= 1
                    }
                }
                None => (),
            }
            let a0 = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            let (range, arity) = match *self.store(a0) {
                Cell::Ref(_) | Cell::Con(_) => continue,
                Cell::Lis(v) => {
                    let arity: usize = 2;
                    (ss(v, arity).map(Addr::Heap), arity)
                }
                Cell::Str(v) => {
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    (ss(v + 1, arity).map(Addr::Heap), arity)
                }
                Cell::Fn(_) => unreachable!(),
            };
            if addrs.iter().any(|&a| a0 == a)
                || addrs.iter().any(|&a| eq(a0, a))
            {
                continue;
            }
            if stack.iter().any(|&(_, a)| a0 == a)
                || stack.iter().any(|&(_, a)| eq(a0, a))
            {
                addrs.push(a0);
                continue;
            }
            pdl.extend(range.rev());
            stack.push((arity, a0));
        }

        addrs
    }

    pub(super) fn term_to_heap(
        &mut self,
        term: Term,
    ) -> (Cell, Vec<Cell>, HashMap<Cell, usize>, HashMap<Var, Cell>) {
        // Store the references first in depth-first order.
        let mut vns: HashMap<_, Cell> = HashMap::new();
        let mut vs0 = HashMap::new();
        let cell = match term {
            Term::Variable(v) => {
                let h = self.h;
                let cell = Cell::Ref(Addr::Heap(h));
                self.heap.push(cell.clone());
                self.h += 1;
                *vs0.entry(cell.clone()).or_insert(0) += 1;
                if &*v != "_" {
                    vns.insert(v, cell.clone());
                }
                cell
            }
            Term::Atomic(c) => Cell::Con(c),
            term @ Term::Compound(..) => {
                let mut cells = Vec::new();
                for term in term.post_order_iter() {
                    match term {
                        Term::Variable(_) | Term::Atomic(_) => (),
                        Term::Compound(atom, args) => {
                            let arity = args.len();
                            let h = self.h;
                            let cell = if arity == 2 && &**atom == "." {
                                Cell::Lis(h)
                            } else {
                                let pi = Pi::from((atom.clone(), arity));
                                let cell = Cell::Str(h + 1);
                                self.heap.push(cell.clone());
                                self.heap.push(Cell::Fn(pi));
                                self.h += 2;
                                cell
                            };
                            let len = args
                                .iter()
                                .filter(|arg| match arg {
                                    Term::Variable(_) | Term::Atomic(_) => {
                                        false
                                    }
                                    Term::Compound(..) => true,
                                })
                                .count();
                            let mut iter = cells.drain(cells.len() - len..);
                            for arg in args.iter() {
                                let cell = match arg {
                                    Term::Variable(v) => match vns.get(v) {
                                        Some(cell) => cell.clone(),
                                        None => {
                                            let h = self.h;
                                            let cell = Cell::Ref(Addr::Heap(h));
                                            *vs0.entry(cell.clone())
                                                .or_insert(0) += 1;
                                            if &**v != "_" {
                                                vns.insert(
                                                    v.clone(),
                                                    cell.clone(),
                                                );
                                            }
                                            cell
                                        }
                                    },
                                    Term::Atomic(c) => Cell::Con(c.clone()),
                                    Term::Compound(..) => iter.next().unwrap(),
                                };
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            assert!(iter.next().is_none());
                            drop(iter);
                            cells.push(cell);
                        }
                    }
                }
                Term::drop(term);
                assert!(cells.len() == 1);
                cells.pop().unwrap()
            }
        };
        let mut vs = Vec::with_capacity(vs0.len());
        let mut pdl = Vec::new();
        match cell {
            ref cell @ Cell::Ref(_) => vs.push(cell.clone()),
            Cell::Con(_) => (),
            Cell::Lis(h) => pdl.extend((0..2).map(|i| Addr::Heap(h + i)).rev()),
            Cell::Str(h) => pdl.push(Addr::Heap(h - 1)),
            Cell::Fn(_) => unreachable!(),
        };
        let ss = |start, size| start..start + size;
        let mut visited = HashSet::new();
        let mut unique = HashSet::new();
        while let Some(a) = pdl.pop() {
            let a = self.deref(a);
            match *self.store(a) {
                ref cell @ Cell::Ref(_) => {
                    if unique.insert(a) {
                        vs.push(cell.clone())
                    }
                }
                Cell::Con(_) => (),
                Cell::Lis(v) => {
                    if !visited.insert(v) {
                        continue;
                    }
                    let arity = 2;
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    if !visited.insert(v) {
                        continue;
                    }
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }
        (cell, vs, vs0, vns)
    }

    // Warning: Calling this with cyclic term will exhaust the memory and
    // crash the machine.
    pub(super) fn term_from_heap(&mut self, a0: Addr) -> Term {
        let ss = |start, size| start..start + size;
        let mut stack = Vec::new();
        let mut pdl = vec![a0];
        let mut output = Vec::new();
        let mut visited = HashMap::new();
        let mut id = 0;
        loop {
            match stack.last() {
                Some(&(_, arity, i)) => {
                    let len = output[i..].len();
                    if len == arity {
                        let (atom, _, _) = stack.pop().unwrap();
                        let args = output.split_off(i);
                        let term = Term::Compound(atom, args);
                        output.push(term);
                        continue;
                    } else if len > arity {
                        unreachable!()
                    }
                }
                None => (),
            }
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            match *self.store(a) {
                Cell::Ref(a) => {
                    let term = match visited.get(&a).cloned() {
                        Some(v) => Term::Variable(v),
                        None => {
                            let v = Var::from(format!("_{}", id));
                            id += 1;
                            visited.insert(a, v.clone());
                            Term::Variable(v)
                        }
                    };
                    output.push(term)
                }
                Cell::Con(ref constant) => {
                    let term = Term::Atomic(constant.clone());
                    output.push(term)
                }
                Cell::Lis(v) => {
                    stack.push((Atom::from("."), 2, output.len()));
                    let arity = 2;
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    let Cell::Fn(ref pi) = self.heap[v] else {
                        unreachable!()
                    };
                    let (atom, arity) = pi.clone().into();
                    stack.push((atom, arity, output.len()));
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }
        assert!(output.len() == 1);
        output.pop().unwrap()
    }
}
