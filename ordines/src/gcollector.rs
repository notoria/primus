#![allow(unused_imports)]
use log;

use crate::machine::{Addr, Cell, Machine};
use crate::stack::Frame;

use std::cmp::{self, Ordering};
use std::collections::HashSet;
use std::iter;
use std::time::Instant;

impl Machine {
    // Memory to manage: heap (Cell)
    // Memory to read from:
    // codes (Con, Pi, Table), registers (Cell), stack (Cell), pi_code (Pi),
    // ball (Cell), istorage (Cell), table (Con, Pi).
    // Kind of data: Pi, Atom, pl::Integer, pl::Rational, Table.
    pub(crate) fn gc(&mut self, force: bool) {
        if self.f != 0 {
            if self.g > self.h {
                self.g = self.h;
                self.heap.shrink_to(2 * self.h);
            } else if force || self.h > cmp::max(2 * self.g, self.f) {
                self.trace();
                // self.g = self.h;
                self.heap.shrink_to(2 * self.h);
            }
        }
    }

    fn trace(&mut self) {
        assert!(self.heap.len() == self.h);
        if self.h == 0 {
            return;
        }
        // std::thread::sleep(std::time::Duration::from_millis(100));
        let ss = |start, size| start..start + size;
        let noa = self.noa;
        self.registers
            .iter_mut()
            .enumerate()
            .skip(noa)
            .for_each(|(i, cell)| *cell = Cell::Ref(Addr::Reg(i)));
        log::debug!("--> ({} -> {})", self.g, self.h);
        let trace_now = Instant::now();
        // {
        //     [
        //         Machine::chain,
        //         Machine::sharer,
        //     ].into_iter().foldl(None, |f, reachables| {
        //         let reachables = match reachables {
        //             None => self.reachables_from_root(),
        //             Some(reachables) => reachables,
        //         };
        //         if f(self, &reachables[..]) {
        //             None
        //         } else {
        //             Some(reachables)
        //         }
        //     });
        // }
        #[cfg(feature = "gc_reset")]
        {
            self.early_reset();
        }
        #[cfg(any(feature = "gc_chain", feature = "gc_sharer"))]
        let root: Vec<_> = iter::empty()
            .chain((0..self.noa).map(Addr::Reg).rev())
            .chain((0..self.stack.len()).map(Addr::Stack).rev())
            .collect();
        #[cfg(feature = "gc_chain")]
        {
            let reachables = self.expand(&root);
            self.chain(reachables);
        }
        #[cfg(feature = "gc_sharer")]
        {
            let reachables = self.expand(&root);
            self.sharer(reachables);
        }
        let now = Instant::now();
        // let mut keys: Vec<_> = (0..self.h).map(|_| false).collect();
        let mut shift = vec![self.heap.len(); self.heap.len()];
        // let mut shift = HashMap::new();
        //*
        let mut pdl: Vec<_> = iter::empty()
            .chain((0..self.stack.len()).map(Addr::Stack).rev())
            .chain((0..noa).map(Addr::Reg).rev())
            .collect();
        // */
        // let mut visited = HashSet::with_capacity(self.h / 4);
        while let Some(a0) = pdl.pop() {
            match a0 {
                Addr::Heap(v) => {
                    if shift[v] == v {
                        continue;
                    } else {
                        shift[v] = v;
                    }
                }
                _ => (),
            }
            match *self.store(a0) {
                Cell::Ref(a) if a0 != a => pdl.push(a),
                Cell::Ref(_) | Cell::Con(_) => (),
                Cell::Lis(v) => {
                    // if !visited.insert(v) {
                    //     continue;
                    // }
                    let arity = 2;
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                    // pdl.extend((v..).take(arity).map(Addr::Heap).rev())
                }
                Cell::Str(v) => {
                    // if !visited.insert(v) {
                    //     continue;
                    // }
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    shift[v - 1..][..2]
                        .iter_mut()
                        .enumerate()
                        .for_each(|(i, w)| *w = v - 1 + i);
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                    // pdl.extend((v + 1..).take(arity).map(Addr::Heap).rev())
                }
                Cell::Fn(_) => unreachable!(),
            }
        }
        let dt = now.elapsed().as_secs_f64();
        log::debug!("time (mark): {}", dt);
        // if keys.iter().all(|&keep| !keep)
        if shift.iter().all(|&a| a == self.heap.len()) {
            self.heap.clear();
            self.heap.shrink_to(self.registers.len());
            self.h = self.heap.len();
            self.g = self.h;
        }
        // if keys.iter().all(|&keep| keep)
        if shift.iter().all(|&a| a != self.heap.len()) {
            self.g = self.h;
            return;
        }
        // assert!(shift.len() != self.heap.len());
        let old_h = self.h;
        /*
        let keys: Vec<_> = keys
            .into_iter()
            .enumerate()
            .filter(|&(_, keep)| keep)
            .map(|(a, _)| a)
            .collect();
        // */
        let keys: Vec<_> =
            shift.iter().cloned().filter(|&a| a != self.h).collect();
        // let mut keys: Vec<_> = shift.keys().cloned().collect();
        // keys.sort_unstable();
        // let keys = keys;
        let shift = {
            let now = Instant::now();
            // let mut shift = vec![0; self.h];
            keys.iter().enumerate().for_each(|(a, &a0)| shift[a0] = a);
            // let mut shift = HashMap::with_capacity(keys.len());
            // for (a, &a0) in keys.iter().enumerate() {
            //     let _ = shift.insert(a0, a);
            // }
            let dt = now.elapsed().as_secs_f64();
            log::debug!("time (shift): {}", dt);
            let now = Instant::now();
            // let addrs: HashSet<_> = shift.keys().cloned().collect();
            // self.create_image("/tmp/img.svg", addrs);
            let mut a = 0;
            self.heap.retain(|_| {
                let a0 = a;
                a += 1;
                shift[a0] < self.h
                // unsafe { *shift.get_unchecked(a0) < self.h }
            });
            /*
            let mut i = 0;
            self.heap.retain(|_| {
                let a0 = a;
                a += 1;
                match keys.get(i) {
                    Some(a) if *a == a0 => {
                        i += 1;
                        true
                    }
                    _ => false,
                }
                /*
                if i < keys.len() && keys[i] == a0 {
                    i += 1;
                    true
                } else {
                    false
                }
                // */
            });
            // */
            /*
            self.heap.retain(|_| {
                let a0 = a;
                a += 1;
                // keys.binary_search(&a0).is_ok()
                shift.contains_key(&a0)
            });
            // */
            assert!(self.heap.len() == keys.len());
            self.h = self.heap.len();
            let dt = now.elapsed().as_secs_f64();
            log::debug!("time (slide): {}", dt);
            shift
        };
        let subst = |cell: &mut _| match cell {
            Cell::Ref(Addr::Heap(v)) => {
                assert!(shift[*v] < old_h);
                *v = shift[*v]
            }
            Cell::Lis(v) => {
                assert!(shift[*v] < old_h);
                *v = shift[*v]
            }
            Cell::Str(v) => {
                assert!(shift[*v] < old_h);
                *v = shift[*v]
            }
            _ => (),
        };
        self.registers.iter_mut().take(noa).for_each(subst);
        self.heap.iter_mut().for_each(subst);
        self.stack.iter_mut().for_each(subst);
        {
            // But this could still work. How slow is it?
            /*
            let mut b = self.b;
            while b != 0 {
                let n = self.stack[b].num().unwrap();
                self.stack[b + 1..]
                    .iter_mut()
                    .take(n)
                    .map(stack::Cell::cell_mut)
                    .map(Option::unwrap)
                    .for_each(subst);
                b = self.stack[b + n + 3].num().unwrap();
            }
            let mut e = self.e;
            while e != 0 {
                let n = self.stack[e + 2].num().unwrap();
                self.stack[e + 3..]
                    .iter_mut()
                    .take(n)
                    .map(stack::Cell::cell_mut)
                    .map(Option::unwrap)
                    .for_each(subst);
                e = self.stack[e].num().unwrap();
            }
            // */
            /*
            let stack = &mut self.stack;
            let (mut b, mut e) = (self.b, self.e);
            iter::from_fn(|| {
                if b != 0 {
                    let n = stack[b].num().unwrap();
                    stack[b + 1..]
                        .iter_mut()
                        .take(n)
                        .map(stack::Cell::cell_mut)
                        .map(Option::unwrap)
                        .for_each(subst);
                    b = stack[b + n + 3].num().unwrap();
                    Some(b)
                } else {
                    None
                }
            })
            .for_each(drop);
            iter::from_fn(|| {
                if e != 0 {
                    let n = stack[e + 2].num().unwrap();
                    stack[e + 3..]
                        .iter_mut()
                        .take(n)
                        .map(stack::Cell::cell_mut)
                        .map(Option::unwrap)
                        .for_each(subst);
                    e = stack[e].num().unwrap();
                    Some(e)
                } else {
                    None
                }
            })
            .for_each(drop);
            // */
        }
        // self.trail.retain(|a| match a {
        //     Addr::Heap(a) => shift.contains_key(a),
        //     _ => true,
        // });
        /*
        let bns: Vec<_> = iter::from_fn({
            let stack = &self.stack;
            let mut b = self.b;
            move || match {
                let b = match b {
                    Some(b) => b,
                    None => return None,
                };
                frames[b]
            } {
                Frame::ChoicePoint { noa, b: b0, .. } => {
                    b = b0;
                    b0
                }
                _ => unreachable!(),
            }
        })
        .collect();
        // */
        //*
        let new_addr = |a| match keys.binary_search(&a) {
            Ok(a) => a,
            Err(a) => a,
        };
        // */
        /*
        let new_addr = |mut a| -> usize {
            // TODO: Verify the beginning.
            match shift.get(&a) {
                Some(a) => return *a,
                None => (), // eprintln!("bad {}", a),
            }
            let i = keys.binary_search(&a).unwrap_err();
            a = if i > 0 { keys[i - 1] } else { 0 };
            match shift.get(&a).cloned() {
                Some(a) => {
                    assert!(a + 1 == i, "{} {}", a, i);
                    a + 1
                }
                None => {
                    assert!(i == 0, "{} {}", a, i);
                    0
                }
            }
        };
        // */
        debug_assert!(self.h == new_addr(old_h));
        let hb = self.hb;
        self.hb = new_addr(hb);
        /*
        if hb == old_h {
            self.hb = self.h;
        } else {
            log::debug!("not good");
            self.hb = new_addr(hb);
        }
        // */
        self.s = 0; // Reset;
        {
            let mut bs = Vec::new();
            let mut b = self.b;
            while let Some(i) = b {
                bs.push(i);
                b = match &mut self.frames[i] {
                    Frame::ChoicePoint { b, h, .. } => {
                        *h = new_addr(*h);
                        *b
                    }
                    _ => unreachable!(),
                }
            }
            bs.reverse();
            let now = Instant::now();
            let (mut tr0, mut tr) = (0, 0);
            for i in bs.into_iter() {
                let tr1 = match &mut self.frames[i] {
                    Frame::ChoicePoint { tr, .. } => tr,
                    _ => unreachable!(),
                };
                for i in tr0..*tr1 {
                    let a = match self.trail[i] {
                        Addr::Heap(a) => match keys.binary_search(&a) {
                            Ok(a) => Addr::Heap(a),
                            Err(_) => continue,
                        },
                        a => a,
                    };
                    self.trail[tr] = a;
                    tr += 1;
                }
                tr0 = *tr1;
                *tr1 = tr;
            }
            {
                let tr1 = self.tr;
                for i in tr0..tr1 {
                    let a = match self.trail[i] {
                        Addr::Heap(a) => match keys.binary_search(&a) {
                            Ok(a) => Addr::Heap(a),
                            Err(_) => continue,
                        },
                        a => a,
                    };
                    self.trail[tr] = a;
                    tr += 1;
                }
                self.trail.truncate(tr);
                self.tr = tr;
            }
            let dt = now.elapsed().as_secs_f64();
            log::debug!("time (trail): {}", dt);
        }
        /*
        if !bns.is_empty() {
            for i in bns.iter().rev().map(|&(b, n)| b + n + 6) {
                let mut h = self.stack[i].num().unwrap();
                h = new_addr(h);
                *self.stack[i].num_mut().unwrap() = h;
            }
            let now = Instant::now();
            let (mut tr0, mut tr) = (0, 0);
            for i in bns.iter().rev().map(|&(b, n)| b + n + 5) {
                let tr1 = self.stack[i].num().unwrap();
                for i in tr0..tr1 {
                    let a = match self.trail[i] {
                        Addr::Heap(a) => match keys.binary_search(&a) {
                            Ok(a) => Addr::Heap(a),
                            Err(_) => continue,
                        },
                        a => a,
                    };
                    self.trail[tr] = a;
                    tr += 1;
                }
                *self.stack[i].num_mut().unwrap() = tr;
                tr0 = tr1;
            }
            {
                let tr1 = self.tr;
                for i in tr0..tr1 {
                    let a = match self.trail[i] {
                        Addr::Heap(a) => match keys.binary_search(&a) {
                            Ok(a) => Addr::Heap(a),
                            Err(_) => continue,
                        },
                        a => a,
                    };
                    self.trail[tr] = a;
                    tr += 1;
                }
                self.trail.truncate(tr);
                self.tr = tr;
            }
            let dt = now.elapsed().as_secs_f64();
            log::debug!("time (trail): {}", dt);
        }
        // */
        /*
        self.trail.iter_mut().for_each(|a| match a {
            Addr::Heap(a) => *a = shift[a],
            // Addr::Heap(a) => {
            //     // eprintln!("tr {} -> {}", *a, shift[a]);
            //     *a = shift[a];
            // }
            _ => (),
        });
        // */
        // eprintln!("Registers: {:?}", self.registers);
        // eprintln!("Heap: {:?} {} {} {}", self.heap, self.s, self.h, self.hb);
        // eprintln!("Stack: {:?} {} {}", self.stack, self.b, self.e);
        // eprintln!("Trail: {:?} {}", self.trail, self.tr);
        // shift.iter().for_each(|(k, v)| eprintln!("{} -> {}", k, v));
        self.g = self.h;
        let dt = trace_now.elapsed().as_secs_f64();
        log::info!("time ({} -> {}): {}", old_h, self.h, dt);
    }

    fn expand(&self, root: &[Addr]) -> Vec<Addr> {
        let ss = |start, size| start..start + size;
        let now = Instant::now();
        let mut pdl = root.to_vec();
        let mut h_visited = vec![false; self.heap.len()];
        let mut rs_visited = HashSet::new();
        let mut reachables = Vec::new();
        while let Some(a0) = pdl.pop() {
            match a0 {
                Addr::Heap(v) => {
                    if h_visited[v] {
                        continue;
                    }
                    h_visited[v] = true;
                }
                a => {
                    if !rs_visited.insert(a) {
                        continue;
                    }
                }
            }
            reachables.push(a0);
            match *self.store(a0) {
                Cell::Ref(a) => pdl.push(a),
                Cell::Con(_) => (),
                Cell::Lis(v) => {
                    let arity = 2;
                    pdl.extend(ss(v, arity).map(Addr::Heap).rev());
                }
                Cell::Str(v) => {
                    let arity = match self.heap[v] {
                        Cell::Fn(ref pi) => pi.arity(),
                        _ => unreachable!(),
                    };
                    pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev());
                }
                Cell::Fn(_) => unreachable!(),
            }
        }
        let dt = now.elapsed().as_secs_f64();
        log::trace!("from root {} reachable(s)", reachables.len());
        log::debug!("time (reachables): {}", dt);
        reachables
    }

    #[cfg(feature = "gc_reset")]
    /// Shorten reference chain.
    fn early_reset(&mut self) {
        // A bit slow but maybe it pays off (~20x more time than simple).
        // TODO: Correctness.
        let ss = |start, size| start..start + size;
        let mut reachables = Vec::new();
        {
            let mut e = self.e;
            while let Some(i) = e {
                let Frame::Environment { ce, n, es, .. } = self.frames[i]
                else { unreachable!() };
                reachables.extend(ss(es, n).map(Addr::Stack).rev());
                e = ce;
            }
            reachables.extend((0..self.noa).map(Addr::Reg).rev());
            reachables.reverse();
            reachables = self.expand(&reachables);
        }
        let mut reachables: HashSet<_> = reachables.into_iter().collect();
        let now = Instant::now();
        // Wrong, how?
        // {
        //     let mut count: usize = 0;
        //     for &a0 in self.trail.iter() {
        //         if reachables.contains(&a0) {
        //             continue;
        //         }
        //         if *self.store(a0) != Cell::Ref(a0) {
        //             // *self.store_mut(a0) = Cell::Ref(a0);
        //             count += 1;
        //         }
        //     }
        //     log::trace!("{} early reset(s)", count);
        // }
        {
            let mut count: usize = 0;
            let mut b = self.b;
            let mut tr = self.tr;
            let mut reachables = reachables.clone();
            let mut visited = HashSet::new();
            let mut pdl = Vec::new();
            while let Some(i) = b {
                let Frame::ChoicePoint { noa, b: pb, tr: tr0, bs, .. } =
                    self.frames[i] else { unreachable!() };
                for &a0 in self.trail[tr0..tr].iter() {
                    if reachables.contains(&a0) {
                        continue;
                    }
                    if *self.store(a0) != Cell::Ref(a0) {
                        // log::trace!("a0 {:?} b {:?} tr {:?}", a0, b, (tr0, tr));
                        *self.store_mut(a0) = Cell::Ref(a0);
                        count += 1;
                    }
                }
                b = pb;
                tr = tr0;
                pdl.clear();
                pdl.extend(ss(bs, noa).map(Addr::Stack).rev());
                while let Some(a0) = pdl.pop() {
                    if !reachables.insert(a0) {
                        continue;
                    }
                    match *self.store(a0) {
                        Cell::Ref(a) => {
                            if a0 == a {
                                continue;
                            }
                            pdl.push(a);
                        }
                        Cell::Con(_) => (),
                        Cell::Lis(v) => {
                            if !visited.insert(a0) {
                                continue;
                            }
                            let arity = 2;
                            pdl.extend(ss(v, arity).map(Addr::Heap).rev());
                        }
                        Cell::Str(v) => {
                            if !visited.insert(a0) {
                                continue;
                            }
                            let Cell::Fn(ref pi) = self.heap[v] else {
                                    unreachable!()
                                };
                            let arity = pi.arity();
                            pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev());
                        }
                        Cell::Fn(_) => unreachable!(),
                    }
                }
            }
            log::trace!("{} early reset(s)", count);
        }
        // {
        //     let mut count: usize = 0;
        //     let mut live = HashSet::new();
        //     let mut b = self.b;
        //     let mut tr = self.tr;
        //     let mut visited = HashSet::new();
        //     let mut pdl = Vec::new();
        //     while let Some(i) = b {
        //         let Frame::ChoicePoint { noa, b: pb, tr: tr0, bs, .. } =
        //             self.frames[i] else { unreachable!() };
        //         live.clear();
        //         live.extend(self.trail[tr0..tr].iter().cloned());
        //         // b = pb;
        //         // tr = tr0;
        //         visited.clear();
        //         pdl.clear();
        //         pdl.extend(ss(bs, noa).map(Addr::Stack).rev());
        //         for a0 in ss(bs, noa).map(Addr::Stack).rev() {
        //             // Simpler?
        //             // if !reachables.contains(&a0) && live.contains(&a0) {
        //             //     if *self.store(a0) != Cell::Ref(a0) {
        //             //         *self.store_mut(a0) = Cell::Ref(a0);
        //             //         count += 1;
        //             //     }
        //             // }
        //             visited.clear();
        //             pdl.clear();
        //             pdl.push(a0);
        //             while let Some(a0) = pdl.pop() {
        //                 if reachables.contains(&a0) {
        //                     continue;
        //                 }
        //                 if live.contains(&a0) {
        //                     if *self.store(a0) != Cell::Ref(a0) {
        //                         // log::trace!("a0 {:?} b {:?} tr {:?}", a0, b, (tr0, tr));
        //                         *self.store_mut(a0) = Cell::Ref(a0);
        //                         count += 1;
        //                     }
        //                     continue;
        //                 }
        //                 match *self.store(a0) {
        //                     Cell::Ref(a) => {
        //                         if a0 == a {
        //                             continue;
        //                         }
        //                         pdl.push(a);
        //                     }
        //                     Cell::Con(_) => (),
        //                     Cell::Lis(v) => {
        //                         if !visited.insert(a0) {
        //                             continue;
        //                         }
        //                         let arity = 2;
        //                         pdl.extend(ss(v, arity).map(Addr::Heap).rev());
        //                     }
        //                     Cell::Str(v) => {
        //                         if !visited.insert(a0) {
        //                             continue;
        //                         }
        //                         let Cell::Fn(ref pi) = self.heap[v] else {
        //                             unreachable!()
        //                         };
        //                         let arity = pi.arity();
        //                         pdl.extend(
        //                             ss(v + 1, arity).map(Addr::Heap).rev(),
        //                         );
        //                     }
        //                     Cell::Fn(_) => unreachable!(),
        //                 }
        //             }
        //         }
        //         b = pb;
        //         tr = tr0;
        //         visited.clear();
        //         pdl.clear();
        //         pdl.extend(ss(bs, noa).map(Addr::Stack).rev());
        //         while let Some(a0) = pdl.pop() {
        //             if !reachables.insert(a0) {
        //                 continue;
        //             }
        //             match *self.store(a0) {
        //                 Cell::Ref(a) => {
        //                     if a0 == a {
        //                         continue;
        //                     }
        //                     pdl.push(a);
        //                 }
        //                 Cell::Con(_) => (),
        //                 Cell::Lis(v) => {
        //                     if !visited.insert(a0) {
        //                         continue;
        //                     }
        //                     let arity = 2;
        //                     pdl.extend(ss(v, arity).map(Addr::Heap).rev());
        //                 }
        //                 Cell::Str(v) => {
        //                     if !visited.insert(a0) {
        //                         continue;
        //                     }
        //                     let Cell::Fn(ref pi) = self.heap[v] else {
        //                             unreachable!()
        //                         };
        //                     let arity = pi.arity();
        //                     pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev());
        //                 }
        //                 Cell::Fn(_) => unreachable!(),
        //             }
        //         }
        //     }
        //     log::trace!("{} early reset(s)", count);
        // }
        let dt = now.elapsed().as_secs_f64();
        log::debug!("time (early reset): {}", dt);
    }

    #[cfg(feature = "gc_chain")]
    /// Shorten reference chain.
    fn chain(&mut self, reachables: Vec<Addr>) {
        // A bit slow but maybe it pays off (~10x more time than simple).
        // TODO: Verify the performance gain.
        // TODO: Is there an issue with shortening reference chain in choice
        // points?
        let now = Instant::now();
        let mut live = HashSet::new();
        live.extend(self.trail.iter().cloned());
        let mut len = 0;
        let mut buffer = Vec::new();
        for mut a0 in reachables
            .into_iter()
            .filter(|&a| !matches!(a, Addr::Reg(_)))
        {
            loop {
                match *self.store(a0) {
                    Cell::Ref(a) if live.contains(&a) => break,
                    Cell::Ref(a) if a != a0 => {
                        buffer.push(a0);
                        a0 = a
                    }
                    _ => break,
                }
            }
            let cell = self.store(a0).clone();
            len += buffer.len();
            buffer
                .drain(..)
                .for_each(|a| *self.store_mut(a) = cell.clone());
        }
        log::trace!("total chain len: {}", len);
        let dt = now.elapsed().as_secs_f64();
        log::debug!("time (chain): {}", dt);
    }

    #[cfg(feature = "gc_sharer")]
    /// Compound term sharing. Only fossilized term can be simplified.
    fn sharer(&mut self, reachables: Vec<Addr>) {
        // Source: https://arxiv.org/abs/1106.1311
        // `reachables` must contain unique addresses.
        // Too slow (~100x more time than simple) due to:
        // - `term_cmp`/`quick_cmp`.
        // -  when there is too many dead trails (stable and sharing).
        //    stable part can be very slow >1min.
        //    sharing part can be very slow >5s.
        // Idea: keep track of unified/identical terms not subject to backtracking.
        // Reset the list on backtracking?
        let ss = |start, size| start..start + size;
        let now = Instant::now();
        let (mut dead, mut live) = (HashSet::new(), HashSet::new());
        live.extend(self.trail.iter().cloned());
        /*
        {
            let mut visited = HashSet::new();
            let mut pdl = Vec::new();
            for &a0 in reachables.iter() {
                if !matches!(*self.store(a0), Cell::Lis(_) | Cell::Str(_)) {
                    continue;
                }
                // if live.contains(&a0) || dead.contains(&a0) {
                //     continue;
                // }
                visited.clear();
                pdl.clear();
                pdl.push(a0);
                while let Some(a0) = pdl.pop() {
                    if live.contains(&a0) {
                        pdl.push(a0);
                        break;
                    }
                    match *self.store(a0) {
                        Cell::Ref(a) if a0 != a => pdl.push(a),
                        Cell::Ref(_) | Cell::Con(_) => (),
                        Cell::Lis(v) => {
                            if !visited.insert(a0) || dead.contains(&a0) {
                                continue;
                            }
                            let arity = 2;
                            pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                        }
                        Cell::Str(v) => {
                            if !visited.insert(a0) || dead.contains(&a0) {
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
                if pdl.is_empty() {
                    dead.insert(a0);
                } else {
                    live.insert(a0);
                }
            }
            // assert!(dead.intersection(&live).next().is_none());
        }
        let (dead, live) = (dead, live);
        // */
        /*
        if false {
            fn liveness(m: &Machine, visited: &mut HashSet<Addr>, live: &mut HashSet<Addr>, a0: Addr) -> bool {
                let ss = |start, size| start..start + size;
                if !visited.insert(a0) {
                    return live.contains(&a0);
                }
                if live.contains(&a0) | match *m.store(a0) {
                    Cell::Ref(a) => liveness(m, visited, live, a),
                    Cell::Con(_) => false,
                    Cell::Lis(v) => {
                        let arity = 2;
                        ss(v, arity).map(Addr::Heap).any(|a| {
                            liveness(m, visited, live, a)
                        })
                    }
                    Cell::Str(v) => {
                        let arity = match m.heap[v] {
                            Cell::Fn(ref pi) => pi.arity(),
                            _ => unreachable!(),
                        };
                        ss(v + 1, arity).map(Addr::Heap).any(|a| {
                            liveness(m, visited, live, a)
                        })
                    }
                    Cell::Fn(_) => unreachable!(),
                } {
                    live.insert(a0);
                    true
                } else {
                    false
                }
            }
            fn deadness(m: &Machine, live: &HashSet<Addr>, visited: &mut HashSet<Addr>, dead: &mut HashSet<Addr>, a0: Addr) -> bool {
                let ss = |start, size| start..start + size;
                if !visited.insert(a0) {
                    return true;
                }
                !live.contains(&a0) && match *m.store(a0) {
                    Cell::Ref(a) => deadness(m, live, visited, dead, a),
                    Cell::Con(_) => true,
                    Cell::Lis(v) => {
                        let arity = 2;
                        let mut d = true;
                        for a in ss(v, arity).map(Addr::Heap) {
                            d &= deadness(m, live, visited, dead, a)
                        }
                        if !live.contains(&a0) && d {
                            dead.insert(a0);
                            true
                        } else {
                            false
                        }
                    }
                    Cell::Str(v) => {
                        let arity = match m.heap[v] {
                            Cell::Fn(ref pi) => pi.arity(),
                            _ => unreachable!(),
                        };
                        let mut d = true;
                        for a in ss(v + 1, arity).map(Addr::Heap) {
                            d &= deadness(m, live, visited, dead, a)
                        }
                        if !live.contains(&a0) && d {
                            dead.insert(a0);
                            true
                        } else {
                            false
                        }
                    }
                    Cell::Fn(_) => unreachable!(),
                }
            }
            for &a0 in reachables.iter() {
                // liveness(self, &mut HashSet::new(), &mut live, a0);
                deadness(self, &live, &mut HashSet::new(), &mut dead, a0);
            }
            reachables
                .iter()
                .filter(|&&a| matches!(self.store(a), Cell::Lis(_) | Cell::Str(_)))
                // .filter(|&a| !live.contains(a))
                // .for_each(|&a| { dead.insert(a); })
                .filter(|&a| !dead.contains(a))
                .for_each(|&a| { live.insert(a); })
        }
        // */
        {
            let mut visited = HashSet::new();
            let mut stack = Vec::new();
            let mut pdl = Vec::new();
            for &a0 in reachables.iter() {
                if !matches!(*self.store(a0), Cell::Lis(_) | Cell::Str(_)) {
                    continue;
                }
                // if live.contains(&a0) || dead.contains(&a0) {
                //     continue;
                // }
                visited.clear();
                stack.clear();
                pdl.clear();
                pdl.push(a0);
                while let Some(a0) = pdl.pop() {
                    if live.contains(&a0) {
                        pdl.push(a0);
                        break;
                    }
                    match *self.store(a0) {
                        Cell::Ref(a) if a0 != a => {
                            pdl.push(a);
                            continue;
                        }
                        Cell::Ref(_) | Cell::Con(_) => (),
                        Cell::Lis(v) => {
                            if !(!visited.insert(a0) || dead.contains(&a0)) {
                                let arity = 2;
                                stack.push((arity - 1, a0));
                                pdl.extend(ss(v, arity).map(Addr::Heap).rev());
                                continue;
                            }
                        }
                        Cell::Str(v) => {
                            if !(!visited.insert(a0) || dead.contains(&a0)) {
                                let arity = match self.heap[v] {
                                    Cell::Fn(ref pi) => pi.arity(),
                                    _ => unreachable!(),
                                };
                                stack.push((arity - 1, a0));
                                pdl.extend(
                                    ss(v + 1, arity).map(Addr::Heap).rev(),
                                );
                                continue;
                            }
                        }
                        Cell::Fn(_) => unreachable!(),
                    }
                    while let Some((arity, _)) = stack.last_mut() {
                        match *arity {
                            0 => {
                                let (_, a) = stack.pop().unwrap();
                                dead.insert(a);
                            }
                            _ => {
                                *arity -= 1;
                                break;
                            }
                        }
                    }
                }
                if pdl.is_empty() {
                    dead.insert(a0);
                } else {
                    live.insert(a0);
                    live.extend(stack.drain(..).map(|(_, a)| a));
                }
                // loop {
                //     match stack.last_mut() {
                //         None => (),
                //         Some((_, count)) => {
                //             if *count == 0 {
                //                 let (a, _) = stack.pop().unwrap();
                //                 if !live.contains(&a) {
                //                     dead.insert(a);
                //                 }
                //                 // assert!(!live.contains(&a));
                //                 // dead.insert(a);
                //                 continue;
                //             } else {
                //                 *count -= 1;
                //             }
                //         }
                //     }
                //     let a = match pdl.pop() {
                //         Some(a0) => self.deref(a0),
                //         None => break,
                //     };
                //     if live.contains(&a) {
                //         stack.iter().for_each(|&(a, _)| {
                //             live.insert(a);
                //         });
                //         // stack.drain(..).for_each(|(a, _)| {
                //         //     live.insert(a);
                //         // });
                //         continue;
                //     }
                //     if dead.contains(&a) {
                //         continue;
                //     }
                //     match *self.store(a) {
                //         Cell::Ref(_) | Cell::Con(_) => (),
                //         // Cell::Ref(_) | Cell::Con(_) => {
                //         //     dead.insert(a);
                //         // }
                //         Cell::Lis(v) => {
                //             let arity = 2;
                //             stack.push((a, arity));
                //             pdl.extend(ss(v, arity).map(Addr::Heap).rev())
                //         }
                //         Cell::Str(v) => {
                //             let arity = match self.heap[v] {
                //                 Cell::Fn(ref pi) => pi.arity(),
                //                 _ => unreachable!(),
                //             };
                //             stack.push((a, arity));
                //             pdl.extend(ss(v + 1, arity).map(Addr::Heap).rev())
                //         }
                //         Cell::Fn(_) => unreachable!(),
                //     }
                // }
                assert!(stack.is_empty());
            }
            // assert!(dead.intersection(&live).next().is_none());
        }
        let (dead, live) = (dead, live);
        let count = reachables
            .iter()
            .filter(|&&a| matches!(*self.store(a), Cell::Lis(_) | Cell::Str(_)))
            .collect::<HashSet<_>>()
            .len();
        log::trace!("{} compound(s)", count);
        log::trace!("trail: {} dead(s) and {} live(s)", dead.len(), live.len());
        let dt = now.elapsed().as_secs_f64();
        log::debug!("time (stable): {}", dt);
        let now = Instant::now();
        // let is_dead: Box<dyn Fn(_) -> _> = if dead.len() < live.len() {
        //     Box::new(|a| dead.contains(&a))
        // } else {
        //     Box::new(|a| !live.contains(&a))
        // };
        // let mut addrs: Vec<_> = reachables
        //     .into_iter()
        //     // .map(|a| self.deref(a))
        //     .filter(|&a| match self.store(a) {
        //         Cell::Lis(_) | Cell::Str(_) => {
        //             // assert!(dead.contains(&a) ^ live.contains(&a));
        //             is_dead(a)
        //         }
        //         Cell::Fn(_) => unreachable!(),
        //         _ => false,
        //     })
        //     .collect();
        let mut addrs: Vec<_> = dead
            .into_iter()
            .filter(|&a| matches!(*self.store(a), Cell::Lis(_) | Cell::Str(_)))
            .collect();
        let mut pdl = Vec::new();
        let mut visited = HashSet::new();
        addrs.sort_unstable_by(|&a0, &a1| {
            // self.quick_cmp(a0, a1).then_with(|| a0.cmp(&a1))
            self.quick_cmp(&mut visited, &mut pdl, a0, a1)
                .then_with(|| match (self.store(a0), self.store(a1)) {
                    (Cell::Lis(v0), Cell::Lis(v1)) => v0.cmp(v1),
                    (Cell::Str(v0), Cell::Str(v1)) => v0.cmp(v1),
                    _ => unreachable!(),
                })
        });
        let mut shared: usize = 0;
        for w in addrs.windows(2) {
            if self.quick_cmp(&mut visited, &mut pdl, w[0], w[1])
                == Ordering::Equal
            {
                let cell = self.store(w[0]).clone();
                *self.store_mut(w[1]) = cell;
                shared += 1;
            }
        }
        log::trace!("{} shared", shared);
        let dt = now.elapsed().as_secs_f64();
        log::debug!("time (sharing): {}", dt);
        // self.graph("/tmp/graph");
    }

    #[cfg(feature = "gc_sharer")]
    fn quick_cmp(
        &self,
        visited: &mut HashSet<(usize, usize)>,
        pdl: &mut Vec<(Addr, Addr)>,
        a0: Addr,
        a1: Addr,
    ) -> Ordering {
        use crate::machine::Pi;
        use prolog::Atom;

        let mut ordering = Ordering::Equal;
        let a0 = self.deref(a0);
        let a1 = self.deref(a1);
        if a0 == a1 {
            return ordering;
        }
        visited.clear();
        pdl.clear();
        pdl.push((a0, a1));
        while let Ordering::Equal = ordering {
            let (d0, d1) = match pdl.pop() {
                Some((a0, a1)) => (self.deref(a0), self.deref(a1)),
                None => break,
            };
            if d0 == d1 {
                continue;
            }
            let cell0 = self.store(d0);
            let cell1 = self.store(d1);
            match (cell0, cell1) {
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
                    let pi0 = match self.heap[v0] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = match self.heap[v1] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        let (atom0, arity0) = pi0.into();
                        let (atom1, arity1) = pi1.into();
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
                        let (atom0, arity0) = pi0.into();
                        let (atom1, arity1) = pi1.into();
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
                        let (atom0, arity0) = pi0.into();
                        let (atom1, arity1) = pi1.into();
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
                (Cell::Fn(_), _) | (_, Cell::Fn(_)) => unreachable!(),
            }
        }
        ordering
    }

    #[allow(dead_code)]
    fn graph(&self, path: &str) {
        use crate::machine::Pi;
        use prolog::{Atom, Constant};
        use std::collections::HashMap;
        use std::fmt::Write as _;
        use std::fs;

        static mut IDX: usize = 0;

        let mut gv = String::new();
        let mut names = HashMap::new();
        let mut id: usize = 0;
        for a0 in (0..self.heap.len()).map(Addr::Heap) {
            // let a = self.deref(a0);
            names.entry(a0).or_insert_with(|| {
                let name = format!("_{}", id);
                id += 1;
                name
            });
        }
        writeln!(gv, "digraph terms {{").unwrap();
        for (idx, a0) in (0..self.heap.len()).map(|i| (i, Addr::Heap(i))) {
            match *self.store(a0) {
                Cell::Ref(a) => {
                    writeln!(gv, "  {}[label=\"{}\"];", idx, names[&a])
                        .unwrap();
                }
                Cell::Con(ref c) => match c {
                    Constant::Number(n) => {
                        writeln!(gv, "  {}[label=\"{}\"];", idx, n).unwrap();
                    }
                    Constant::Atom(s) => {
                        writeln!(gv, "  {}[label=\"{}\"];", idx, s).unwrap();
                    }
                },
                Cell::Lis(v) => {
                    let pi = Pi::from((Atom::from("."), 2));
                    let label = format!("{:?}", pi).escape_debug().to_string();
                    writeln!(gv, "  {} [label=\"{}\"];", idx, label).unwrap();
                    write!(gv, "  {} -> {{", idx).unwrap();
                    for idx in (v..).take(pi.arity()) {
                        write!(gv, " {}", idx).unwrap();
                    }
                    writeln!(gv, " }}").unwrap();
                }
                Cell::Str(v) => {
                    let Cell::Fn(ref pi) = self.heap[v] else {
                        unreachable!()
                    };
                    let label = format!("{:?}", pi).escape_debug().to_string();
                    writeln!(gv, "  {} [label=\"{}\"];", idx, label).unwrap();
                    write!(gv, "  {} -> {{", idx).unwrap();
                    for idx in (v + 1..).take(pi.arity()) {
                        write!(gv, " {}", idx).unwrap();
                    }
                    writeln!(gv, " }}").unwrap();
                }
                Cell::Fn(_) => continue,
            }
        }
        writeln!(gv, "}}").unwrap();

        unsafe {
            fs::write(format!("{}_{}.gv", path, IDX), gv).unwrap();
            IDX += 1
        }
    }

    #[allow(dead_code)]
    fn create_image(&self, path: &str, addrs: HashSet<usize>) {
        use std::fs;

        let mut svg = String::new();
        let c = 20;
        let s = (self.h as f64).sqrt().round() as usize;
        svg.push_str(&format!(
"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>
<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\"
    \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">
<svg width=\"{}\" height=\"{}\" style=\"background-color:black\" xmlns=\"http://www.w3.org/2000/svg\"
    xmlns:xlink=\"http://www.w3.org/1999/xlink\">\n", (s + 10) * c, (s + 10) * c)
        );

        for a in 0..self.h {
            let (x, y) = ((a % s) * c, (a / s) * c);
            let (r, g, b) = if addrs.contains(&a) {
                (0, 255, 0)
            } else {
                (255, 0, 0)
            };
            svg.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" style=\"fill:rgb({},{},{});stroke:rgb(0,0,0)\" />\n", x, y, c, c, r, g, b));
            /*
            use prolog::Constant;

            let a = self.deref(Addr::Heap(a));
            let text = match self.store(a) {
                Cell::Ref(a) => match a {
                    Addr::Reg(i) => format!("{}r", i),
                    Addr::Heap(v) => format!("{}h", v),
                    Addr::Stack(i) => format!("{}s", i),
                }
                Cell::Con(c) => match c {
                    Constant::Number(n) => format!("{}", n),
                    Constant::Atom(s) => format!("{}", s),
                }
                Cell::Lis(_) => format!("'.'/2"),
                Cell::Str(a) => match self.heap[*a] {
                    Cell::Fn(ref pi) => format!("{:?}s", pi),
                    _ => unreachable!(),
                }
                Cell::Fn(pi) => format!("{:?}", pi),
            };
            svg.push_str(&format!("<text x=\"{}\" y=\"{}\" fill=\"white\">{}</text>\n", x, y, text));
            // */
        }
        svg.push_str("</svg>");
        fs::write(path, svg).unwrap();
    }
}
