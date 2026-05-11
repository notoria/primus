use log;
use prolog::{Atom, Constant, Float, Integer, Num, Number};

mod compiler;
mod error;
mod stream;
mod term;

use crate::instructions::Instr;
use crate::machine::{Addr, Cell, Machine, Pi};
use crate::stack::Frame;

use std::cmp::Ordering;
use std::mem;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use std::sync::atomic::Ordering as AtomicOrdering;

impl Machine {
    pub(super) fn meta_call(&mut self, mut pi: Pi) -> Result<Pi, Cell> {
        // Meta-predicates `call/N` and `$exec/N`.
        loop {
            match (&**pi.name(), pi.arity()) {
                ("call", arity) if arity > 0 => self.b0 = self.b,
                ("$exec", arity) if arity > 0 => (),
                _ => break,
            }
            let n = pi.arity() - 1;
            let a = self.deref(Addr::Reg(0));
            let cell = self.store(a).clone();
            let (atom, arity) = match cell {
                Cell::Ref(_) => return Err(self.instantiation_error(pi)),
                Cell::Con(Constant::Atom(ref atom)) => (Atom::clone(atom), 0),
                culprit @ Cell::Con(_) => {
                    let ty = Constant::Atom(Atom::from("callable"));
                    return Err(self.type_error(ty, culprit, pi));
                }
                Cell::Lis(_) => (Atom::from("."), 2),
                Cell::Str(a) => {
                    // let pi = self.heap[a].functor().unwrap();
                    // pi.clone().into()
                    let Cell::Fn(pi) = &self.heap[a] else { unreachable!() };
                    pi.clone().into()
                }
                Cell::Fn(_) => unreachable!(),
            };
            if arity + n > self.registers.len() {
                let flag = Constant::Atom(Atom::from("max_arity"));
                return Err(self.representation_error(flag, pi.clone()));
            }
            if n > 0 {
                if arity == 0 {
                    // Left shift.
                    self.registers[..n + 1].rotate_left(1);
                } else if arity > 1 {
                    // Right Shift.
                    let shift = arity - 1;
                    // self.registers[1..n + 1 + shift].rotate_right(shift);
                    self.registers[1..][..n + shift].rotate_right(shift);
                }
            }
            match cell {
                Cell::Con(Constant::Atom(_)) => (),
                Cell::Lis(a) => {
                    // UnifyVariable, Read mode.
                    self.registers[..arity]
                        .clone_from_slice(&self.heap[a..][..arity]);
                }
                Cell::Str(a) => {
                    // UnifyVariable, Read mode.
                    self.registers[..arity]
                        .clone_from_slice(&self.heap[a + 1..][..arity]);
                }
                _ => unreachable!(),
            }
            pi = Pi::from((atom, arity + n));
        }
        Ok(pi)
    }

    pub(super) fn code_pi(&self, p0: usize) -> Option<Pi> {
        use crate::instructions::{Choice, Control};

        if p0 >= self.code.len() {
            return None;
        }
        match self
            .pi_code
            .iter()
            .filter(|&(_, &p)| p <= p0)
            .max_by_key(|&(_, p)| p)
            .map(|(pi, &p)| (pi.clone(), p))
        {
            // Some((pi, _)) => pi,
            Some((pi, mut p)) => {
                let p1 = p;
                let mut exit = 0;
                for instr in self.code[p1..].iter() {
                    match instr {
                        Instr::Control(
                            Control::Execute(_) | Control::Proceed,
                        ) if exit == 0 => break,
                        Instr::Choice(Choice::TryMeElse(_)) => exit += 1,
                        Instr::Choice(Choice::TrustMe) => exit -= 1,
                        _ => (),
                    }
                    p += 1;
                    if p >= p0 {
                        return Some(pi);
                    }
                }
                None
            }
            None => None,
        }
    }

    #[cfg(feature = "memory")]
    pub(crate) fn control_memory(&mut self, instr: Instr) -> Instr {
        use crate::instructions::{Choice, Control, Set, Unify};
        use std::cmp;

        // It is at least half full and at most a quart full.
        let reserve = self.registers.len();
        let oom = match instr {
            Instr::Set(Set::Void(n)) | Instr::Unify(Unify::Void(n)) => {
                let reserve = reserve + cmp::max(n, reserve);
                self.heap.try_reserve(reserve).is_err()
            }
            Instr::Put(_) | Instr::Get(_) | Instr::Set(_) | Instr::Unify(_) => {
                self.heap.try_reserve(2 * reserve).is_err()
            }
            Instr::Control(Control::Allocate(n)) => {
                self.frames.try_reserve(reserve).is_err() || {
                    let reserve = reserve + cmp::max(n, reserve);
                    self.stack.try_reserve(reserve).is_err()
                }
            }
            Instr::Choice(Choice::TryMeElse(_) | Choice::Try(_)) => {
                self.frames.try_reserve(reserve).is_err()
                    || self.stack.try_reserve(2 * reserve).is_err()
            }
            _ => false,
        };
        if oom && self.ball.is_empty() {
            let pi = match self.code_pi(self.p) {
                Some(pi) => pi,
                None => Pi::from((Atom::from("call"), 1)),
            };
            let cell = self.memory_error(false, pi);
            self.registers[0] = cell;
            Instr::from(Control::Execute(Pi::from((Atom::from("throw"), 1))))
        } else {
            instr
        }
    }

