use prolog_number::Number;
use prolog_parser::{ast, Parser, Term};
use prolog_parser::{Atom, Constant};

use crate::clause;
use crate::clause::Clause;
use crate::codegen;
use crate::instructions::{
    Choice, Control, Cut, Get, Instr, Put, Reg, Set, Unify,
};
use crate::machine::{Addr, Cell, Machine};
use crate::stream::Mode;

use std::convert::TryFrom;

impl Machine {
    pub(super) fn assemble(&mut self) {
        let usize_from = |a: Addr| -> usize {
            match self.store(a) {
                Cell::Con(Constant::Number(number)) => match &**number {
                    Number::Int(n) => n.to_usize().unwrap(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
        };
        let constant_from = |a: Addr| -> Constant {
            match self.store(a) {
                Cell::Con(c) => c.clone(),
                _ => unreachable!(),
            }
        };
        let reg_from = |a: Addr| -> Reg {
            let h = match *self.store(a) {
                Cell::Str(h) => h,
                _ => unreachable!(),
            };
            let n = match self.heap[h + 1] {
                Cell::Con(Constant::Number(ref number)) => match &**number {
                    Number::Int(n) => n.to_usize().unwrap(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            match self.heap[h] {
                Cell::Fn(ref pi) => match pi.pair() {
                    ("x", 1) => Reg::X(n),
                    ("y", 1) => Reg::Y(n),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
        };
        let pi_from = |a: Addr| -> clause::Pi {
            let h = match *self.store(a) {
                Cell::Str(h) => h,
                _ => unreachable!(),
            };
            match self.heap[h] {
                Cell::Fn(ref pi) if pi.pair() == ("/", 2) => (),
                _ => unreachable!(),
            }
            let atom = match self.heap[h + 1] {
                Cell::Con(Constant::Atom(ref atom)) => atom.clone(),
                _ => unreachable!(),
            };
            let arity = match self.heap[h + 2] {
                Cell::Con(Constant::Number(ref number)) => match &**number {
                    Number::Int(n) => n.to_usize().unwrap(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            clause::Pi(atom, arity)
        };

        let a0 = self.deref(Addr::Reg(0));
        let pi = pi_from(a0);
        let a1 = self.deref(Addr::Reg(1));
        let mut a = match *self.store(a1) {
            Cell::Lis(a) => a,
            _ => unreachable!(),
        };
        let mut addrs = Vec::new();
        loop {
            addrs.push(self.deref(Addr::Heap(a)));
            a = match self.heap[a + 1] {
                Cell::Lis(a) => a,
                Cell::Con(Constant::Atom(ref atom)) if &**atom == "[]" => break,
                _ => unreachable!(),
            };
        }

        let mut code = Vec::new();
        for addr in addrs {
            let h = match *self.store(addr) {
                Cell::Str(a) => a,
                _ => unreachable!(),
            };
            let pi = if let Cell::Fn(ref pi) = self.heap[h] {
                pi
            } else {
                unreachable!()
            };
            let instr = match pi.pair() {
                ("put", 2) => {
                    let i = match reg_from(Addr::Heap(h + 2)) {
                        Reg::X(i) => i,
                        Reg::Y(_) => unreachable!(),
                    };
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Con(Constant::Atom(ref atom)) => {
                            (clause::Pi(atom.clone(), 0), None)
                        }
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), Some(a)),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("variable", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Put::Variable(v, i))
                        }
                        ("value", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Put::Value(v, i))
                        }
                        ("unsafe_value", 1) => {
                            let a = a.unwrap();
                            let n = match reg_from(Addr::Heap(a + 1)) {
                                Reg::Y(n) => n,
                                Reg::X(_) => unreachable!(),
                            };
                            Instr::from(Put::UnsafeValue(n, i))
                        }
                        ("structure", 1) => {
                            let a = a.unwrap();
                            let pi = pi_from(Addr::Heap(a + 1));
                            Instr::from(Put::Structure(pi, i))
                        }
                        ("list", 0) => Instr::from(Get::List(i)),
                        ("constant", 1) => {
                            let a = a.unwrap();
                            let c = constant_from(Addr::Heap(a + 1));
                            Instr::from(Put::Constant(c, i))
                        }
                        _ => unreachable!(),
                    }
                }
                ("get", 2) => {
                    let i = match reg_from(Addr::Heap(h + 2)) {
                        Reg::X(i) => i,
                        Reg::Y(_) => unreachable!(),
                    };
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Con(Constant::Atom(ref atom)) => {
                            (clause::Pi(atom.clone(), 0), None)
                        }
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), Some(a)),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("variable", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Get::Variable(v, i))
                        }
                        ("value", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Get::Value(v, i))
                        }
                        ("structure", 1) => {
                            let a = a.unwrap();
                            let pi = pi_from(Addr::Heap(a + 1));
                            Instr::from(Get::Structure(pi, i))
                        }
                        ("list", 0) => Instr::from(Get::List(i)),
                        ("constant", 1) => {
                            let a = a.unwrap();
                            let c = constant_from(Addr::Heap(a + 1));
                            Instr::from(Get::Constant(c, i))
                        }
                        _ => unreachable!(),
                    }
                }
                ("set", 1) => {
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), a),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("variable", 1) => {
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Set::Variable(v))
                        }
                        ("value", 1) => {
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Set::Value(v))
                        }
                        ("local_value", 1) => {
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Set::Value(v))
                        }
                        ("constant", 1) => {
                            let c = constant_from(Addr::Heap(a + 1));
                            Instr::from(Set::Constant(c))
                        }
                        ("void", 1) => {
                            let n = usize_from(Addr::Heap(a + 1));
                            Instr::from(Set::Void(n))
                        }
                        _ => unreachable!(),
                    }
                }
                ("unify", 1) => {
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), a),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("variable", 1) => {
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Unify::Variable(v))
                        }
                        ("value", 1) => {
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Unify::Value(v))
                        }
                        ("local_value", 1) => {
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Unify::Value(v))
                        }
                        ("constant", 1) => {
                            let c = constant_from(Addr::Heap(a + 1));
                            Instr::from(Unify::Constant(c))
                        }
                        ("void", 1) => {
                            let n = usize_from(Addr::Heap(a + 1));
                            Instr::from(Unify::Void(n))
                        }
                        _ => unreachable!(),
                    }
                }
                ("control", 1) => {
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Con(Constant::Atom(ref atom)) => {
                            (clause::Pi(atom.clone(), 0), None)
                        }
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), Some(a)),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("allocate", 1) => {
                            let a = a.unwrap();
                            let n = usize_from(Addr::Heap(a + 1));
                            Instr::from(Control::Allocate(n))
                        }
                        ("deallocate", 0) => Instr::from(Control::Deallocate),
                        ("call", 1) => {
                            let a = a.unwrap();
                            let pi = pi_from(Addr::Heap(a + 1));
                            Instr::from(Control::Call(pi))
                        }
                        ("execute", 1) => {
                            let a = a.unwrap();
                            let pi = pi_from(Addr::Heap(a + 1));
                            Instr::from(Control::Execute(pi))
                        }
                        ("proceed", 0) => Instr::from(Control::Proceed),
                        _ => unreachable!(),
                    }
                }
                ("choice", 1) => {
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Con(Constant::Atom(ref atom)) => {
                            (clause::Pi(atom.clone(), 0), None)
                        }
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), Some(a)),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("try_me_else", 1) => {
                            let a = a.unwrap();
                            let n = usize_from(Addr::Heap(a + 1));
                            Instr::from(Choice::TryMeElse(n))
                        }
                        ("retry_me_else", 1) => {
                            let a = a.unwrap();
                            let n = usize_from(Addr::Heap(a + 1));
                            Instr::from(Choice::RetryMeElse(n))
                        }
                        ("trust_me", 0) => Instr::from(Choice::TrustMe),
                        _ => unreachable!(),
                    }
                }
                // ("indexing", 1) => {}
                ("cut", 1) => {
                    let (pi, a) = match self.heap[h + 1] {
                        Cell::Con(Constant::Atom(ref atom)) => {
                            (clause::Pi(atom.clone(), 0), None)
                        }
                        Cell::Str(a) => match self.heap[a] {
                            Cell::Fn(ref pi) => (pi.clone(), Some(a)),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    };
                    match pi.pair() {
                        ("block", 0) => Instr::from(Cut::BlockCut),
                        ("neck", 0) => Instr::from(Cut::NeckCut),
                        ("get_level", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Cut::GetLevel(v))
                        }
                        ("set_level", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Cut::SetLevel(v))
                        }
                        ("cut", 1) => {
                            let a = a.unwrap();
                            let v = reg_from(Addr::Heap(a + 1));
                            Instr::from(Cut::Cut(v))
                        }
                        _ => unreachable!(),
                    }
                }
                // pair => unreachable!("{:?}", pair),
                _ => unreachable!(),
            };
            code.push(instr);
        }
        // code.iter().for_each(|instr| eprintln!("{:?}", instr));
        let code_addr = self.codes.len();
        self.codes.append(&mut code);
        // What if the predicate already exists? Overwrite?
        // The predicate cannot be overwritten in-place (it may be in
        // execution).
        self.pi_code.insert(pi, code_addr);
    }

    pub(super) fn disassemble(&mut self) {
        let pi_from = |a: Addr| -> clause::Pi {
            let h = match *self.store(a) {
                Cell::Str(h) => h,
                _ => unreachable!(),
            };
            match self.heap[h] {
                Cell::Fn(ref pi) if pi.pair() == ("/", 2) => (),
                _ => unreachable!(),
            }
            let atom = match self.heap[h + 1] {
                Cell::Con(Constant::Atom(ref atom)) => atom.clone(),
                _ => unreachable!(),
            };
            let arity = match self.heap[h + 2] {
                Cell::Con(Constant::Number(ref number)) => match &**number {
                    Number::Int(n) => n.to_usize().unwrap(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            clause::Pi(atom, arity)
        };
        let build = |m: &mut Machine, atom: Atom, args: &[Cell]| -> Cell {
            let arity = args.len();
            if arity == 0 {
                Cell::Con(Constant::Atom(atom))
            } else {
                let pi = clause::Pi(atom, args.len());
                let fn0 = Cell::Fn(pi);
                let h = m.h;
                let cell = Cell::Str(h + 1);
                // PutStructure
                m.heap.push(cell.clone());
                m.heap.push(fn0);
                m.h += 2;
                // SetValue
                m.heap.extend_from_slice(args);
                m.h += args.len();
                cell
            }
        };
        let build_register = |m: &mut Machine, v: Reg| -> Cell {
            let (s, constant) = match v {
                Reg::X(n) => ("x", Constant::from(Number::from(n))),
                Reg::Y(n) => ("y", Constant::from(Number::from(n))),
            };
            build(m, Atom::from(s), &[Cell::Con(constant)])
        };
        let build_pi = |m: &mut Machine, pi: clause::Pi| -> Cell {
            let clause::Pi(atom, arity) = pi;
            let cell0 = Cell::Con(Constant::Atom(atom));
            let cell1 = Cell::Con(Constant::from(Number::from(arity)));
            build(m, Atom::from("/"), &[cell0, cell1])
        };

        let a0 = self.deref(Addr::Reg(0));
        let pi = pi_from(a0);
        let a1 = self.deref(Addr::Reg(1));

        let mut code = Vec::new();
        // TODO: How to handle system predicate?
        // What if it isn't in the database (does not exist)?
        if let Some(p) = self.code(&pi) {
            let mut exit = 0;
            for instr in &self.codes[p..] {
                code.push(instr.clone());
                match instr {
                    Instr::Control(Control::Execute(_) | Control::Proceed)
                        if exit == 0 =>
                    {
                        break
                    }
                    Instr::Choice(Choice::TryMeElse(_)) => exit += 1,
                    Instr::Choice(Choice::TrustMe) => exit -= 1,
                    _ => (),
                }
            }
        }
        // code.iter().for_each(|instr| eprintln!("{:?}", instr));
        let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
        for instr in code.into_iter().rev() {
            let cell = match instr {
                Instr::Put(instr) => {
                    let (cell0, cell1) = match instr {
                        Put::Variable(v, i) => {
                            let cell0 = build_register(self, v);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("variable"), &[cell0]);
                            (cell, cell1)
                        }
                        Put::Value(v, i) => {
                            let cell0 = build_register(self, v);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("value"), &[cell0]);
                            (cell, cell1)
                        }
                        Put::UnsafeValue(n, i) => {
                            let cell0 = build_register(self, Reg::Y(n));
                            let cell1 = build_register(self, Reg::X(i));
                            let cell = build(
                                self,
                                Atom::from("unsafe_value"),
                                &[cell0],
                            );
                            (cell, cell1)
                        }
                        Put::Structure(f, i) => {
                            let cell0 = build_pi(self, f);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("structure"), &[cell0]);
                            (cell, cell1)
                        }
                        Put::List(i) => {
                            let cell =
                                Cell::Con(Constant::Atom(Atom::from("list")));
                            let cell1 = build_register(self, Reg::X(i));
                            (cell, cell1)
                        }
                        Put::Constant(c, i) => {
                            let cell0 = Cell::Con(c);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("constant"), &[cell0]);
                            (cell, cell1)
                        }
                    };
                    build(self, Atom::from("put"), &[cell0, cell1])
                }
                Instr::Get(instr) => {
                    let (cell0, cell1) = match instr {
                        Get::Variable(v, i) => {
                            let cell0 = build_register(self, v);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("variable"), &[cell0]);
                            (cell, cell1)
                        }
                        Get::Value(v, i) => {
                            let cell0 = build_register(self, v);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("value"), &[cell0]);
                            (cell, cell1)
                        }
                        Get::Structure(f, i) => {
                            let cell0 = build_pi(self, f);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("structure"), &[cell0]);
                            (cell, cell1)
                        }
                        Get::List(i) => {
                            let cell =
                                Cell::Con(Constant::Atom(Atom::from("list")));
                            let cell1 = build_register(self, Reg::X(i));
                            (cell, cell1)
                        }
                        Get::Constant(c, i) => {
                            let cell0 = Cell::Con(c);
                            let cell1 = build_register(self, Reg::X(i));
                            let cell =
                                build(self, Atom::from("constant"), &[cell0]);
                            (cell, cell1)
                        }
                    };
                    build(self, Atom::from("get"), &[cell0, cell1])
                }
                Instr::Set(instr) => {
                    let cell = match instr {
                        Set::Variable(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("variable"), &[cell])
                        }
                        Set::Value(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("value"), &[cell])
                        }
                        Set::LocalValue(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("local_value"), &[cell])
                        }
                        Set::Constant(c) => {
                            let cell = Cell::Con(c);
                            build(self, Atom::from("constant"), &[cell])
                        }
                        Set::Void(n) => {
                            let cell =
                                Cell::Con(Constant::from(Number::from(n)));
                            build(self, Atom::from("void"), &[cell])
                        }
                    };
                    build(self, Atom::from("set"), &[cell])
                }
                Instr::Unify(instr) => {
                    let cell = match instr {
                        Unify::Variable(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("variable"), &[cell])
                        }
                        Unify::Value(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("value"), &[cell])
                        }
                        Unify::LocalValue(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("local_value"), &[cell])
                        }
                        Unify::Constant(c) => {
                            let cell = Cell::Con(c);
                            build(self, Atom::from("constant"), &[cell])
                        }
                        Unify::Void(n) => {
                            let cell =
                                Cell::Con(Constant::from(Number::from(n)));
                            build(self, Atom::from("void"), &[cell])
                        }
                    };
                    build(self, Atom::from("unify"), &[cell])
                }
                Instr::Control(instr) => {
                    let cell = match instr {
                        Control::Allocate(n) => {
                            let cell =
                                Cell::Con(Constant::from(Number::from(n)));
                            build(self, Atom::from("allocate"), &[cell])
                        }
                        Control::Deallocate => {
                            build(self, Atom::from("deallocate"), &[])
                        }
                        Control::Call(pi) => {
                            let cell = build_pi(self, pi);
                            build(self, Atom::from("call"), &[cell])
                        }
                        Control::Execute(pi) => {
                            let cell = build_pi(self, pi);
                            build(self, Atom::from("execute"), &[cell])
                        }
                        Control::Proceed => {
                            build(self, Atom::from("proceed"), &[])
                        }
                    };
                    build(self, Atom::from("control"), &[cell])
                }
                Instr::Choice(instr) => {
                    let cell = match instr {
                        Choice::TryMeElse(n) => {
                            let cell =
                                Cell::Con(Constant::from(Number::from(n)));
                            build(self, Atom::from("try_me_else"), &[cell])
                        }
                        Choice::RetryMeElse(n) => {
                            let cell =
                                Cell::Con(Constant::from(Number::from(n)));
                            build(self, Atom::from("retry_me_else"), &[cell])
                        }
                        Choice::TrustMe => {
                            // Cell::Con(Constant::Atom(Atom::from("trust_me")))
                            build(self, Atom::from("trust_me"), &[])
                        }
                    };
                    build(self, Atom::from("choice"), &[cell])
                }
                // Instr::Indexing(instr) => panic!(),
                Instr::Cut(instr) => {
                    let cell = match instr {
                        Cut::BlockCut => build(self, Atom::from("block"), &[]),
                        Cut::NeckCut => build(self, Atom::from("neck"), &[]),
                        Cut::GetLevel(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("get_level"), &[cell])
                        }
                        Cut::SetLevel(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("set_level"), &[cell])
                        }
                        Cut::Cut(v) => {
                            let cell = build_register(self, v);
                            build(self, Atom::from("cut"), &[cell])
                        }
                    };
                    build(self, Atom::from("cut"), &[cell])
                }
            };

            let h = self.h;
            self.heap.push(cell);
            self.heap.push(list);
            self.h += 2;
            list = Cell::Lis(h);
        }

        self.registers[2] = list;
        self.unify(a1, Addr::Reg(2));
    }

    pub(super) fn compile(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("$compile"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let mut stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => (),
            Mode::Write(_) => {
                let operation = Constant::Atom(Atom::from("input"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
        }
        let mut clauses = Vec::with_capacity(16);
        let term;
        loop {
            let mut stream = ast::parsing_stream(&mut stream).unwrap();
            let clause = {
                let mut parser =
                    Parser::new(&mut stream, self.flags.lexer, &self.ops);
                let term = match parser.read_term() {
                    Ok(term) => term,
                    Err(ast::ParserError::UnexpectedEof) => {
                        let eof_atom = Atom::from("end_of_file");
                        term = Term::Atomic(Constant::Atom(eof_atom));
                        break;
                    }
                    Err(e) => {
                        eprintln!("Error: {:?}", e);
                        continue;
                    }
                };
                // println!("Term: {:?}", term);
                // Clause::from(term)
                // TODO: Return proper error.
                match Clause::try_from(term) {
                    Ok(clause) => clause,
                    Err(Term::Compound(atom, ..)) if &*atom == ":-" => {
                        eprintln!("Error: Inadmissible rule.");
                        continue;
                    }
                    _ => {
                        eprintln!("Error: Inadmissible fact.");
                        continue;
                    }
                }
            };
            // println!("Clause: {:?}", clause);
            match clause {
                Clause::Fact(Term::Atomic(Constant::Atom(atom)))
                    if &*atom == "end_of_file" =>
                {
                    term = Term::Atomic(Constant::Atom(atom));
                    break;
                }
                Clause::Fact(Term::Compound(atom, args))
                    if &*atom == "?-" && args.len() == 1 =>
                {
                    term = Term::Compound(atom, args);
                    break;
                }
                clause => clauses.push(clause),
            }
        }

        {
            let (pis, codes) = codegen::compile_predicates(&clauses);
            // eprintln!("{:?}", &clauses);
            // eprintln!("{:?}", &pis);
            codes
                .into_iter()
                .zip(pis.into_iter())
                // .inspect(|p| eprintln!("{:?}", (&p.1, &p.0)))
                .for_each(|(mut code, pi)| {
                    let code_addr = self.codes.len();
                    let has_cut = code[1..].iter().any(|i| match i {
                        Instr::Cut(_) => true,
                        _ => false,
                    });
                    self.codes.append(&mut code);
                    if has_cut {
                        self.pi_code.insert(pi, code_addr);
                    } else {
                        self.pi_code.insert(pi, code_addr + 1);
                    }
                });
        }
        let (cell, _, _, _) = self.term_to_heap(term);

        self.registers[2] = cell;
        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }
}
