use prolog::{Atom, Term, Var};

use crate::machine::Cell;
use crate::machine::{Addr, Machine};
use crate::predicate::Pi;

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

impl Machine {
    // TODO: Implement an iterative version.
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
        let h = self.h;
        let mut visited = HashMap::new();
        visited.insert(a0, Cell::Ref(a0)); // Placeholder.
        let cell = match *cell {
            Cell::Lis(a) => {
                for addr in (0..2).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    self.copy_structure(deep, &mut visited, addr);
                }
                let h = self.h;
                let cell = Cell::Lis(h);
                visited.insert(a0, cell.clone());
                for addr in (0..2).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    match visited.get(&addr) {
                        Some(cell) => {
                            self.heap.push(cell.clone());
                            self.h += 1;
                            continue;
                        }
                        None => (),
                    }
                    match *self.store(addr) {
                        Cell::Ref(_) => {
                            let h = self.h;
                            let cell = Cell::Ref(Addr::Heap(h));
                            visited.insert(addr, cell.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        Cell::Con(ref c) => {
                            let cell = Cell::Con(c.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        _ => unreachable!(),
                    }
                }
                cell
            }
            Cell::Str(a) => {
                let pi = match self.heap[a] {
                    Cell::Fn(ref pi) => pi.clone(),
                    _ => unreachable!(),
                };
                let n = pi.arity();
                for addr in (1..n + 1).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    self.copy_structure(deep, &mut visited, addr);
                }
                let h = self.h;
                let cell = Cell::Str(h + 1);
                visited.insert(a0, cell.clone());
                // PutStructure
                self.heap.push(cell.clone());
                self.heap.push(Cell::Fn(pi));
                self.h += 2;
                for addr in (1..n + 1).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    match visited.get(&addr) {
                        Some(cell) => {
                            self.heap.push(cell.clone());
                            self.h += 1;
                            continue;
                        }
                        None => (),
                    }
                    match *self.store(addr) {
                        Cell::Ref(_) => {
                            let h = self.h;
                            let cell = Cell::Ref(Addr::Heap(h));
                            visited.insert(addr, cell.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        Cell::Con(ref c) => {
                            let cell = Cell::Con(c.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        _ => unreachable!(),
                    }
                }
                cell
            }
            _ => unreachable!(),
        };
        self.heap[h..].iter_mut().for_each(|cell| match cell {
            Cell::Ref(a) => match visited.get(a).cloned() {
                Some(cell0) => *cell = cell0,
                None => (),
            },
            _ => (),
        });
        // eprintln!("copy_term: {:?}", &self.heap[h..]);
        cell
    }

    pub(super) fn copy_structure(
        &mut self,
        deep: bool,
        visited: &mut HashMap<Addr, Cell>,
        a0: Addr,
    ) {
        if visited.get(&a0).is_some() {
            return;
        }
        let cell = self.store(a0);
        match cell {
            Cell::Ref(_) | Cell::Con(_) => return,
            Cell::Lis(_) | Cell::Str(_) if !deep && self.term_ground(a0) => {
                visited.insert(a0, cell.clone());
                return;
            }
            Cell::Lis(_) | Cell::Str(_) => (),
            Cell::Fn(_) => unreachable!(),
        }
        visited.insert(a0, Cell::Ref(a0)); // Placeholder.
        match *cell {
            Cell::Lis(a) => {
                for addr in (0..2).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    self.copy_structure(deep, visited, addr);
                }
                let h = self.h;
                let cell = Cell::Lis(h);
                visited.insert(a0, cell);
                for addr in (0..2).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    match visited.get(&addr) {
                        Some(cell) => {
                            self.heap.push(cell.clone());
                            self.h += 1;
                            continue;
                        }
                        None => (),
                    }
                    match *self.store(addr) {
                        Cell::Ref(_) => {
                            let h = self.h;
                            let cell = Cell::Ref(Addr::Heap(h));
                            visited.insert(addr, cell.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        Cell::Con(ref c) => {
                            let cell = Cell::Con(c.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        _ => unreachable!(),
                    }
                }
            }
            Cell::Str(a) => {
                let pi = match self.heap[a] {
                    Cell::Fn(ref pi) => pi.clone(),
                    _ => unreachable!(),
                };
                let n = pi.arity();
                for addr in (1..n + 1).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    self.copy_structure(deep, visited, addr);
                }
                let h = self.h;
                let cell = Cell::Str(h + 1);
                visited.insert(a0, cell.clone());
                // PutStructure
                self.heap.push(cell);
                self.heap.push(Cell::Fn(pi));
                self.h += 2;
                for addr in (1..n + 1).map(|i| Addr::Heap(a + i)) {
                    let addr = self.deref(addr);
                    match visited.get(&addr) {
                        Some(cell) => {
                            self.heap.push(cell.clone());
                            self.h += 1;
                            continue;
                        }
                        None => (),
                    }
                    match *self.store(addr) {
                        Cell::Ref(_) => {
                            let h = self.h;
                            let cell = Cell::Ref(Addr::Heap(h));
                            visited.insert(addr, cell.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        Cell::Con(ref c) => {
                            let cell = Cell::Con(c.clone());
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        _ => unreachable!(),
                    }
                }
            }
            _ => unreachable!(),
        }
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
                Cell::Fn(_) => unreachable!(),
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

    pub(super) fn term_acyclic(&self, a0: Addr) -> bool {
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
                    stack.push((2, v));
                    pdl.extend((0..2).map(|i| Addr::Heap(v + i)).rev())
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
                    pdl.extend((1..arity + 1).map(|i| Addr::Heap(v + i)).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        true
    }

    pub(super) fn term_cycles(&self, a0: Addr) -> Vec<Addr> {
        // In pre-order, find the cycles.
        let mut stack = Vec::new();
        let mut addrs = Vec::new();
        // let mut visited = HashSet::new(); // Why not?
        let mut cycles = HashSet::new();
        let mut pdl = vec![a0];
        let mut skip = |stack: &[_], a| {
            if cycles.contains(&a)
                || stack.iter().any(|&(_, a0)| {
                    if self.term_cmp(a0, a) == Ordering::Equal {
                        cycles.insert(a0);
                        cycles.insert(a);
                        true
                    } else {
                        false
                    }
                })
            {
                true
            } else {
                addrs.push(a);
                false
            }
        };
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
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            match *self.store(a) {
                Cell::Ref(_) | Cell::Con(_) => (),
                Cell::Lis(v) => {
                    if skip(&stack, a) {
                        continue;
                    }
                    stack.push((2, a));
                    pdl.extend((0..2).map(|i| Addr::Heap(v + i)).rev())
                }
                Cell::Str(v) => {
                    if skip(&stack, a) {
                        continue;
                    }
                    let &Pi(_, arity) = match self.heap[v] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    stack.push((arity, a));
                    pdl.extend((1..arity + 1).map(|i| Addr::Heap(v + i)).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }

        // Cycles only.
        addrs.retain(|a| cycles.contains(a));
        // No duplicated cycles.
        addrs
            .iter()
            .enumerate()
            .filter(|&(i, &a0)| {
                !addrs[..i]
                    .iter()
                    .any(|&a| self.term_cmp(a0, a) == Ordering::Equal)
            })
            .map(|(_, &a)| a)
            .collect()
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
                Cell::Lis(h) => {
                    stack.push((Atom::from("."), 2, output.len()));
                    pdl.extend((0..2).map(|i| Addr::Heap(h + i)).rev());
                }
                Cell::Str(h) => {
                    let Pi(atom, arity) = match self.heap[h] {
                        Cell::Fn(ref pi) => pi.clone(),
                        _ => unreachable!(),
                    };
                    stack.push((atom, arity, output.len()));
                    pdl.extend(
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