    pub(crate) fn call(&mut self, mut pi: Pi) {
        {
            let reserve = self.registers.len().pow(2);
            {
                let len = self.heap.len();
                let cap = self.heap.capacity();
                if cap > reserve && 4 * len < cap {
                    self.heap.shrink_to(4 * len);
                }
            }
            {
                let len = self.frames.len();
                let cap = self.frames.capacity();
                if cap > reserve && 2 * len < cap {
                    self.frames.shrink_to(2 * len);
                }
            }
            {
                let len = self.stack.len();
                let cap = self.stack.capacity();
                if cap > reserve && 2 * len < cap {
                    self.stack.shrink_to(2 * len);
                }
            }
            {
                let len = self.trail.len();
                let cap = self.trail.capacity();
                if cap > reserve && 2 * len < cap {
                    self.trail.shrink_to(2 * len);
                }
            }
        }
        #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
        if self.interrupt.load(AtomicOrdering::SeqCst) && self.ball.is_empty() {
            let cell = self.interruption_error(pi);
            self.registers[0] = cell;
            pi = Pi::from((Atom::from("throw"), 1));
        }
        let p = self.p;
        // Prematurely but OK.
        // Either the new P is useless because of CODE.
        // Or it is the correct continuation like `true/0`.
        // Proceed
        self.p = self.cp;
        /*
        match self.predicate_address(&pi) {
            Some(Pr::Extrinsic(p, noa)) => {
                self.noa;
                self.p = p
            }
            Some(Pr::Intrinsic(f, noa)) => {
                self.noa;
                self.p = self.cp;
                f(self)
            }
            None => {
                let throw = Pi::from((Atom::from("throw"), 1));
                match self.predicate_address(&throw) {
                    Some(_p) => {
                        let category = Constant::Atom(Atom::from("procedure"));
                        let culprit;
                        let c0 = Cell::Con(Constant::Atom(Atom::from(s)));
                        let num = Num::from(Number::from(arity));
                        let c1 = Cell::Con(Constant::Number(num));
                        let fn0 = Cell::Fn(Pi::from((Atom::from("/"), 2)));

                        let h = self.h;
                        culprit = Cell::Str(h + 1);
                        // PutStructure
                        self.heap.push(culprit.clone()); // (/)/2
                        self.heap.push(fn0);
                        self.h += 2;
                        // PutConstant
                        self.heap.push(c0);
                        self.heap.push(c1);
                        self.h += 2;

                        pi = match self.code_pi(p) {
                            Some(pi) => pi,
                            None => Pi::from((Atom::from("call"), 1)),
                        };
                        let cell = self.existence_error(category, culprit, pi);
                        self.registers[0] = cell;

                        pi = throw;
                        self.noa = pi.arity();
                        self.p = _p;
                    }
                    None => panic!("throw/1 isn't defined. Found: {:?}", pi),
                }
            }
        }
        // */
        loop {
            self.noa = pi.arity();
            match (&**pi.name(), pi.arity()) {
                ("$info", 0) => {
                    eprintln!("size of `Addr`: {}", mem::size_of::<Addr>());
                    eprintln!("size of `Cell`: {}", mem::size_of::<Cell>());
                    eprintln!("size of `Instr`: {}", mem::size_of::<Instr>());
                    eprintln!("size of `Pi`: {}", mem::size_of::<Pi>());
                    /*
                    eprintln!(
                        "size of `Pr`: {}",
                        mem::size_of::<crate::instructions::Pr>()
                    );
                    eprintln!(
                        "size of ``: {}",
                        mem::size_of::<(usize, crate::instructions::Pr, usize)>(
                        )
                    );
                    // */
                    eprintln!(
                        "size of `Put`: {}",
                        mem::size_of::<crate::instructions::Put>()
                    );
                    eprintln!(
                        "size of `Get`: {}",
                        mem::size_of::<crate::instructions::Get>()
                    );
                    eprintln!(
                        "size of `Set`: {}",
                        mem::size_of::<crate::instructions::Set>()
                    );
                    eprintln!(
                        "size of `Unify`: {}",
                        mem::size_of::<crate::instructions::Unify>()
                    );
                    eprintln!(
                        "size of `Control`: {}",
                        mem::size_of::<crate::instructions::Control>()
                    );
                    eprintln!(
                        "size of `Choice`: {}",
                        mem::size_of::<crate::instructions::Choice>()
                    );
                    eprintln!(
                        "size of `Indexing`: {}",
                        mem::size_of::<crate::instructions::Indexing>()
                    );
                    eprintln!(
                        "size of `Cut`: {}",
                        mem::size_of::<crate::instructions::Cut>()
                    );
                }
                ("$mem", 0) => {
                    eprintln!("registers: {:?}", self.registers,);
                    eprintln!(
                        "heap: {} {} {} {:?}",
                        self.h,
                        self.heap.len(),
                        self.heap.capacity(),
                        self.heap
                    );
                    eprintln!(
                        "frames: {:?} {:?} {} {} {:?}",
                        self.b,
                        self.e,
                        self.frames.len(),
                        self.frames.capacity(),
                        self.frames
                    );
                    eprintln!(
                        "stack: {:?} {:?} {} {} {:?}",
                        self.b,
                        self.e,
                        self.stack.len(),
                        self.stack.capacity(),
                        self.stack
                    );
                    eprintln!(
                        "trail: {} {} {} {:?}",
                        self.tr,
                        self.trail.len(),
                        self.trail.capacity(),
                        self.trail
                    );
                    self.registers = self.registers.clone();
                    self.heap = self.heap.clone();
                    self.frames = self.frames.clone();
                    self.stack = self.stack.clone();
                    self.trail = self.trail.clone();

                    eprintln!(
                        "istorage: {} {} {:?}",
                        self.istorage.len(),
                        self.istorage.capacity(),
                        self.istorage
                    );
                    eprintln!(
                        "ball: {} {} {:?}",
                        self.ball.len(),
                        self.ball.capacity(),
                        self.ball
                    );
                }
                ("$machine", 0) => eprintln!("{:#?}", self),
                // TODO: Move this.
                ("$b", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let b = match self.b {
                            Some(b) => b as isize,
                            None => -1,
                        };
                        let num = Num::from(Number::from(b));
                        let constant = Constant::Number(num);
                        self.registers[1] = Cell::Con(constant);

                        self.unify(a0, Addr::Reg(1));
                    } else {
                        let b = match self.store(a0) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => n.to_usize(),
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        };
                        self.b = b;
                        match self.b {
                            None => self.hb = 0,
                            Some(i) => {
                                // From wamerratum.txt
                                let hb = match self.frames[i] {
                                    Frame::ChoicePoint { h, .. } => h,
                                    _ => unreachable!(),
                                };
                                self.hb = hb
                            }
                        }
                        match self.b.cmp(&self.e) {
                            Ordering::Less => {
                                let i = self.e.unwrap();
                                let (n, es) = match self.frames[i] {
                                    Frame::Environment { n, es, .. } => (n, es),
                                    _ => unreachable!(),
                                };
                                self.stack.truncate(es + n);
                                self.frames.truncate(i + 1);
                            }
                            Ordering::Greater => {
                                let i = self.b.unwrap();
                                let (noa, bs) = match self.frames[i] {
                                    Frame::ChoicePoint { noa, bs, .. } => {
                                        (noa, bs)
                                    }
                                    _ => unreachable!(),
                                };
                                self.stack.truncate(bs + noa);
                                self.frames.truncate(i + 1);
                            }
                            Ordering::Equal => (),
                        }
                        self.tidy_trail()
                    }
                }
                ("$b0", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let b0 = match self.b0 {
                            Some(b0) => b0 as isize,
                            None => -1,
                        };
                        let num = Num::from(Number::from(b0));
                        let constant = Constant::Number(num);
                        self.registers[1] = Cell::Con(constant);

                        self.unify(a0, Addr::Reg(1));
                    } else {
                        let b0 = match self.store(a0) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => n.to_usize(),
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        };
                        self.b0 = b0;
                    }
                }
                // Control.
                ("fail" | "false", 0) => self.fail = true,
                ("call" | "$exec", arity) if arity > 0 => {
                    log::trace!("{:?}: {:?}", pi, &self.registers[..arity]);
                    pi = match self.meta_call(pi) {
                        Ok(pi) => pi,
                        Err(cell) => {
                            self.registers[0] = cell;
                            Pi::from((Atom::from("throw"), 1))
                        }
                    };
                    let arity = pi.arity();
                    log::trace!("{:?}: {:?}", pi, &self.registers[..arity]);
                    continue;
                }
                ("call_copy", arity) if arity > 0 => {
                    let cell = self.copy_term(false, Addr::Reg(0));
                    self.registers[0] = cell;
                    log::trace!("{:?}: {:?}", pi, &self.registers[..arity]);
                    pi = Pi::from((Atom::from("call"), arity));
                    pi = match self.meta_call(pi) {
                        Ok(pi) => pi,
                        Err(cell) => {
                            self.registers[0] = cell;
                            Pi::from((Atom::from("throw"), 1))
                        }
                    };
                    let arity = pi.arity();
                    log::trace!("{:?}: {:?}", pi, &self.registers[..arity]);
                    continue;
                }
                // Prolog term types.
                ("$variable", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    self.fail = !self.is_unbound(a0);
                }
                ("$atomic", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Con(_) => (),
                        _ => self.fail = true,
                    }
                }
                ("$compound", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Lis(_) | Cell::Str(_) => (),
                        _ => self.fail = true,
                    }
                }
                ("$nonvariable", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    self.fail = self.is_unbound(a0);
                }
                ("$acyclic", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    self.fail = !self.term_acyclic(a0)
                }
                ("ground", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    self.fail = !self.term_ground(a0);
                }
                // Term Variables.
                ("$term_variables", 2) => {
                    let addrs: Vec<_> = self
                        .term_variables(Addr::Reg(0))
                        .into_iter()
                        .map(|addr| match self.deref(addr) {
                            a0 @ Addr::Stack(_) => {
                                let h = self.h;
                                let a = Addr::Heap(h);
                                self.heap.push(Cell::Ref(a));
                                self.h += 1;
                                self.unify(a, a0);
                                a
                            }
                            a => a,
                        })
                        .collect();
                    let reserve = self.registers.len() + 2 * addrs.len();
                    if self.heap.try_reserve(reserve).is_err() {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                    for addr in addrs.into_iter().rev() {
                        let h = self.h;
                        self.heap.push(Cell::Ref(addr));
                        self.heap.push(list);
                        self.h += 2;

                        list = Cell::Lis(h);
                    }

                    self.registers[2] = list;
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                // Term Cycles.
                ("$term_cycles", 2) => {
                    let addrs = self.term_cycles(Addr::Reg(0));
                    let reserve = self.registers.len() + 2 * addrs.len();
                    if self.heap.try_reserve(reserve).is_err() {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                    for a in addrs.into_iter().rev() {
                        let cell = self.store(a).clone();
                        let h = self.h;
                        self.heap.push(cell);
                        self.heap.push(list);
                        self.h += 2;

                        list = Cell::Lis(h);
                    }

                    self.registers[2] = list;
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                // Term comparison.
                // ("dif", 2) => {
                //     let a0 = self.deref(Addr::Reg(0));
                //     let a1 = self.deref(Addr::Reg(1));
                //     match self.term_lcmp(a0, a1) {
                //         (Some(equal), _) => self.fail = equal,
                //         (None, _) => {
                //             let tr = self.tr;
                //             let b = self.b;
                //             let bs = b;
                //             self.frames.push(Frame::ChoicePoint { });
                //             self.unify(a0, a1);
                //             self.b = b;
                //             if !self.fail {
                //                 let cell = self.instantiation_error(pi);
                //                 self.registers[0] = cell;
                //                 pi = Pi::from((Atom::from("throw"), 1));
                //                 continue;
                //             }
                //             self.unwind_trail(tr, self.tr);
                //             self.trail.truncate(tr);
                //             self.tr = tr;
                //             self.fail = false;
                //         }
                //     };
                // }
                ("@<", 2) => {
                    match self.term_lcmp(Addr::Reg(0), Addr::Reg(1)) {
                        (_, Some(ordering)) => {
                            self.fail = ordering != Ordering::Less
                        }
                        (_, None) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                }
                ("@=<", 2) => {
                    match self.term_lcmp(Addr::Reg(0), Addr::Reg(1)) {
                        (_, Some(ordering)) => {
                            self.fail = ordering == Ordering::Greater
                        }
                        (_, None) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                }
                ("@=", 2) => {
                    match self.term_lcmp(Addr::Reg(0), Addr::Reg(1)) {
                        (Some(equal), _) => self.fail = !equal,
                        (None, _) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                }
                ("@>=", 2) => {
                    match self.term_lcmp(Addr::Reg(0), Addr::Reg(1)) {
                        (_, Some(ordering)) => {
                            self.fail = ordering == Ordering::Less
                        }
                        (_, None) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                }
                ("@>", 2) => {
                    match self.term_lcmp(Addr::Reg(0), Addr::Reg(1)) {
                        (_, Some(ordering)) => {
                            self.fail = ordering == Ordering::Less
                        }
                        (_, None) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                }
                ("@\\=", 2) => {
                    match self.term_lcmp(Addr::Reg(0), Addr::Reg(1)) {
                        (Some(equal), _) => self.fail = equal,
                        (None, _) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                }
                ("==", 2) => {
                    let ordering = self.term_cmp(Addr::Reg(0), Addr::Reg(1));
                    self.fail = ordering != Ordering::Equal
                }
                ("\\==", 2) => {
                    let ordering = self.term_cmp(Addr::Reg(0), Addr::Reg(1));
                    self.fail = ordering == Ordering::Equal
                }
                ("$tcmp", 5) => {
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let ordering = self.term_cmp(a1, a2);
                    let (atom, min, max) = match ordering {
                        Ordering::Less => (Atom::from("<"), a1, a2),
                        Ordering::Equal => (Atom::from("="), a1, a2), // Stable.
                        Ordering::Greater => (Atom::from(">"), a2, a1),
                    };
                    let constant = Constant::Atom(atom);
                    let data = [
                        (Addr::Reg(0), Cell::Con(constant)),
                        (Addr::Reg(3), self.store(min).clone()),
                        (Addr::Reg(4), self.store(max).clone()),
                    ];
                    for (addr, cell) in data {
                        self.registers[5] = cell;
                        self.unify(addr, Addr::Reg(5));
                        if self.fail {
                            break;
                        }
                    }
                }
                ("$lcmp", 5) => {
                    pi = match self.code_pi(p) {
                        Some(pi) => pi,
                        None => pi,
                    };
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let ordering = match self.term_lcmp(a1, a2) {
                        (_, Some(ordering)) => ordering,
                        (_, None) => {
                            let cell = self.instantiation_error(pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                    };
                    let (atom, min, max) = match ordering {
                        Ordering::Less => (Atom::from("<"), a1, a2),
                        Ordering::Equal => (Atom::from("="), a1, a2), // Stable.
                        Ordering::Greater => (Atom::from(">"), a2, a1),
                    };
                    let constant = Constant::Atom(atom);
                    let data = [
                        (Addr::Reg(0), Cell::Con(constant)),
                        (Addr::Reg(3), self.store(min).clone()),
                        (Addr::Reg(4), self.store(max).clone()),
                    ];
                    for (addr, cell) in data {
                        self.registers[5] = cell;
                        self.unify(addr, Addr::Reg(5));
                        if self.fail {
                            break;
                        }
                    }
                }
                ("term_variant", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    self.fail = !self.term_variant(a0, a1)
                }
                ("$terms_sorted", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let (rev, dedup) = match *self.store(a0) {
                        Cell::Con(Constant::Atom(ref s)) => {
                            // match &**s {
                            //     "@<" | "@=<" | "@>=" | "@>" => (),
                            //     _ => unreachable!(),
                            // }
                            // (!s.contains('<'), !s.contains('='))
                            match &**s {
                                "@<" => (false, true),
                                "@=<" => (false, false),
                                "@>=" => (true, false),
                                "@>" => (true, true),
                                _ => unreachable!(),
                            }
                        }
                        _ => unreachable!(),
                    };
                    let mut addrs = {
                        let mut a = a1;
                        let mut addrs = Vec::new();
                        loop {
                            match *self.store(a) {
                                Cell::Con(Constant::Atom(ref s))
                                    if &**s == "[]" =>
                                {
                                    break
                                }
                                Cell::Lis(v) => {
                                    addrs.push(self.deref(Addr::Heap(v)));
                                    a = self.deref(Addr::Heap(v + 1))
                                }
                                _ => unreachable!(),
                            }
                        }
                        addrs
                    };
                    addrs.sort_unstable_by(|&a0: &_, &a1: &_| {
                        self.term_cmp(a0, a1).then(a0.cmp(&a1))
                    });
                    if dedup {
                        addrs.dedup_by(|&mut a0, &mut a1| {
                            self.term_cmp(a0, a1) == Ordering::Equal
                        })
                    }
                    if rev {
                        addrs.reverse();
                    }
                    let reserve = self.registers.len() + 2 * addrs.len();
                    if self.heap.try_reserve(reserve).is_err() {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                    for addr in addrs.into_iter().rev() {
                        let cell = self.store(addr).clone();
                        let h = self.h;
                        self.heap.push(cell);
                        self.heap.push(list);
                        self.h += 2;

                        list = Cell::Lis(h);
                    }
                    self.registers[3] = list;
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                ("$terms_uniques", 2) => {
                    let addrs = self.terms_uniques(Addr::Reg(0));
                    let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                    for a in addrs.into_iter().rev() {
                        let h = self.h;
                        let cell = self.store(a).clone();
                        self.heap.push(cell);
                        self.heap.push(list);
                        self.h += 2;

                        list = Cell::Lis(h);
                    }
                    self.registers[2] = list;
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                // Types.
                ("$atom", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Ref(_) => unreachable!(),
                        Cell::Con(Constant::Atom(_)) => (),
                        Cell::Fn(_) => unreachable!(),
                        _ => self.fail = true,
                    }
                }
                ("$number", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Ref(_) => unreachable!(),
                        Cell::Con(Constant::Number(_)) => (),
                        Cell::Fn(_) => unreachable!(),
                        _ => self.fail = true,
                    }
                }
                ("$integer", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Ref(_) => unreachable!(),
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(_) => (),
                            _ => self.fail = true,
                        },
                        Cell::Fn(_) => unreachable!(),
                        _ => self.fail = true,
                    }
                }
                ("$rational", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Ref(_) => unreachable!(),
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Ratio(_) => (),
                            _ => self.fail = true,
                        },
                        Cell::Fn(_) => unreachable!(),
                        _ => self.fail = true,
                    }
                }
                ("$float", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    match self.store(a0) {
                        Cell::Ref(_) => unreachable!(),
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Float(_) => (),
                            _ => self.fail = true,
                        },
                        Cell::Fn(_) => unreachable!(),
                        _ => self.fail = true,
                    }
                }
                // Compound term manipulation.
                ("$arg", 4) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let a3 = self.deref(Addr::Reg(3));
                    let n = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => {
                                let _ = n.signum().to_usize().unwrap();
                                if let Some(n) = n.to_usize() {
                                    n
                                } else {
                                    self.fail = true;
                                    break;
                                }
                            }
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let a = match *self.store(a2) {
                        Cell::Str(a) => {
                            if let Cell::Fn(pi) = &self.heap[a] {
                                if n >= pi.arity() {
                                    self.fail = true;
                                    break;
                                }
                                a + 1 + n
                            } else {
                                unreachable!()
                            }
                        }
                        Cell::Lis(a) => {
                            if n >= 2 {
                                self.fail = true;
                                break;
                            }
                            a + n
                        }
                        _ => unreachable!(),
                    };

                    match self.store(a0) {
                        Cell::Con(Constant::Atom(atom)) => match &**atom {
                            "unify" => self.unify(Addr::Reg(3), Addr::Heap(a)),
                            "set" => match self.store(a3).clone() {
                                cell @ Cell::Ref(_) => match a3 {
                                    // Really?
                                    Addr::Reg(_) => self.heap[a] = cell,
                                    Addr::Heap(_) => self.heap[a] = cell,
                                    Addr::Stack(_) => {
                                        let h = self.h;
                                        let cell = Cell::Ref(Addr::Heap(h));
                                        self.heap.push(cell.clone());
                                        self.h += 1;
                                        self.unify(a3, Addr::Heap(h));
                                        self.heap[a] = cell
                                    }
                                },
                                Cell::Fn(_) => unreachable!(),
                                cell => self.heap[a] = cell,
                            },
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }
                }
                ("$functor", 3) => {
                    pi = Pi::from((Atom::from("functor"), 3));
                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let a1 = self.deref(Addr::Reg(1));
                        let a2 = self.deref(Addr::Reg(2));
                        let arity = match self.store(a2) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => {
                                    let _ = n.signum().to_usize().unwrap();
                                    match n.to_isize() {
                                        Some(n) => n as usize,
                                        None => {
                                            let cell =
                                                self.memory_error(true, pi);
                                            self.registers[0] = cell;
                                            pi = Pi::from((
                                                Atom::from("throw"),
                                                1,
                                            ));
                                            continue;
                                        }
                                    }
                                }
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        };
                        let reserve = self.registers.len() + 2 + arity;
                        if self.heap.try_reserve(reserve).is_err() {
                            let cell = self.memory_error(false, pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                        match self.store(a1) {
                            Cell::Con(_) if arity == 0 => {
                                self.registers[3] = Cell::Ref(a1)
                            }
                            Cell::Con(Constant::Atom(atom)) => {
                                if &**atom == "." && arity == 2 {
                                    // SetVoid
                                    let h = self.h;
                                    self.heap.extend(
                                        (0..arity).map(|i| {
                                            Cell::Ref(Addr::Heap(h + i))
                                        }),
                                    );
                                    self.h += arity;

                                    // PutList
                                    self.registers[3] = Cell::Lis(h);
                                } else {
                                    // PutStructure
                                    let h = self.h;
                                    let pi0 =
                                        Pi::from((Atom::clone(atom), arity));
                                    let cell = Cell::Str(h + 1);
                                    self.heap.push(cell.clone());
                                    self.heap.push(Cell::Fn(pi0));
                                    self.h += 2;
                                    // SetVoid
                                    let h = self.h;
                                    self.heap.extend(
                                        (0..arity).map(|i| {
                                            Cell::Ref(Addr::Heap(h + i))
                                        }),
                                    );
                                    self.h += arity;

                                    self.registers[3] = cell;
                                }
                            }
                            _ => unreachable!(),
                        }
                        self.unify(a0, Addr::Reg(3));
                    } else if let Cell::Str(a) = *self.store(a0) {
                        if let Cell::Fn(ref pi) = self.heap[a] {
                            let (atom, arity) = pi.clone().into();
                            let constant = Constant::Atom(atom);
                            self.registers[3] = Cell::Con(constant);
                            self.unify(Addr::Reg(1), Addr::Reg(3));
                            if self.fail {
                                break;
                            }
                            let num = Num::from(Number::from(arity));
                            let constant = Constant::Number(num);
                            self.registers[3] = Cell::Con(constant);
                            self.unify(Addr::Reg(2), Addr::Reg(3));
                        } else {
                            unreachable!()
                        }
                    } else if let Cell::Lis(_) = self.store(a0) {
                        let atom = Atom::from(".");
                        let arity = 2;

                        let constant = Constant::Atom(atom);
                        self.registers[3] = Cell::Con(constant);
                        self.unify(Addr::Reg(1), Addr::Reg(3));
                        if self.fail {
                            break;
                        }
                        let num = Num::from(Number::from(arity));
                        let constant = Constant::Number(num);
                        self.registers[3] = Cell::Con(constant);
                        self.unify(Addr::Reg(2), Addr::Reg(3));
                    } else if let Cell::Con(_) = self.store(a0) {
                        self.unify(Addr::Reg(0), Addr::Reg(1));
                        if self.fail {
                            break;
                        }
                        let num = Num::from(Number::from(0));
                        let constant = Constant::Number(num);
                        self.registers[3] = Cell::Con(constant);
                        self.unify(Addr::Reg(2), Addr::Reg(3));
                    } else {
                        unreachable!()
                    }
                }
                ("$univ", 5) => {
                    let a0 = self.deref(Addr::Reg(0)); // T
                    let a1 = self.deref(Addr::Reg(1)); // N
                    let a2 = self.deref(Addr::Reg(2)); // A
                    let a3 = self.deref(Addr::Reg(3)); // As0
                    let a4 = self.deref(Addr::Reg(4)); // As
                    if self.is_unbound(a0) {
                        let arity = match self.store(a2) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => n.to_usize().unwrap(),
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        };
                        let name = match self.store(a1).clone() {
                            Cell::Con(constant @ Constant::Number(_)) => {
                                if arity > 0 {
                                    self.fail = true;
                                    break;
                                }
                                constant
                            }
                            Cell::Con(constant @ Constant::Atom(_)) => constant,
                            _ => unreachable!(),
                        };
                        let (addrs, tail) = {
                            let (mut addrs, mut a) = (Vec::new(), a3);
                            if addrs.try_reserve(arity).is_err() {
                                let cell = self.memory_error(false, pi);
                                self.registers[0] = cell;
                                pi = Pi::from((Atom::from("throw"), 1));
                                continue;
                            }
                            for _ in 0..arity {
                                match *self.store(a) {
                                    Cell::Lis(v) => {
                                        a = self.deref(Addr::Heap(v));
                                        addrs.push(a);
                                        a = self.deref(Addr::Heap(v + 1))
                                    }
                                    Cell::Fn(_) => unreachable!(),
                                    _ => break,
                                }
                            }
                            match self.store(a) {
                                Cell::Ref(_) if addrs.len() < arity => {
                                    let h = self.h;
                                    self.registers[5] = Cell::Lis(h);
                                    self.unify(a, Addr::Reg(5));
                                    debug_assert!(!self.fail);
                                    loop {
                                        let h = self.h;
                                        a = Addr::Heap(h);
                                        self.heap.push(Cell::Ref(a));
                                        self.h += 1;

                                        addrs.push(a);
                                        if addrs.len() >= arity {
                                            a = Addr::Heap(h + 1);
                                            self.heap.push(Cell::Ref(a));
                                            self.h += 1;
                                            break;
                                        }
                                        self.heap.push(Cell::Lis(h + 2));
                                        self.h += 1;
                                    }
                                }
                                Cell::Fn(_) => unreachable!(),
                                _ => (),
                            }
                            if addrs.len() < arity {
                                self.fail = true;
                                break;
                            }
                            (addrs, a)
                        };
                        match name {
                            _ if arity == 0 => {
                                for (z0, z) in [(a0, a1), (a4, tail)] {
                                    self.unify(z0, z);
                                    if self.fail {
                                        break;
                                    }
                                }
                            }
                            Constant::Atom(name) => {
                                let reserve = self.registers.len() + 2 + arity;
                                if self.heap.try_reserve(reserve).is_err() {
                                    let cell = self.memory_error(false, pi);
                                    self.registers[0] = cell;
                                    pi = Pi::from((Atom::from("throw"), 1));
                                    continue;
                                }
                                let a5 = Addr::Reg(5);
                                let h = self.h;
                                let cell = if (&*name, arity) == (".", 2) {
                                    Cell::Lis(h)
                                } else {
                                    let pi = Pi::from((name, arity));
                                    self.heap.push(Cell::Str(h + 1));
                                    self.heap.push(Cell::Fn(pi));
                                    self.h += 2;
                                    Cell::Str(h + 1)
                                };
                                {
                                    let cells: Vec<_> = addrs
                                        .into_iter()
                                        .map(|a| self.store(a).clone())
                                        .collect();
                                    self.heap.extend(cells);
                                    self.h += arity;
                                }
                                self.registers[5] = cell;
                                for (z0, z) in [(a0, a5), (a4, tail)] {
                                    self.unify(z0, z);
                                    if self.fail {
                                        break;
                                    }
                                }
                            }
                            _ => unreachable!(),
                        }
                    } else {
                        let ss = |start, size| start..start + size;
                        let (constant, arity, addrs) = match *self.store(a0) {
                            Cell::Ref(_) => unreachable!(),
                            Cell::Con(ref constant) => {
                                let arity = 0;
                                let addrs =
                                    ss(usize::MAX, arity).map(Addr::Heap);
                                (constant.clone(), arity, addrs)
                            }
                            Cell::Lis(v) => {
                                let constant = Constant::Atom(Atom::from("."));
                                let arity = 2;
                                let addrs = ss(v, arity).map(Addr::Heap);
                                (constant, arity, addrs)
                            }
                            Cell::Str(v) => {
                                let Cell::Fn(ref pi) = self.heap[v] else {
                                    unreachable!()
                                };
                                let (atom, arity) = pi.clone().into();
                                let constant = Constant::Atom(atom);
                                let addrs = ss(v + 1, arity).map(Addr::Heap);
                                (constant, arity, addrs)
                            }
                            Cell::Fn(_) => unreachable!(),
                        };
                        let reserve =
                            self.registers.len() + 2 * (arity + 1) + 1;
                        if self.heap.try_reserve(reserve).is_err() {
                            let cell = self.memory_error(false, pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                        let mut list = match self.store(a4) {
                            Cell::Ref(Addr::Stack(_)) if arity > 0 => {
                                let h = self.h;
                                let a = Addr::Heap(h);
                                let cell = Cell::Ref(a);
                                self.heap.push(cell.clone());
                                self.h += 1;
                                self.bind(a4, a);
                                cell
                            }
                            Cell::Fn(_) => unreachable!(),
                            cell => cell.clone(),
                        };
                        for a in addrs.rev() {
                            let a = self.deref(a);
                            let cell = self.store(a).clone();
                            let h = self.h;
                            self.heap.push(cell);
                            self.heap.push(list);
                            self.h += 2;

                            list = Cell::Lis(h);
                        }
                        match constant {
                            _ if arity == 0 => {
                                let a5 = Addr::Reg(5);
                                let num = Num::from(Number::from(arity));
                                let constant = Constant::from(num);
                                self.registers[5] = Cell::Con(constant);
                                for (z0, z) in [(a1, a0), (a2, a5), (a3, a4)] {
                                    self.unify(z0, z);
                                    if self.fail {
                                        break;
                                    }
                                }
                            }
                            constant @ Constant::Atom(_) => {
                                let a5 = Addr::Reg(5);
                                self.registers[5] = Cell::Con(constant);
                                let a6 = Addr::Reg(6);
                                let num = Num::from(Number::from(arity));
                                let constant = Constant::from(num);
                                self.registers[6] = Cell::Con(constant);
                                let a7 = Addr::Reg(7);
                                self.registers[7] = list;
                                for (z0, z) in [(a1, a5), (a2, a6), (a3, a7)] {
                                    self.unify(z0, z);
                                    if self.fail {
                                        break;
                                    }
                                }
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                // Atom manipulation.
                ("$atom_chars", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let a1 = self.deref(Addr::Reg(1));
                        let addrs = {
                            let mut a = a1;
                            let mut addrs = Vec::new();
                            loop {
                                match *self.store(a) {
                                    Cell::Con(Constant::Atom(ref s))
                                        if &**s == "[]" =>
                                    {
                                        break
                                    }
                                    Cell::Lis(v) => {
                                        addrs.push(self.deref(Addr::Heap(v)));
                                        a = self.deref(Addr::Heap(v + 1))
                                    }
                                    _ => unreachable!(),
                                }
                            }
                            addrs
                        };
                        let atom: String = addrs
                            .into_iter()
                            .map(|a| match self.store(a) {
                                Cell::Con(Constant::Atom(s)) => {
                                    assert!(s.chars().count() == 1);
                                    &**s
                                }
                                _ => unreachable!(),
                            })
                            .collect();
                        let atom = Atom::from(atom);
                        let constant = Constant::Atom(atom);

                        self.registers[2] = Cell::Con(constant);
                        self.unify(a0, Addr::Reg(2));
                    } else {
                        let atom = {
                            let Cell::Con(Constant::Atom(s)) = self.store(a0)
                                else { unreachable!() };
                            Atom::clone(s)
                        };
                        let reserve =
                            self.registers.len() + 2 * atom.chars().count();
                        if self.heap.try_reserve(reserve).is_err() {
                            let cell = self.memory_error(false, pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                        let mut list =
                            Cell::Con(Constant::Atom(Atom::from("[]")));
                        for c in atom.chars().rev() {
                            let h = self.h;
                            let c_atom = Atom::from(String::from(c));
                            let constant = Constant::Atom(c_atom);
                            self.heap.push(Cell::Con(constant));
                            self.heap.push(list);
                            self.h += 2;
                            list = Cell::Lis(h);
                        }

                        self.registers[2] = list;
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                    }
                }
                ("$atom_length", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let len = match self.store(a0) {
                        Cell::Con(Constant::Atom(atom)) => atom.chars().count(),
                        _ => unreachable!(),
                    };
                    let num = Num::from(Number::from(len));
                    let constant = Constant::Number(num);

                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("$char_chars", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let atom = {
                        let Cell::Con(Constant::Atom(s)) = self.store(a0)
                            else { unreachable!() };
                        Atom::clone(s)
                    };
                    let mut chars = atom.chars();
                    let c = chars.next().unwrap();
                    assert!(chars.next().is_none());
                    let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                    if !prolog::lexer::prolog_char(c)
                        || prolog::lexer::layout_char(c)
                        || c == '\''
                        || c == '\\'
                    {
                        let mut s = String::new();
                        match c {
                            '\x07' => s.push_str("\\a"),
                            '\x08' => s.push_str("\\b"),
                            '\x0c' => s.push_str("\\f"),
                            '\r' => s.push_str("\\r"),
                            '\t' => s.push_str("\\t"),
                            '\n' => s.push_str("\\n"),
                            '\x0b' => s.push_str("\\v"),
                            c if !prolog::lexer::prolog_char(c) => {
                                use std::fmt::Write;

                                write!(s, "\\x{:x}\\", c as u32).unwrap();
                            }
                            '\'' => s.push_str("''"),
                            '\\' => s.push_str("\\\\"),
                            c => s.push(c),
                        }
                        for c in s.chars().rev() {
                            let h = self.h;
                            let constant =
                                Constant::Atom(Atom::from(String::from(c)));
                            self.heap.push(Cell::Con(constant));
                            self.heap.push(list);
                            self.h += 2;
                            list = Cell::Lis(h);
                        }
                    } else {
                        let h = self.h;
                        self.heap.push(self.store(a0).clone());
                        self.heap.push(list);
                        self.h += 2;
                        list = Cell::Lis(h);
                    }

                    self.registers[2] = list;
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("$char_code", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let a = if self.is_unbound(a1) {
                        let atom = {
                            let Cell::Con(Constant::Atom(s)) = self.store(a0)
                                else { unreachable!() };
                            Atom::clone(s)
                        };
                        let mut chars = atom.chars();
                        let c = chars.next().unwrap();
                        assert!(chars.next().is_none());
                        let n = Number::from(c as u32);
                        let constant = Constant::Number(Num::from(n));
                        self.registers[2] = Cell::Con(constant);
                        a1
                    } else {
                        let representation_err = |m: &mut Machine| -> Cell {
                            let atom = Atom::from("character_code");
                            let flag = Constant::Atom(atom);
                            let pi = Pi::from((Atom::from("char_code"), 2));
                            m.representation_error(flag, pi)
                        };
                        let code = match self.store(a1) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => match n.to_u32() {
                                    Some(n) => n,
                                    None => {
                                        let cell = representation_err(self);
                                        self.registers[0] = cell;
                                        pi = Pi::from((Atom::from("throw"), 1));
                                        continue;
                                    }
                                },
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        };
                        let c = match char::try_from(code) {
                            Ok(c) => c,
                            Err(_) => {
                                let cell = representation_err(self);
                                self.registers[0] = cell;
                                pi = Pi::from((Atom::from("throw"), 1));
                                continue;
                            }
                        };
                        let atom = Atom::from(String::from(c));
                        let constant = Constant::Atom(atom);
                        self.registers[2] = Cell::Con(constant);
                        a0
                    };
                    self.unify(a, Addr::Reg(2));
                }
                // Char type.
                ("$char_type", 2) => {
                    use prolog::lexer::{
                        alpha_char, alphanumeric_char, backslash_char,
                        binary_digit_char, decimal_digit_char, exponent_char,
                        graphic_char, hexadecimal_digit_char, layout_char,
                        meta_char, octal_digit_char, prolog_char, sign_char,
                        solo_char, symbolic_control_char,
                        symbolic_hexadecimal_char,
                    };
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let c = match self.store(a0) {
                        Cell::Con(Constant::Atom(atom)) => {
                            atom.chars().next().unwrap()
                        }
                        _ => unreachable!(),
                    };
                    let ty_atom = {
                        let Cell::Con(Constant::Atom(s)) = self.store(a1)
                                else { unreachable!() };
                        Atom::clone(s)
                    };
                    self.fail = true; // This predicate fails by default.
                    macro_rules! function_check {
                        ($id:ident, $name:tt) => {
                            if $id(c) && &*ty_atom == $name {
                                self.fail = false;
                                break;
                            }
                        };
                    }
                    /*
                    macro_rules! macro_check {
                        ($id:ident, $name:tt) => {
                            if $id!(c) && &*ty_atom == $name {
                                self.fail = false;
                                break;
                            }
                        };
                    }
                    // */
                    macro_rules! method_check {
                        ($id:ident, $name:tt) => {
                            if c.$id() && &*ty_atom == $name {
                                self.fail = false;
                                break;
                            }
                        };
                    }
                    function_check!(alpha_char, "alpha");
                    method_check!(is_alphabetic, "alphabetic");
                    method_check!(is_alphanumeric, "alphanumeric");
                    function_check!(alphanumeric_char, "alnum");
                    method_check!(is_ascii, "ascii");
                    method_check!(is_ascii_graphic, "ascii_graphic");
                    method_check!(is_ascii_punctuation, "ascii_punctuaction");
                    // function_check!(back_quote_char, "back_quote");
                    function_check!(backslash_char, "backslash");
                    function_check!(binary_digit_char, "binary_digit");
                    // function_check!(comment_1_char, "comment_1");
                    // function_check!(comment_2_char, "comment_2");
                    method_check!(is_control, "control");
                    // function_check!(cut_char, "cut");
                    function_check!(decimal_digit_char, "decimal_digit");
                    // function_check!(decimal_point_char, "decimal_point");
                    // function_check!(double_quote_char, "double_quote");
                    function_check!(exponent_char, "exponent");
                    function_check!(graphic_char, "graphic");
                    // function_check!(graphic_token_char, "graphic_token");
                    function_check!(
                        hexadecimal_digit_char,
                        "hexadecimal_digit"
                    );
                    function_check!(layout_char, "layout");
                    method_check!(is_lowercase, "lower");
                    // function_check!(small_letter_char, "lower");
                    function_check!(meta_char, "meta");
                    // function_check!(new_line_char, "new_line");
                    method_check!(is_numeric, "numeric");
                    function_check!(octal_digit_char, "octal_digit");
                    function_check!(prolog_char, "prolog");
                    // function_check!(semicolon_char, "semicolon");
                    function_check!(sign_char, "sign");
                    // function_check!(single_quote_char, "single_quote");
                    function_check!(solo_char, "solo");
                    // function_check!(space_char, "space");
                    function_check!(symbolic_control_char, "symbolic_control");
                    function_check!(
                        symbolic_hexadecimal_char,
                        "symbolic_hexadecimal"
                    );
                    // function_check!(capital_letter_char, "upper");
                    method_check!(is_uppercase, "upper");
                    // function_check!(variable_indicator_char, "variable_indicator");
                    method_check!(is_whitespace, "whitespace");
                }
                // Number chars.
                ("$number_chars", 2) => {
                    use prolog::{Stream, Token};

                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let a1 = self.deref(Addr::Reg(1));
                        let addrs = {
                            let mut a = a1;
                            let mut addrs = Vec::new();
                            loop {
                                match *self.store(a) {
                                    Cell::Con(Constant::Atom(ref s))
                                        if &**s == "[]" =>
                                    {
                                        break
                                    }
                                    Cell::Lis(v) => {
                                        addrs.push(self.deref(Addr::Heap(v)));
                                        a = self.deref(Addr::Heap(v + 1))
                                    }
                                    _ => unreachable!(),
                                }
                            }
                            addrs
                        };
                        let number: String = addrs
                            .into_iter()
                            .map(|a| match self.store(a) {
                                Cell::Con(Constant::Atom(s)) => {
                                    assert!(s.chars().count() == 1);
                                    &**s
                                }
                                _ => unreachable!(),
                            })
                            .collect();
                        let constant = {
                            let syntax_err = |m: &mut Machine, error| {
                                let pi =
                                    Pi::from((Atom::from("number_chars"), 2));
                                // let error = Atom::from("incomplete_reduction");
                                // let error = Constant::Atom(error);
                                m.syntax_error(error, pi)
                            };
                            let mut stream = Stream::options()
                                .read(true)
                                .open_with_bytes(number);
                            let mut lexer = prolog::Lexer::new(&mut stream);
                            match lexer.token() {
                                Ok(Token::Number(n)) if lexer.is_eof() => {
                                    Constant::Number(n)
                                }
                                Ok(Token::Atom(s)) if &*s == "-" => match lexer
                                    .token()
                                {
                                    Ok(Token::Number(n)) if lexer.is_eof() => {
                                        let n = (-&*n).unwrap();
                                        Constant::Number(Num::from(n))
                                    }
                                    Ok(_) => {
                                        let error =
                                            Atom::from("incomplete_reduction");
                                        let error = Constant::Atom(error);
                                        let cell = syntax_err(self, error);
                                        self.registers[0] = cell;
                                        pi = Pi::from((Atom::from("throw"), 1));
                                        continue;
                                    }
                                    Err(e) => {
                                        let error = Atom::from(e.to_string());
                                        let error = Constant::Atom(error);
                                        let cell = syntax_err(self, error);
                                        self.registers[0] = cell;
                                        pi = Pi::from((Atom::from("throw"), 1));
                                        continue;
                                    }
                                },
                                Ok(_) => {
                                    let error =
                                        Atom::from("incomplete_reduction");
                                    let error = Constant::Atom(error);
                                    let cell = syntax_err(self, error);
                                    self.registers[0] = cell;
                                    pi = Pi::from((Atom::from("throw"), 1));
                                    continue;
                                }
                                Err(e) => {
                                    let error = Atom::from(e.to_string());
                                    let error = Constant::Atom(error);
                                    let cell = syntax_err(self, error);
                                    self.registers[0] = cell;
                                    pi = Pi::from((Atom::from("throw"), 1));
                                    continue;
                                }
                            }
                        };

                        self.registers[2] = Cell::Con(constant);
                        self.unify(a0, Addr::Reg(2));
                    } else {
                        let number = match self.store(a0) {
                            Cell::Con(Constant::Number(n)) => n.clone(),
                            _ => unreachable!(),
                        };
                        let s = number.to_string();
                        let reserve =
                            self.registers.len() + 2 * s.chars().count();
                        if self.heap.try_reserve(reserve).is_err() {
                            let cell = self.memory_error(false, pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                        let mut list =
                            Cell::Con(Constant::Atom(Atom::from("[]")));
                        for c in s.chars().rev() {
                            let c_atom = Atom::from(String::from(c));
                            let constant = Constant::Atom(c_atom);
                            let h = self.h;
                            self.heap.push(Cell::Con(constant));
                            self.heap.push(list);
                            self.h += 2;

                            list = Cell::Lis(h);
                        }

                        self.registers[2] = list;
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                    }
                }
                // Numeric.
                ("$number_cmp", 5) => {
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let n1 = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => n,
                        _ => unreachable!(),
                    };
                    let n2 = match self.store(a2) {
                        Cell::Con(Constant::Number(n)) => n,
                        _ => unreachable!(),
                    };
                    let ordering = Number::compare(n1, n2).unwrap();
                    let (atom, min, max) = match ordering {
                        Ordering::Less => (Atom::from("<"), a1, a2),
                        Ordering::Equal => (Atom::from("="), a1, a2), // Stable.
                        Ordering::Greater => (Atom::from(">"), a2, a1),
                    };
                    let constant = Constant::Atom(atom);
                    let data = [
                        (Addr::Reg(0), Cell::Con(constant)),
                        (Addr::Reg(3), self.store(min).clone()),
                        (Addr::Reg(4), self.store(max).clone()),
                    ];
                    for (addr, cell) in data {
                        self.registers[5] = cell;
                        self.unify(addr, Addr::Reg(5));
                        if self.fail {
                            break;
                        }
                    }
                }
                ("$number_add", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let cell2 = self.store(a2);
                    match (cell0, cell1, cell2) {
                        (
                            Cell::Ref(_),
                            Cell::Con(Constant::Number(n1)),
                            Cell::Con(Constant::Number(n2)),
                        ) => {
                            let n0 = ((**n2).clone() - &**n1).unwrap();
                            let constant = Constant::Number(Num::from(n0));
                            self.registers[3] = Cell::Con(constant);
                            self.unify(a0, Addr::Reg(3))
                        }
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Ref(_),
                            Cell::Con(Constant::Number(n2)),
                        ) => {
                            let n1 = ((**n2).clone() - &**n0).unwrap();
                            let constant = Constant::Number(Num::from(n1));
                            self.registers[3] = Cell::Con(constant);
                            self.unify(a1, Addr::Reg(3))
                        }
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                            _,
                        ) => {
                            let n2 = ((**n0).clone() + &**n1).unwrap();
                            let constant = Constant::Number(Num::from(n2));
                            self.registers[3] = Cell::Con(constant);
                            self.unify(a2, Addr::Reg(3))
                        }
                        _ => unreachable!(),
                    }
                }
                ("$number_sub", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let cell2 = self.store(a2);
                    match (cell0, cell1, cell2) {
                        (
                            Cell::Ref(_),
                            Cell::Con(Constant::Number(n1)),
                            Cell::Con(Constant::Number(n2)),
                        ) => {
                            let n0 = ((**n2).clone() + &**n1).unwrap();
                            let constant = Constant::Number(Num::from(n0));
                            self.registers[3] = Cell::Con(constant);
                            self.unify(a0, Addr::Reg(3))
                        }
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Ref(_),
                            Cell::Con(Constant::Number(n2)),
                        ) => {
                            let n1 = ((**n0).clone() - &**n2).unwrap();
                            let constant = Constant::Number(Num::from(n1));
                            self.registers[3] = Cell::Con(constant);
                            self.unify(a1, Addr::Reg(3))
                        }
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                            _,
                        ) => {
                            let n2 = ((**n0).clone() - &**n1).unwrap();
                            let constant = Constant::Number(Num::from(n2));
                            self.registers[3] = Cell::Con(constant);
                            self.unify(a2, Addr::Reg(3))
                        }
                        _ => unreachable!(),
                    }
                }
                ("$number_mul", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let (n0, n1) = match (cell0, cell1) {
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                        ) => (n0, n1),
                        _ => unreachable!(),
                    };
                    let n2 = ((**n0).clone() * &**n1).unwrap();
                    let constant = Constant::Number(Num::from(n2));
                    self.registers[3] = Cell::Con(constant);
                    self.unify(Addr::Reg(2), Addr::Reg(3))
                }
                ("$number_ddq", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let (d0, d1) = match (cell0, cell1) {
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                        ) => (n0, n1),
                        _ => unreachable!(),
                    };
                    let (q, r) = d0.div_rem(d1).unwrap();
                    if Number::compare(&r, &Number::from(0)).unwrap()
                        != Ordering::Equal
                    {
                        self.fail = true;
                        break;
                    }
                    self.registers[3] = Cell::Con(Constant::from(Num::from(q)));
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                ("$number_ddqr_ceil", 4) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let (d0, d1) = match (cell0, cell1) {
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                        ) => (n0, n1),
                        _ => unreachable!(),
                    };
                    let (q, r) = d0.div_rem_ceil(d1).unwrap();
                    let (q, r) = (Num::from(q), Num::from(r));
                    let data = [
                        (Addr::Reg(2), Cell::Con(Constant::Number(q))),
                        (Addr::Reg(3), Cell::Con(Constant::Number(r))),
                    ];
                    for (addr, cell) in data {
                        self.registers[4] = cell;
                        self.unify(addr, Addr::Reg(4));
                        if self.fail {
                            break;
                        }
                    }
                }
                ("$number_ddqr_floor", 4) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let (d0, d1) = match (cell0, cell1) {
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                        ) => (n0, n1),
                        _ => unreachable!(),
                    };
                    let (q, r) = d0.div_rem_floor(d1).unwrap();
                    let (q, r) = (Num::from(q), Num::from(r));
                    let data = [
                        (Addr::Reg(2), Cell::Con(Constant::Number(q))),
                        (Addr::Reg(3), Cell::Con(Constant::Number(r))),
                    ];
                    for (addr, cell) in data {
                        self.registers[4] = cell;
                        self.unify(addr, Addr::Reg(4));
                        if self.fail {
                            break;
                        }
                    }
                }
                /*
                ("$number_ddqr_trunc", 4) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let (d0, d1) = match (cell0, cell1) {
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                        ) => (n0, n1),
                        _ => unreachable!(),
                    };
                    let (q, r) = d0.div_rem_trunc(d1).unwrap();
                    let (q, r) = (Num::from(q), Num::from(r));
                    let data = [
                        (Addr::Reg(2), Cell::Con(Constant::Number(q))),
                        (Addr::Reg(3), Cell::Con(Constant::Number(r))),
                    ];
                    for (addr, cell) in data {
                        self.registers[4] = cell;
                        self.unify(addr, Addr::Reg(4));
                        if self.fail {
                            break;
                        }
                    }
                }
                // */
                ("$number_pow", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let (b, e) = match (cell0, cell1) {
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                        ) => (n0, n1),
                        _ => unreachable!(),
                    };
                    let n2 = match (*b).power((**e).clone()) {
                        Ok(r) => r,
                        Err(_) => {
                            let (b, e): (f64, f64) = match (
                                b.to_float().as_ref().map(Float::to_f64),
                                e.to_float().as_ref().map(Float::to_f64),
                            ) {
                                (Some(Some(b)), Some(Some(e)))
                                    if b.is_finite() && e.is_finite() =>
                                {
                                    (b, e)
                                }
                                _ => unreachable!(),
                            };
                            match b.powf(e) {
                                r if r.is_finite() => {
                                    Number::from(Float::from(r))
                                }
                                _ => unreachable!(),
                            }
                        }
                    };
                    let constant = Constant::Number(Num::from(n2));
                    self.registers[3] = Cell::Con(constant);
                    self.unify(Addr::Reg(2), Addr::Reg(3))
                }
                ("$number_abs", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => n,
                        _ => unreachable!(),
                    };
                    let n1 = n0.abs();
                    let constant = Constant::Number(Num::from(n1));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2))
                }
                ("$number_log2", 2) => {
                    use prolog::number::Rational;

                    let a0 = self.deref(Addr::Reg(0));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => n,
                        _ => unreachable!(),
                    };
                    match Number::compare(n0, &Number::from(0)).unwrap() {
                        Ordering::Greater => (),
                        _ => unreachable!(),
                    }
                    let n = match &**n0 {
                        Number::Ratio(r0) => match r0.to_f64() {
                            Some(f0) if f0.is_finite() => {
                                Number::from(Float::from(f0.log2()))
                            }
                            _ => {
                                let (t, _) = r0.trunc().into();
                                let msb = t.bits();
                                let mut m = Integer::from(0);
                                m.set_bit(msb, true);
                                let r = Rational::from((t, m));
                                let f = r.to_f64().unwrap().log2();
                                Number::from(Float::from(msb as f64 + f))
                            }
                        },
                        Number::Float(f0) => Number::from(Float::from(
                            f0.to_f64().unwrap().log2(),
                        )),
                        Number::Int(n0) => match n0.to_f64() {
                            Some(f0) if f0.is_finite() => {
                                Number::from(Float::from(f0.log2()))
                            }
                            _ => {
                                let msb = n0.bits();
                                let mut m = Integer::from(0);
                                m.set_bit(msb, true);
                                let r = Rational::from((n0.clone(), m));
                                let f = r.to_f64().unwrap().log2();
                                Number::from(Float::from(msb as f64 + f))
                            }
                        },
                    };
                    let num = Num::from(n);
                    self.registers[2] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("$number_rational", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => n,
                        _ => unreachable!(),
                    };
                    let n = match n0.to_rational() {
                        Some(r) => Number::from(r),
                        _ => unreachable!(),
                    };
                    let num = Num::from(n);
                    self.registers[2] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("$number_float", 2) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => n,
                        _ => unreachable!(),
                    };
                    let n = match n0.to_float() {
                        Some(f) => Number::from(f),
                        _ => unreachable!(),
                    };
                    let num = Num::from(n);
                    self.registers[2] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("$integer_and", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let n1 = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let n = Number::from(n0.clone() & n1);
                    let num = Num::from(n);
                    self.registers[3] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                ("$integer_or", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let n1 = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let n = Number::from(n0.clone() | n1);
                    let num = Num::from(n);
                    self.registers[3] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                ("$integer_xor", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let cell0 = self.store(a0);
                    let cell1 = self.store(a1);
                    let cell2 = self.store(a2);
                    match (cell0, cell1, cell2) {
                        (
                            Cell::Ref(_),
                            Cell::Con(Constant::Number(n1)),
                            Cell::Con(Constant::Number(n2)),
                        ) => match (&**n1, &**n2) {
                            (Number::Int(n1), Number::Int(n2)) => {
                                let n0 = n1.clone() ^ &*n2;
                                let n0 = Num::from(Number::from(n0));
                                let constant = Constant::Number(n0);
                                self.registers[3] = Cell::Con(constant);
                                self.unify(a0, Addr::Reg(3))
                            }
                            _ => unreachable!(),
                        },
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Ref(_),
                            Cell::Con(Constant::Number(n2)),
                        ) => match (&**n0, &**n2) {
                            (Number::Int(n0), Number::Int(n2)) => {
                                let n1 = n0.clone() ^ &*n2;
                                let n1 = Num::from(Number::from(n1));
                                let constant = Constant::Number(n1);
                                self.registers[3] = Cell::Con(constant);
                                self.unify(a1, Addr::Reg(3))
                            }
                            _ => unreachable!(),
                        },
                        (
                            Cell::Con(Constant::Number(n0)),
                            Cell::Con(Constant::Number(n1)),
                            _,
                        ) => match (&**n0, &**n1) {
                            (Number::Int(n0), Number::Int(n1)) => {
                                let n2 = n0.clone() ^ &*n1;
                                let n2 = Num::from(Number::from(n2));
                                let constant = Constant::Number(n2);
                                self.registers[3] = Cell::Con(constant);
                                self.unify(a2, Addr::Reg(3))
                            }
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }
                }
                ("$integer_lshift", 3) => {
                    use std::ops::{ShlAssign, ShrAssign};

                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let n1 = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let zero = Integer::from(0);
                    let n = if let Some(0) = n1.to_isize() {
                        Number::Int(n1.clone())
                    } else {
                        let (mut n0, op): (_, for<'a> fn(&'a mut _, _)) =
                            if *n0 >= zero {
                                (n0.clone(), ShlAssign::shl_assign)
                            } else {
                                (-n0, ShrAssign::shr_assign)
                            };
                        let mut n = n1.clone();
                        while n > zero {
                            match n0.to_usize() {
                                Some(n0) => {
                                    op(&mut n, n0);
                                    break;
                                }
                                None => {
                                    op(&mut n, usize::MAX);
                                    n0 -= usize::MAX;
                                }
                            }
                        }
                        Number::from(n)
                    };
                    let num = Num::from(n);
                    self.registers[3] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                ("$integer_rshift", 3) => {
                    use std::ops::{ShlAssign, ShrAssign};

                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let n0 = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let n1 = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let zero = Integer::from(0);
                    let n = if let Some(0) = n1.to_isize() {
                        Number::Int(n1.clone())
                    } else {
                        let (mut n0, op): (_, for<'a> fn(&'a mut _, _)) =
                            if *n0 >= zero {
                                (n0.clone(), ShrAssign::shr_assign)
                            } else {
                                (-n0, ShlAssign::shl_assign)
                            };
                        let mut n = n1.clone();
                        while n > zero {
                            match n0.to_usize() {
                                Some(n0) => {
                                    op(&mut n, n0);
                                    break;
                                }
                                None => {
                                    op(&mut n, usize::MAX);
                                    n0 -= usize::MAX;
                                }
                            }
                        }
                        Number::from(n)
                    };
                    let num = Num::from(n);
                    self.registers[3] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                // Stream.
                ("$stream_file_name", 2) => {
                    if let Err(cell) = self.stream_file_name() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$stream_modes", 2) => {
                    if let Err(cell) = self.stream_modes() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$stream_alias", 2) => {
                    if let Err(cell) = self.stream_alias() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$stream_eos", 3) => {
                    if let Err(cell) = self.stream_eos() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$stream_eof_action", 2) => {
                    if let Err(cell) = self.stream_eof_action() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$stream_reposition", 2) => {
                    if let Err(cell) = self.stream_reposition() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$stream_type", 2) => {
                    if let Err(cell) = self.stream_type() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                // ("$stream_position", 2) => self.stream_position(),
                ("$peek_byte", 2) => {
                    if let Err(cell) = self.peek_byte() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$peek_char", 2) => {
                    if let Err(cell) = self.peek_char() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$get_byte", 2) => {
                    if let Err(cell) = self.get_byte() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$get_bytes", 4) => {
                    if let Err(cell) = self.get_bytes() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$get_char", 2) => {
                    if let Err(cell) = self.get_char() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$get_chars", 4) => {
                    if let Err(cell) = self.get_chars() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$open_stream_from_chars", 7) => {
                    if let Err(cell) = self.open_stream_from_chars() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$open_stream_from_file", 7) => {
                    if let Err(cell) = self.open_stream_from_file() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$close_stream", 2) => {
                    if let Err(cell) = self.close_stream() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$read_from_stream", 5) => {
                    if let Err(cell) = self.read_from_stream() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$put_byte", 2) => {
                    if let Err(cell) = self.put_byte() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$put_bytes", 2) => {
                    if let Err(cell) = self.put_bytes() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$put_char", 2) => {
                    if let Err(cell) = self.put_char() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$put_chars", 2) => {
                    if let Err(cell) = self.put_chars() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$flush_stream", 1) => {
                    if let Err(cell) = self.flush_stream() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$write_atomic", 2) => {
                    if let Err(cell) = self.write_atomic() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$write_to_stream", 5) => {
                    if let Err(cell) = self.write_to_stream() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                // Compiler.
                ("$assemble", 2) => self.assemble(),
                ("$disassemble", 2) => self.disassemble(),
                ("$compile_from_stream", 2) => {
                    if let Err(cell) = self.compile_from_stream() {
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                }
                ("$compile_predicates_from_clauses", 1) => {
                    self.compile_predicates_from_clauses(Addr::Reg(0))
                }
                // Miscellaneous.
                ("$args", 1) => {
                    use std::env;

                    let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                    let mut cells = Vec::new();
                    let reserve = self.registers.len()
                        + env::args()
                            .map(|s| 2 + s.chars().count())
                            .sum::<usize>();
                    if self.heap.try_reserve(reserve).is_err()
                        || cells.try_reserve(env::args().count()).is_err()
                    {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    for s in env::args() {
                        let mut list = list.clone();
                        for c in s.chars().rev() {
                            let h = self.h;
                            let atom = Atom::from(String::from(c));
                            let constant = Constant::Atom(atom);
                            self.heap.push(Cell::Con(constant));
                            self.heap.push(list);
                            self.h += 2;

                            list = Cell::Lis(h);
                        }
                        cells.push(list);
                    }

                    for cell in cells.into_iter().rev() {
                        let h = self.h;
                        self.heap.push(cell);
                        self.heap.push(list);
                        self.h += 2;

                        list = Cell::Lis(h);
                    }

                    self.registers[1] = list;
                    self.unify(Addr::Reg(0), Addr::Reg(1));
                }
                #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
                ("$interrupt", 0) => {
                    self.interrupt.store(true, AtomicOrdering::SeqCst)
                }
                #[cfg(feature = "gc_memory")]
                ("$trace", 0) => self.gc(true),
                #[cfg(not(feature = "gc_memory"))]
                ("$trace", 0) => (),
                ("$skip_max_list0", 4) => {
                    // This implementation is slow.
                    let brent =
                        |f: &dyn Fn(Addr) -> Addr, a0| -> (usize, usize) {
                            let (mut power, mut lambda) = (1, 1);
                            let mut tortoise = a0;
                            let mut hare = f(a0);
                            while tortoise != hare {
                                if power == lambda {
                                    tortoise = hare;
                                    power *= 2;
                                    lambda = 0;
                                }
                                hare = f(hare);
                                lambda += 1;
                            }
                            tortoise = a0;
                            hare = a0;
                            for _ in 0..lambda {
                                hare = f(hare);
                            }
                            let mut mu = 0;
                            while tortoise != hare {
                                tortoise = f(tortoise);
                                hare = f(hare);
                                mu += 1;
                            }
                            (lambda, mu)
                        };
                    let f = |a0: Addr| -> Addr {
                        match self.store(a0) {
                            Cell::Lis(a) => self.deref(Addr::Heap(a + 1)),
                            Cell::Fn(_) => unreachable!(),
                            _ => a0,
                        }
                    };
                    let a0 = self.deref(Addr::Reg(0)); // Skip
                    let a1 = self.deref(Addr::Reg(1)); // Max
                    let a2 = self.deref(Addr::Reg(2)); // Xs0
                    let max = match self.store(a1) {
                        Cell::Ref(_) => None,
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => {
                                let _ = n.signum().to_usize().unwrap();
                                n.to_usize()
                            }
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let (lambda, mu) = brent(&f, a2);
                    let (skip, a) = if let Some(max) = max {
                        let mut a = a2;
                        if max < mu + lambda {
                            for _ in 0..max {
                                a = f(a);
                            }
                            (max, a)
                        } else {
                            for _ in 0..mu {
                                a = f(a);
                            }
                            match self.store(a) {
                                Cell::Lis(_) => (mu + lambda, a),
                                Cell::Fn(_) => unreachable!(),
                                _ => (mu, a),
                            }
                        }
                    } else {
                        let mut a = a2;
                        for _ in 0..mu {
                            a = f(a);
                        }
                        match self.store(a) {
                            Cell::Lis(_) => (mu + lambda, a),
                            Cell::Fn(_) => unreachable!(),
                            _ => (mu, a),
                        }
                    };
                    let num = Num::from(Number::from(skip));
                    let constant = Constant::Number(num);
                    self.registers[4] = Cell::Con(constant);
                    self.unify(a0, Addr::Reg(4));
                    if self.fail {
                        break;
                    }
                    self.unify(Addr::Reg(3), a);
                }
                ("$skip_max_list", 4) => {
                    let f = |a0: Addr| -> Addr {
                        match self.store(a0) {
                            Cell::Lis(v) => self.deref(Addr::Heap(v + 1)),
                            Cell::Fn(_) => unreachable!(),
                            _ => a0,
                        }
                    };
                    let a0 = self.deref(Addr::Reg(0)); // Skip
                    let a1 = self.deref(Addr::Reg(1)); // Max
                    let a2 = self.deref(Addr::Reg(2)); // Xs0
                    let a3 = self.deref(Addr::Reg(3)); // Xs
                    let max = match self.store(a1) {
                        Cell::Ref(_) => None,
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => {
                                let _ = n.signum().to_usize().unwrap();
                                n.to_usize()
                            }
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    // The maximum Skip:
                    // If there is a cycle then
                    // Skip = Mu + (K + 1) * Lambda, K in 0..sup
                    // (for the smallest lambda) else
                    // Skip = Mu
                    let (skip, a) = {
                        let a = a2;
                        let (mut power, mut lambda) = (1, 1);
                        let mut tortoise = a;
                        let mut hare = f(a);
                        while tortoise != hare {
                            if power == lambda {
                                tortoise = hare;
                                power *= 2;
                                lambda = 0;
                            }
                            hare = f(hare);
                            lambda += 1;
                        }
                        tortoise = a;
                        hare = a;
                        for _ in 0..lambda {
                            hare = f(hare);
                        }
                        let mut mu = 0;
                        if let Some(max) = max {
                            while mu < max && tortoise != hare {
                                tortoise = f(tortoise);
                                hare = f(hare);
                                mu += 1;
                            }
                            if max <= mu {
                                (max, tortoise)
                            } else {
                                match self.store(tortoise) {
                                    Cell::Lis(_) => {
                                        let nu = max - mu;
                                        if nu < lambda {
                                            for _ in 0..nu {
                                                tortoise = f(tortoise);
                                            }
                                            (max, tortoise)
                                        } else {
                                            (mu + lambda, tortoise)
                                        }
                                    }
                                    Cell::Fn(_) => unreachable!(),
                                    _ => (mu, tortoise),
                                }
                            }
                        } else {
                            while tortoise != hare {
                                tortoise = f(tortoise);
                                hare = f(hare);
                                mu += 1;
                            }
                            match self.store(tortoise) {
                                Cell::Lis(_) => (mu + lambda, tortoise),
                                Cell::Fn(_) => unreachable!(),
                                _ => (mu, tortoise),
                            }
                        }
                    };
                    let a4 = Addr::Reg(4);
                    let num = Num::from(Number::from(skip));
                    let constant = Constant::Number(num);
                    self.registers[4] = Cell::Con(constant);
                    for (z0, z) in [(a0, a4), (a3, a)] {
                        self.unify(z0, z);
                        if self.fail {
                            break;
                        }
                    }
                }
                ("$nvariable", 3) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let atom = {
                        let Cell::Con(Constant::Atom(s)) = self.store(a0)
                            else { unreachable!() };
                        Atom::clone(s)
                    };
                    let n = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => n.clone(),
                        _ => unreachable!(),
                    };
                    let mut vn = match &*n {
                        Number::Int(ref n) => {
                            let n26 = Integer::from(26);
                            let l = (n % n26.clone()).to_u8().unwrap();
                            let n = n / n26;
                            if n == Integer::from(0) {
                                format!("{}", (b'A' + l) as char)
                            } else {
                                format!("{}{}", (b'A' + l) as char, n)
                            }
                        }
                        _ => unreachable!(),
                    };
                    match &*atom {
                        "fabricated" => vn.insert(0, '_'),
                        "numbervars" => (),
                        _ => unreachable!(),
                    }
                    let constant = Constant::Atom(Atom::from(vn));

                    self.registers[3] = Cell::Con(constant);
                    self.unify(Addr::Reg(2), Addr::Reg(3));
                }
                ("$wall_time", 1) => {
                    use std::time::SystemTime;

                    let t = SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap()
                        .as_secs_f64();
                    let n = Num::from(Number::try_from(t).unwrap());
                    let constant = Constant::Number(n);
                    self.registers[1] = Cell::Con(constant);
                    self.unify(Addr::Reg(0), Addr::Reg(1));
                }
                ("$halt", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let code = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n.to_i32().unwrap(),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    mem::drop(mem::replace(self, Machine::new()));
                    std::process::exit(code)
                }
                ("copy_term", 2) => {
                    let reserve = self.registers.len() + self.heap.len();
                    if self.heap.try_reserve(reserve).is_err()
                        && !self.term_ground(Addr::Reg(0))
                    {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    self.registers[2] = self.copy_term(false, Addr::Reg(0));
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("duplicate_term", 2) => {
                    let reserve = self.registers.len() + self.heap.len();
                    if self.heap.try_reserve(reserve).is_err() {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    self.registers[2] = self.copy_term(true, Addr::Reg(0));
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                ("$op", 3) => {
                    use prolog::ops::{OpAs, Priority, Specifier};

                    let a0 = self.deref(Addr::Reg(0));
                    let a1 = self.deref(Addr::Reg(1));
                    let a2 = self.deref(Addr::Reg(2));
                    let priority = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => {
                                Priority::from(n.to_u16().unwrap())
                            }
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    if priority > 1200 {
                        unreachable!()
                    }
                    let specifier = match self.store(a1) {
                        Cell::Con(Constant::Atom(atom)) => match &**atom {
                            "xfx" => Specifier::XFX,
                            "xfy" => Specifier::XFY,
                            "yfx" => Specifier::YFX,
                            "fy" => Specifier::FY,
                            "fx" => Specifier::FX,
                            "xf" => Specifier::XF,
                            "yf" => Specifier::YF,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let operator = match self.store(a2) {
                        Cell::Con(Constant::Atom(s)) => match &**s {
                            "," => {
                                let operation =
                                    Constant::Atom(Atom::from("modify"));
                                let ty = Constant::Atom(Atom::from("operator"));
                                let term = self.store(a2).clone();
                                let cell = self
                                    .permission_error(operation, ty, term, pi);
                                self.registers[0] = cell;
                                pi = Pi::from((Atom::from("throw"), 1));
                                continue;
                            }
                            "[]" | "{}" => {
                                let operation =
                                    Constant::Atom(Atom::from("create"));
                                let ty = Constant::Atom(Atom::from("operator"));
                                let term = self.store(a2).clone();
                                let cell = self
                                    .permission_error(operation, ty, term, pi);
                                self.registers[0] = cell;
                                pi = Pi::from((Atom::from("throw"), 1));
                                continue;
                            }
                            _ => Atom::clone(s),
                        },
                        _ => unreachable!(),
                    };
                    if priority != 0 {
                        let ops =
                            self.ops.entry(operator).or_insert_with(OpAs::new);
                        let _ = ops.insert((specifier, priority));
                    } else {
                        let fixity = specifier.to_fixity();
                        match self.ops.get_mut(&*operator) {
                            Some(ops) => {
                                let _ops: Vec<_> = ops
                                    .as_slice()
                                    .iter()
                                    .cloned()
                                    .filter(|&(s, _)| s.to_fixity() == fixity)
                                    .collect();
                                for op in _ops {
                                    let _ = ops.remove(&op);
                                }
                                if ops.is_empty() {
                                    let _ = self.ops.remove(&*operator);
                                }
                            }
                            None => (),
                        }
                    }
                }
                // Exception.
                ("$block", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let block = match self.block {
                            Some(block) => block as isize,
                            None => -1,
                        };
                        let num = Num::from(Number::from(block));
                        let constant = Constant::Number(num);
                        self.registers[1] = Cell::Con(constant);

                        self.unify(a0, Addr::Reg(1));
                    } else {
                        let block = match self.store(a0) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => n.to_usize(),
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        };
                        self.block = block;
                    }
                }
                ("$ball", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    if self.is_unbound(a0) {
                        let rshift = |h: usize, cell: &Cell| -> Cell {
                            match *cell {
                                Cell::Ref(Addr::Heap(a)) => {
                                    Cell::Ref(Addr::Heap(a + h))
                                }
                                Cell::Lis(a) => Cell::Lis(a + h),
                                Cell::Str(a) => Cell::Str(a + h),
                                ref cell => cell.clone(),
                            }
                        };
                        if !self.ball.is_empty() {
                            let h = self.h;
                            let len = self.ball.len() - 1;
                            self.heap.extend(
                                self.ball[..len]
                                    .iter()
                                    .map(|cell| rshift(h, cell)),
                            );
                            self.h += len;
                            let cell = rshift(h, self.ball.last().unwrap());
                            self.registers[1] = cell;

                            self.unify(a0, Addr::Reg(1));
                        } else {
                            self.fail = true;
                        }
                    } else {
                        let lshift = |h: usize, cell: Cell| -> Cell {
                            match cell {
                                Cell::Ref(Addr::Heap(a)) => {
                                    Cell::Ref(Addr::Heap(a - h))
                                }
                                Cell::Lis(a) => Cell::Lis(a - h),
                                Cell::Str(a) => Cell::Str(a - h),
                                cell => cell,
                            }
                        };
                        let h = self.h;
                        let reserve = self.registers.len() + self.heap.len();
                        if self.heap.try_reserve(reserve).is_err()
                            && self.ball.is_empty()
                        // Take a leap of faith.
                        {
                            let cell = self.memory_error(false, pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                        let cell = self.copy_term(true, a0);
                        self.ball.clear();
                        if self.ball.try_reserve_exact(self.h - h + 1).is_err()
                        {
                            self.heap.truncate(h);
                            self.h = h;
                            let cell = self.memory_error(false, pi);
                            self.registers[0] = cell;
                            pi = Pi::from((Atom::from("throw"), 1));
                            continue;
                        }
                        self.ball.extend(
                            self.heap.drain(h..).map(|cell| lshift(h, cell)),
                        );
                        self.h = h;
                        let cell = lshift(h, cell);
                        self.ball.push(cell);
                    }
                }
                ("$erase_ball", 0) => self.ball.clear(),
                ("$clean_block", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let old_b = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n.to_usize(),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let i = self.b.unwrap();
                    {
                        match self.frames[i] {
                            Frame::ChoicePoint { b, .. } => {
                                if b == old_b {
                                    let j = b.unwrap();
                                    match self.frames[j] {
                                        Frame::ChoicePoint { b, .. } => {
                                            self.b = b
                                        }
                                        _ => unreachable!(),
                                    }
                                }
                            }
                            _ => unreachable!(),
                        }
                    }
                    match self.b {
                        None => self.hb = 0,
                        Some(i) => {
                            // From wamerratum.txt
                            let hb = match self.frames[i] {
                                Frame::ChoicePoint { h, .. } => h,
                                _ => unreachable!(),
                            };
                            self.hb = hb
                        }
                    }
                    match self.b.cmp(&self.e) {
                        Ordering::Less => {
                            let i = self.e.unwrap();
                            let (n, es) = match self.frames[i] {
                                Frame::Environment { n, es, .. } => (n, es),
                                _ => unreachable!(),
                            };
                            self.stack.truncate(es + n);
                            self.frames.truncate(i + 1);
                        }
                        Ordering::Greater => {
                            let i = self.b.unwrap();
                            let (noa, bs) = match self.frames[i] {
                                Frame::ChoicePoint { noa, bs, .. } => (noa, bs),
                                _ => unreachable!(),
                            };
                            self.stack.truncate(bs + noa);
                            self.frames.truncate(i + 1);
                        }
                        Ordering::Equal => (),
                    }
                    self.tidy_trail()
                }
                // iStorage.
                ("$istorage_allocate", 1) => {
                    let mut index = 0;
                    loop {
                        if !self.istorage.contains_key(&index) {
                            self.istorage.entry(index).or_insert_with(Vec::new);
                            break;
                        }
                        index += 1;
                    }
                    let num = Num::from(Number::from(index));
                    self.registers[1] = Cell::Con(Constant::Number(num));
                    self.unify(Addr::Reg(0), Addr::Reg(1));
                }
                ("$istorage_deallocate", 1) => {
                    let a0 = self.deref(Addr::Reg(0));
                    let index = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n.to_usize().unwrap(),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let _ = self.istorage.remove(&index);
                }
                ("$istorage_push", 2) => {
                    let lshift = |h: usize, cell: Cell| -> Cell {
                        match cell {
                            Cell::Ref(Addr::Heap(a)) => {
                                Cell::Ref(Addr::Heap(a - h))
                            }
                            Cell::Lis(a) => Cell::Lis(a - h),
                            Cell::Str(a) => Cell::Str(a - h),
                            cell => cell,
                        }
                    };
                    let a0 = self.deref(Addr::Reg(0));
                    let index = match self.store(a0) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n.to_usize().unwrap(),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let mut heap = Vec::new();
                    let reserve = 2 * self.registers.len();
                    if self
                        .istorage
                        .get_mut(&index)
                        .unwrap()
                        .try_reserve(reserve)
                        .is_err()
                    {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    let h = self.h;
                    let reserve = self.registers.len() + self.heap.len();
                    if self.heap.try_reserve(reserve).is_err() {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    let cell = self.copy_term(true, Addr::Reg(1));
                    if heap.try_reserve_exact(self.h - h).is_err() {
                        self.heap.truncate(h);
                        self.h = h;
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    heap.extend(
                        self.heap.drain(h..).map(|cell| lshift(h, cell)),
                    );
                    /*
                    let heap: Vec<_> = self
                        .heap
                        .drain(h..)
                        .map(|cell| lshift(h, cell))
                        .collect();
                    // */
                    self.h = h;
                    let cell = lshift(h, cell);
                    let vec = self.istorage.get_mut(&index).unwrap();
                    vec.push((cell, heap));
                }
                ("$istorage_read", 4) => {
                    let rshift = |h: usize, cell: Cell| -> Cell {
                        match cell {
                            Cell::Ref(Addr::Heap(a)) => {
                                Cell::Ref(Addr::Heap(a + h))
                            }
                            Cell::Lis(a) => Cell::Lis(a + h),
                            Cell::Str(a) => Cell::Str(a + h),
                            cell => cell,
                        }
                    };
                    let a0 = self.deref(Addr::Reg(0));
                    let rev = match self.store(a0) {
                        Cell::Con(Constant::Atom(s)) => match &**s {
                            "forward" => false,
                            "backward" => true,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let a1 = self.deref(Addr::Reg(1));
                    let index = match self.store(a1) {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n.to_usize().unwrap(),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    let cell_heaps = &self.istorage[&index];
                    let reserve = self.registers.len()
                        + 2 * cell_heaps.len()
                        + cell_heaps
                            .iter()
                            .map(|&(_, ref heap)| heap.len())
                            .sum::<usize>()
                        + 1;
                    // let mut cells = Vec::with_capacity(cell_heaps.len());
                    let mut cells = Vec::new();
                    if self.heap.try_reserve(reserve).is_err()
                        || cells.try_reserve(cell_heaps.len()).is_err()
                    {
                        let cell = self.memory_error(false, pi);
                        self.registers[0] = cell;
                        pi = Pi::from((Atom::from("throw"), 1));
                        continue;
                    }
                    let a3 = self.deref(Addr::Reg(3));
                    let mut list = match self.store(a3).clone() {
                        Cell::Ref(Addr::Stack(_)) if !cell_heaps.is_empty() => {
                            let h = self.h;
                            let a = Addr::Heap(h);
                            let cell = Cell::Ref(a);
                            self.heap.push(cell.clone());
                            self.h += 1;
                            self.bind(a3, a);
                            cell
                        }
                        cell => cell,
                    };
                    let cell_heaps = &self.istorage[&index];
                    let mut iters =
                        (cell_heaps.iter(), cell_heaps.iter().rev());
                    let iter: &mut dyn Iterator<Item = _> =
                        if rev { &mut iters.1 } else { &mut iters.0 };
                    for (cell, heap) in iter {
                        let h = self.h;
                        let len = heap.len();
                        self.heap.extend(
                            heap.iter().cloned().map(|cell| rshift(h, cell)),
                        );
                        self.h += len;
                        cells.push(rshift(h, cell.clone()));
                    }
                    for cell in cells.into_iter().rev() {
                        let h = self.h;
                        self.heap.push(cell);
                        self.heap.push(list);
                        self.h += 2;

                        list = Cell::Lis(h);
                    }
                    self.registers[4] = list;

                    self.unify(Addr::Reg(2), Addr::Reg(4));
                }
                _ if self.predicate_address(&pi).is_some() => {
                    self.p = self.predicate_address(&pi).unwrap()
                }
                (s, arity) => {
                    let throw = Pi::from((Atom::from("throw"), 1));
                    match self.predicate_address(&throw) {
                        Some(_p) => {
                            let category =
                                Constant::Atom(Atom::from("procedure"));
                            let culprit;
                            let c0 = Cell::Con(Constant::Atom(Atom::from(s)));
                            let num = Num::from(Number::from(arity));
                            let c1 = Cell::Con(Constant::Number(num));
                            let fn0 = Cell::Fn(Pi::from((Atom::from("/"), 2)));

                            let h = self.h;
                            culprit = Cell::Str(h + 1);
                            // PutStructure
                            self.heap.push(culprit.clone()); // (/)/2
                            self.heap.push(fn0);
                            self.h += 2;
                            // PutConstant
                            self.heap.push(c0);
                            self.heap.push(c1);
                            self.h += 2;

                            pi = match self.code_pi(p) {
                                Some(pi) => pi,
                                None => Pi::from((Atom::from("call"), 1)),
                            };
                            let cell =
                                self.existence_error(category, culprit, pi);
                            self.registers[0] = cell;

                            pi = throw;
                            self.noa = pi.arity();
                            self.p = _p;
                        }
                        None => {
                            panic!("throw/1 isn't defined. Found: {:?}", pi)
                        }
                    }
                }
            }
            break;
        }
    }
}
