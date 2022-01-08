use prolog::{Atom, Term, Var};

use crate::machine::Cell;
use crate::machine::{Addr, Machine};
use crate::predicate::Pi;

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

impl Machine {
    /*
    pub(super) fn duplicate_term(&self, refs: &mut HashMap<Addr, Addr>, &mut visited: HashSet<Addr>, a0: Addr) -> Addr {
        let mut pdl = Vec::new();
        loop {
        }
        let a0 = self.deref(a0);
        match self.store(a0) {
            r0 @ Cell::Ref(_) => {
                debug_assert!(self.is_unbound(r0));
                let h = self.h;
                self.heap.push(Addr::Heap(h));
                self.h += 1;
                refs.insert(a0, Addr::Heap(h));
            }
            c0 @ Cell::Con(_) => {
                self.heap.push(c0.clone());
                self.h += 1;
            }
            Cell::Lis(h0) => {
            }
            Cell::Str(h0) => {
                let pi0 = if let Cell::Fn(ref pi0) = self.heap[h0] {
                    pi0
                } else {
                    unreachable!()
                };
                let Pi(atom, arity) = pi0;
                let h = self.h;
                self.heap.push(Addr::Heap(h));
                self.heap.push(Addr::Heap(h + 1));
                let addrs: Vec<_> = (1..arity + 1).map(|h| {
                        self.duplicate_term(refs, visited, Addr::Heap(h))
                    })
                    .collect();
                self.h += 2 + arity;
            }
            _ => (),
        }
    }
    // */

    pub fn post_order_collect(
        &self,
        visited: &mut HashSet<Addr>,
        a0: Addr,
    ) -> Vec<Addr> {
        let a0 = self.deref(a0);
        if visited.contains(&a0) {
            return vec![];
        } else {
            visited.insert(a0);
        }
        match *self.store(a0) {
            Cell::Ref(_) => vec![],
            Cell::Con(_) => vec![],
            Cell::Lis(h0) => {
                let mut vec = self.post_order_collect(visited, Addr::Heap(h0));
                let mut vec0 =
                    self.post_order_collect(visited, Addr::Heap(h0 + 1));
                vec.append(&mut vec0);
                vec.push(a0);
                vec
            }
            Cell::Str(h0) => {
                let pi0 = if let Cell::Fn(pi0) = &self.heap[h0] {
                    pi0
                } else {
                    unreachable!()
                };
                let arity = pi0.arity();
                let mut vec = Vec::with_capacity(arity);
                for i in 1..arity + 1 {
                    let mut vec0 =
                        self.post_order_collect(visited, Addr::Heap(h0 + i));
                    vec.append(&mut vec0);
                }
                vec.push(Addr::Heap(h0 - 1));
                vec
            }
            Cell::Fn(_) => unreachable!(),
        }
    }

    /*
    pub fn post_order_collect2(
        &self,
        visited: &mut HashSet<Cell>,
        c0: Cell,
    ) -> Vec<Cell> {
        if visited.contains(&c0) {
            return vec![];
        } else {
            visited.insert(c0);
        }
        match *self.store(a0) {
            Cell::Ref(_) => vec![],
            Cell::Con(_) => vec![],
            Cell::Lis(h0) => {
                let mut vec = self.post_order_collect2(visited, Addr::Heap(h0));
                let mut vec0 =
                    self.post_order_collect2(visited, Cell::Ref(Addr::Heap(h0 + 1)));
                vec.append(&mut vec0);
                vec.push(Addr::Heap(h0));
                vec
            }
            Cell::Str(h0) => {
                let pi0 = if let Cell::Fn(pi0) = &self.heap[h0] {
                    pi0
                } else {
                    unreachable!()
                };
                let arity = pi0.arity();
                let mut vec = Vec::with_capacity(arity);
                for i in 1..arity + 1 {
                    let mut vec0 =
                        self.post_order_collect(visited, Addr::Heap(h0 + i));
                    vec.append(&mut vec0);
                }
                vec.push(Addr::Heap(h0 - 1));
                vec
            }
            _ => unreachable!(),
        }
    }
    // */

