use prolog::{Atom, Constant, Num, Number};

use crate::machine::{Addr, Cell, Machine, Pi};
// use crate::stack;

use std::cmp::Ordering;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use std::sync::atomic::Ordering as AtomicOrdering;

impl Machine {
    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    pub(crate) fn interrupt_handler(&mut self) {
        if self.interrupt.load(AtomicOrdering::SeqCst) && self.ball.is_empty() {
            let pi = match self.code_pi(self.p) {
                Some(pi) => pi,
                None => Pi(Atom::from("call"), 1),
            };
            let cell = self.interruption_error(pi);
            self.registers[0] = cell;
            self.call(Pi(Atom::from("throw"), 1))
        }
    }

    pub(crate) fn block(&mut self, a0: Addr) {
        if self.is_unbound(a0) {
            let block = self.block;
            let num = Num::from(Number::from(block));
            let constant = Constant::Number(num);
            self.registers[1] = Cell::Con(constant);

            self.unify(a0, Addr::Reg(1));
        } else {
            let block = match self.store(a0) {
                Cell::Con(Constant::Number(n)) => match &**n {
                    Number::Int(n) => n.to_usize().unwrap(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            self.block = block;
        }
    }

    pub(crate) fn ball(&mut self, a0: Addr) {
        if self.is_unbound(a0) {
            let rshift = |h: usize, cell: &Cell| -> Cell {
                match *cell {
                    Cell::Ref(Addr::Heap(a)) => Cell::Ref(Addr::Heap(a + h)),
                    Cell::Lis(a) => Cell::Lis(a + h),
                    Cell::Str(a) => Cell::Str(a + h),
                    ref cell => cell.clone(),
                }
            };
            if !self.ball.is_empty() {
                let h = self.h;
                let len = self.ball.len() - 1;
                self.heap.extend(
                    self.ball[..len].iter().map(|cell| rshift(h, cell)),
                );
                self.h += len;
                let cell = rshift(h, self.ball.last().unwrap());
                self.registers[1] = cell;

                self.unify(a0, Addr::Reg(1));
            } else {
                self.fail = true;
            }
        } else {
            let pi = Pi(Atom::from("$ball"), 1);
            let lshift = |h: usize, cell: Cell| -> Cell {
                match cell {
                    Cell::Ref(Addr::Heap(a)) => Cell::Ref(Addr::Heap(a - h)),
                    Cell::Lis(a) => Cell::Lis(a - h),
                    Cell::Str(a) => Cell::Str(a - h),
                    cell => cell,
                }
            };
            let h = self.h;
            let reserve = self.registers.len() + self.heap.len();
            if self.heap.try_reserve(reserve).is_err() && self.ball.is_empty()
            // Take a leap of faith.
            {
                let cell = self.memory_error(false, pi);
                self.registers[0] = cell;
                self.call(Pi(Atom::from("throw"), 1));
                return;
            }
            let cell = self.copy_term(true, a0);
            self.ball.clear();
            if self.ball.try_reserve_exact(self.h - h + 1).is_err() {
                self.heap.truncate(h);
                self.h = h;
                let cell = self.memory_error(false, pi);
                self.registers[0] = cell;
                self.call(Pi(Atom::from("throw"), 1));
                return;
            }
            self.ball
                .extend(self.heap.drain(h..).map(|cell| lshift(h, cell)));
            self.h = h;
            let cell = lshift(h, cell);
            self.ball.push(cell);
        }
    }

    pub(crate) fn erase_ball(&mut self) {
        self.ball.clear();
    }

    pub(crate) fn clean_block(&mut self, a0: Addr) {
        let old_b = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.to_usize().unwrap(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let b = self.b;
        let n = self.stack[b].num().unwrap();
        if self.stack[b + n + 3].num().unwrap() == old_b {
            let n = self.stack[old_b].num().unwrap();
            self.b = self.stack[old_b + n + 3].num().unwrap();
        }
        match self.b.cmp(&self.e) {
            Ordering::Less => {
                let e = self.e;
                let n = self.stack[e + 2].num().unwrap();
                self.stack.truncate(e + 3 + n);
            }
            Ordering::Greater => {
                let b = self.b;
                let n = self.stack[b].num().unwrap();
                self.stack.truncate(b + n + 8);
            }
            Ordering::Equal => (),
        }
    }
}
