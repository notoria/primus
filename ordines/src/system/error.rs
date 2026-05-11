use prolog::{Atom, Constant, Num, Number};

use crate::machine::{Cell, Machine, Pi};

#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use std::sync::atomic::Ordering as AtomicOrdering;

impl Machine {
    pub(super) fn error(&mut self, name: Atom, args: &[Cell], pi: Pi) -> Cell {
        let (atom, arity) = pi.into();

        let c0 = match args.len() {
            0 => Cell::Con(Constant::Atom(name)),
            arity => {
                let h = self.h;
                let cell = Cell::Str(h + 1);
                self.heap.push(cell.clone());
                self.heap.push(Cell::Fn(Pi::from((name, arity))));
                self.h += 2;
                self.heap.extend_from_slice(args);
                self.h += arity;

                cell
            }
        };
        let c1 = Cell::Con(Constant::Atom(atom));
        let num = Num::from(Number::from(arity));
        let c2 = Cell::Con(Constant::Number(num));
        let fn0 = Cell::Fn(Pi::from((Atom::from("/"), 2)));
        let fn1 = Cell::Fn(Pi::from((Atom::from("error"), 2)));
        let h = self.h;
        let str0 = Cell::Str(h + 1);
        // PutStructure
        self.heap.push(str0.clone()); // (/)/2
        self.heap.push(fn0);
        self.h += 2;
        // PutConstant
        self.heap.push(c1);
        self.heap.push(c2);
        self.h += 2;

        let h = self.h;
        let cell = Cell::Str(h + 1);
        // PutStructure
        self.heap.push(cell.clone()); // error/2
        self.heap.push(fn1);
        self.h += 2;
        // PutConstant
        self.heap.push(c0);
        self.heap.push(str0); // (/)/2
        self.h += 2;

        cell
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    pub(super) fn interruption_error(&mut self, pi: Pi) -> Cell {
        self.interrupt.store(false, AtomicOrdering::SeqCst);
        self.error(Atom::from("$interrupt_thrown"), &[], pi)
    }

    pub(super) fn instantiation_error(&mut self, pi: Pi) -> Cell {
        self.error(Atom::from("instantiation_error"), &[], pi)
    }

    pub(super) fn type_error(
        &mut self,
        ty: Constant,
        culprit: Cell,
        pi: Pi,
    ) -> Cell {
        self.error(Atom::from("type_error"), &[Cell::Con(ty), culprit], pi)
    }

    pub(super) fn existence_error(
        &mut self,
        category: Constant,
        culprit: Cell,
        pi: Pi,
    ) -> Cell {
        self.error(
            Atom::from("existence_error"),
            &[Cell::Con(category), culprit],
            pi,
        )
    }

    pub(super) fn permission_error(
        &mut self,
        operation: Constant,
        ty: Constant,
        culprit: Cell,
        pi: Pi,
    ) -> Cell {
        self.error(
            Atom::from("permission_error"),
            &[Cell::Con(operation), Cell::Con(ty), culprit],
            pi,
        )
    }

    pub(super) fn domain_error(
        &mut self,
        domain: Constant,
        term: Cell,
        pi: Pi,
    ) -> Cell {
        self.error(Atom::from("domain_error"), &[Cell::Con(domain), term], pi)
    }

    pub(super) fn representation_error(
        &mut self,
        flag: Constant,
        pi: Pi,
    ) -> Cell {
        self.error(Atom::from("representation_error"), &[Cell::Con(flag)], pi)
    }

    pub(super) fn syntax_error(&mut self, syntax: Constant, pi: Pi) -> Cell {
        self.error(Atom::from("syntax_error"), &[Cell::Con(syntax)], pi)
    }

    pub(super) fn resource_error(
        &mut self,
        resource: Constant,
        pi: Pi,
    ) -> Cell {
        self.error(Atom::from("resource_error"), &[Cell::Con(resource)], pi)
    }

    pub(super) fn memory_error(&mut self, finite: bool, pi: Pi) -> Cell {
        use crate::machine::Addr;
        use std::cmp;

        let reserve = self.registers.len();
        let heap_reserve = 4 * cmp::max(reserve, self.heap.len());
        self.heap.shrink_to(heap_reserve);
        let frames_reserve = 2 * cmp::max(reserve, self.frames.len());
        self.frames.shrink_to(frames_reserve);
        let stack_reserve = 2 * cmp::max(reserve, self.stack.len());
        self.stack.shrink_to(stack_reserve);
        let trail_reserve = 2 * cmp::max(reserve, self.trail.len());
        self.trail.shrink_to(trail_reserve);
        let code_reserve = 2 * cmp::max(reserve, self.code.len());
        self.code.shrink_to(code_reserve);
        let pi_code_reserve = 2 * cmp::max(reserve, self.pi_code.len());
        self.pi_code.shrink_to(pi_code_reserve);
        let ball_reserve = 2 * cmp::max(reserve, self.ball.len());
        self.ball.shrink_to(ball_reserve);
        if self.ball.is_empty() {
            self.ball.push(Cell::Ref(Addr::Reg(0))); // Dummy.
        }
        let resource = if finite {
            Constant::Atom(Atom::from("finite_memory"))
        } else {
            Constant::Atom(Atom::from("memory"))
        };
        self.resource_error(resource, pi)
    }
}