    // TODO: Implement Cheney's algorithm.
    pub(super) fn duplicate_term(&mut self, a0: Addr) -> Cell {
        let a0 = self.deref(a0);
        match *self.store(a0) {
            Cell::Ref(_) => {
                let h = self.h;
                self.heap.push(Cell::Ref(Addr::Heap(h)));
                self.h += 1;
                return self.heap.last().unwrap().clone();
            }
            ref c @ Cell::Con(_) => return c.clone(),
            Cell::Lis(_) | Cell::Str(_) => (),
            _ => unreachable!(),
        }
        let mut old_new = HashMap::new();
        let mut tmp_refs = HashMap::new();
        let addrs = self.post_order_collect(&mut HashSet::new(), a0);
        let mut last_cell = Cell::Ref(Addr::Reg(0)); // Dummy value.
        let h0 = self.h;
        // Make duplicate of structures.
        for &addr in addrs.iter() {
            match *self.store(addr) {
                Cell::Ref(_) => (),
                Cell::Con(_) => (),
                Cell::Lis(h0) => {
                    let h = self.h;
                    old_new.insert(Cell::Lis(h0), Cell::Lis(h));
                    last_cell = Cell::Lis(h);
                    for i in 0..2 {
                        let ai = self.deref(Addr::Heap(h0 + i));
                        match self.store(ai).clone()
                        // match self.heap[h0 + i].clone()
                        {
                            Cell::Ref(a) => {
                                let c = self.store(self.deref(a)).clone();
                                match old_new.get(&c) {
                                    Some(cell) => self.heap.push(cell.clone()),
                                    None => {
                                        let cell = Cell::Ref(Addr::Heap(h + i));
                                        self.heap.push(cell.clone());

                                        old_new.insert(c, cell);
                                    }
                                }
                            }
                            c @ Cell::Con(_) => self.heap.push(c),
                            c @ (Cell::Lis(_) | Cell::Str(_)) => match old_new
                                .get(&c)
                            {
                                Some(cell) => self.heap.push(cell.clone()),
                                None => {
                                    let h = self.h;
                                    let cell = Cell::Ref(Addr::Heap(h));
                                    self.heap.push(cell.clone());

                                    tmp_refs.insert(cell.clone(), c.clone());
                                    old_new.insert(c, cell.clone());
                                }
                            },
                            _ => unreachable!(),
                        }
                    }
                    self.h += 2;
                }
                Cell::Str(h0) => {
                    let h = self.h;
                    old_new.insert(Cell::Str(h0), Cell::Str(h + 1));
                    last_cell = Cell::Str(h + 1);
                    // PutStructure
                    self.heap.push(Cell::Str(h + 1));
                    let pi = match self.heap[h0] {
                        Cell::Fn(ref pi) => pi.clone(),
                        _ => unreachable!(),
                    };
                    self.heap.push(Cell::Fn(pi.clone()));
                    self.h += 2;

                    // PutConstant
                    let h = self.h;
                    for i in 0..pi.arity() {
                        let ai = self.deref(Addr::Heap(h0 + 1 + i));
                        match self.store(ai).clone()
                        // match self.heap[h0 + 1 + i].clone()
                        {
                            Cell::Ref(a) => {
                                let c = self.store(self.deref(a)).clone();
                                match old_new.get(&c) {
                                    Some(cell) => self.heap.push(cell.clone()),
                                    None => {
                                        let cell = Cell::Ref(Addr::Heap(h + i));
                                        self.heap.push(cell.clone());

                                        old_new.insert(c, cell);
                                    }
                                }
                            }
                            c @ Cell::Con(_) => self.heap.push(c),
                            c @ (Cell::Lis(_) | Cell::Str(_)) => match old_new
                                .get(&c)
                            {
                                Some(cell) => self.heap.push(cell.clone()),
                                None => {
                                    let h = self.h;
                                    let cell = Cell::Ref(Addr::Heap(h));
                                    self.heap.push(cell.clone());

                                    tmp_refs.insert(cell.clone(), c.clone());
                                    old_new.insert(c, cell);
                                }
                            },
                            _ => unreachable!(),
                        }
                        self.h += 1;
                    }
                    // self.h += pi.arity();
                }
                _ => unreachable!(),
            }
        }
        // Fix reference of cyclic terms.
        let h = self.h;
        for i in h0..h {
            match tmp_refs.get(&self.heap[i]) {
                None => (),
                Some(cell) => self.heap[i] = old_new[cell].clone(),
            }
        }
        debug_assert!(self.h == self.heap.len());
        last_cell
    }

    pub(super) fn term_cmp(&self, a0: Addr, a1: Addr) -> Ordering {
        let mut pdl = vec![(a0, a1)];
        let mut visited = HashSet::new();
        let mut ordering = Ordering::Equal;
        while !pdl.is_empty() && ordering == Ordering::Equal {
            let (d0, d1) = pdl.pop().unwrap();
            let d0 = self.deref(d0);
            let d1 = self.deref(d1);
            if d0 == d1 {
                continue;
            }
            let cell0 = self.store(d0);
            let cell1 = self.store(d1);
            match (cell0, cell1) {
                (Cell::Ref(a0), Cell::Ref(a1)) => ordering = a0.cmp(a1),
                (Cell::Con(c0), Cell::Con(c1)) => ordering = c0.cmp(c1),
                (&Cell::Lis(v0), &Cell::Lis(v1)) => {
                    if v0 == v1 || !visited.insert((v0, v1)) {
                        continue;
                    }
                    pdl.extend(
                        (0..2)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i)))
                            .rev(),
                    );
                }
                (&Cell::Str(v0), &Cell::Str(v1)) => {
                    if v0 == v1 || !visited.insert((v0, v1)) {
                        continue;
                    }
                    let pi0 = match self.heap[v0] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = match self.heap[v1] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        let Pi(atom0, arity0) = pi0;
                        let Pi(atom1, arity1) = pi1;
                        ordering = arity0.cmp(arity1);
                        if ordering != Ordering::Equal {
                            break;
                        }
                        ordering = atom0.cmp(atom1);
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
                    let pi1 = &Pi(Atom::from("."), 2);
                    if pi0 != pi1 {
                        let Pi(atom0, arity0) = pi0;
                        let Pi(atom1, arity1) = pi1;
                        ordering = arity0.cmp(arity1);
                        if ordering != Ordering::Equal {
                            break;
                        }
                        ordering = atom0.cmp(atom1);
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
                    let pi0 = &Pi(Atom::from("."), 2);
                    let pi1 = match self.heap[*v1] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        let Pi(atom0, arity0) = pi0;
                        let Pi(atom1, arity1) = pi1;
                        ordering = arity0.cmp(arity1);
                        if ordering != Ordering::Equal {
                            break;
                        }
                        ordering = atom0.cmp(atom1);
                        break;
                    }
                    unreachable!()
                    // let n = pi0.arity();
                    // for i in (1..n + 1).rev() {
                    //     pdl.push(Addr::Heap(h0 + i));
                    //     pdl.push(Addr::Heap(h1 + i));
                    // }
                }
                (Cell::Fn(_), _) | (_, Cell::Fn(_)) => unreachable!(),
            }
        }
        ordering
    }

    pub(super) fn term_ground(&self, a0: Addr) -> bool {
        let mut pdl = vec![a0];
        let mut visited = HashSet::new();
        while let Some(a) = pdl.pop() {
            let a = self.deref(a);
            match *self.store(a) {
                Cell::Ref(_) => return false,
                Cell::Con(_) => (),
                Cell::Lis(a) => {
                    if visited.insert(a) {
                        pdl.extend((0..2).map(|i| Addr::Heap(a + i)).rev())
                    }
                }
                Cell::Str(a) => {
                    if visited.insert(a) {
                        let pi = match self.heap[a] {
                            Cell::Fn(ref pi) => pi,
                            _ => unreachable!(),
                        };
                        let n = pi.arity();
                        pdl.extend((1..n + 1).map(|i| Addr::Heap(a + i)).rev())
                    }
                }
                _ => unreachable!(),
            }
        }

        true
    }

    pub(super) fn term_variables(&self, a0: Addr) -> Vec<Addr> {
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
                    if visited.insert(v) {
                        pdl.extend((0..2).map(|i| Addr::Heap(v + i)).rev())
                    }
                }
                Cell::Str(v) => {
                    if visited.insert(v) {
                        let pi = match self.heap[v] {
                            Cell::Fn(ref pi) => pi,
                            _ => unreachable!(),
                        };
                        let n = pi.arity();
                        pdl.extend((1..n + 1).map(|i| Addr::Heap(v + i)).rev())
                    }
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        refs
    }

    pub(super) fn term_cycles(&self, a0: Addr) -> Vec<Cell> {
        // In pre-order, find the cycles.
        let mut addrs = Vec::new();
        let mut cycles = HashSet::new();
        let mut visited = HashSet::new();
        let mut unique = HashSet::new();
        let mut stack = Vec::new();
        let mut pdl = vec![a0];
        loop {
            match stack.last_mut() {
                Some((arity, _)) => {
                    if *arity == 0 {
                        let (_, v) = stack.pop().unwrap();
                        let _ = visited.remove(&v);
                        continue;
                    } else {
                        *arity -= 1;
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
                ref cell @ Cell::Lis(v) => {
                    if visited.insert(v) {
                        if unique.insert(v) {
                            addrs.push(a);
                            stack.push((2 - 1, v));
                            pdl.extend((0..2).map(|i| Addr::Heap(v + i)).rev());
                        }
                    } else {
                        let _ = cycles.insert(cell);
                    }
                }
                ref cell @ Cell::Str(v) => {
                    if visited.insert(v) {
                        if unique.insert(v) {
                            let Pi(_, arity) = match self.heap[v] {
                                Cell::Fn(ref pi) => pi,
                                _ => unreachable!(),
                            };
                            addrs.push(a);
                            stack.push((arity - 1, v));
                            pdl.extend(
                                (1..arity + 1).map(|i| Addr::Heap(v + i)).rev(),
                            );
                        }
                    } else {
                        let _ = cycles.insert(cell);
                    }
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        // Cycles only.
        addrs.retain(|&a| cycles.contains(self.store(a)));
        // No duplicated cycles.
        let cells: Vec<_> = addrs
            .iter()
            .enumerate()
            .rev()
            .filter(|&(i, &a0)| {
                !addrs[..i]
                    .iter()
                    .any(|&a| self.term_cmp(a0, a) == Ordering::Equal)
            })
            .map(|(_, &a)| self.store(a).clone())
            .rev()
            .collect();
        // eprintln!("cycles: {:?}", cells);
        cells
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
                    vns.insert(v.clone(), cell.clone());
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
                                let pi = Pi(atom.clone(), arity);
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
                    if visited.insert(v) {
                        pdl.extend((0..2).map(|i| Addr::Heap(v + i)).rev())
                    }
                }
                Cell::Str(v) => {
                    if visited.insert(v) {
                        let pi = match self.heap[v] {
                            Cell::Fn(ref pi) => pi,
                            _ => unreachable!(),
                        };
                        let n = pi.arity();
                        pdl.extend((1..n + 1).map(|i| Addr::Heap(v + i)).rev())
                    }
                }
                Cell::Fn(_) => unreachable!(),
            }
        }
        (cell, vs, vs0, vns)
    }

    // Warning: Calling this with cyclic term will exhaust the memory and
    // crash the machine.
    pub(super) fn term_from_heap(&mut self, a0: Addr) -> Term {
        let mut stack = Vec::new();
        let mut input = vec![a0];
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
            let a = match input.pop() {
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
                Cell::Lis(h) => {
                    stack.push((Atom::from("."), 2, output.len()));
                    input.extend((0..2).map(|i| Addr::Heap(h + i)).rev());
                }
                Cell::Str(h) => {
                    let Pi(atom, arity) = match self.heap[h] {
                        Cell::Fn(ref pi) => pi.clone(),
                        _ => unreachable!(),
                    };
                    stack.push((atom, arity, output.len()));
                    input.extend(
                        (1..arity + 1).map(|i| Addr::Heap(h + i)).rev(),
                    );
                }
                _ => unreachable!(),
            }
        }
        assert!(output.len() == 1);
        output.pop().unwrap()
    }
}
