use prolog::{number, Atom, Constant, Num, Number, PInteger};

use crate::machine::Machine;
use crate::machine::{Addr, Cell};
use crate::predicate::Pi;

use std::cmp::Ordering;

impl Machine {
    pub(super) fn number_error(&mut self, err: number::Error) -> Cell {
        let atom = Atom::from("is");
        let arity = 2;
        // error(evaluation_error(Category),A/N))
        let c0 = {
            let atom = Atom::from(err.to_string());
            Cell::Con(Constant::Atom(atom))
        };
        let c1 = Cell::Con(Constant::Atom(atom));
        let num = Num::from(Number::from(arity));
        let c2 = Cell::Con(Constant::Number(num));
        let fn0 = Cell::Fn(Pi(Atom::from("evaluation_error"), 1));
        let fn1 = Cell::Fn(Pi(Atom::from("/"), 2));
        let fn2 = Cell::Fn(Pi(Atom::from("error"), 2));
        let h = self.h;
        // PutStructure
        self.heap.push(Cell::Str(h + 1)); // evaluation_error/1
        self.heap.push(fn0);
        self.h += 2;
        // PutConstant
        self.heap.push(c0);
        self.h += 1;

        // PutStructure
        self.heap.push(Cell::Str(h + 4)); // (/)/2
        self.heap.push(fn1);
        self.h += 2;
        // PutConstant
        self.heap.push(c1);
        self.heap.push(c2);
        self.h += 2;

        // PutStructure
        self.heap.push(Cell::Str(h + 8)); // error/2
        self.heap.push(fn2);
        self.h += 2;
        // PutConstant
        self.heap.push(Cell::Str(h + 1));
        self.heap.push(Cell::Str(h + 4)); // (/)/2
        self.h += 2;

        Cell::Str(h + 8)
    }

    pub(super) fn compare_numbers(&mut self) -> Result<(), Cell> {
        let a1 = self.deref(Addr::Reg(1));
        let a2 = self.deref(Addr::Reg(2));
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n2 = match self.store(a2) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match Number::compare(&n1, &n2) {
            Ok(ordering) => {
                let (atom, min, max) = match ordering {
                    Ordering::Less => (Atom::from("<"), a1, a2),
                    Ordering::Equal => (Atom::from("="), a1, a2),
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
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn ratio_numer_denom(&mut self) -> Result<(), Cell> {
        use prolog::number::PRational;

        let a0 = self.deref(Addr::Reg(0));
        if self.is_unbound(a0) {
            let a1 = self.deref(Addr::Reg(1));
            let a2 = self.deref(Addr::Reg(2));
            let n1 = match self.store(a1) {
                Cell::Con(Constant::Number(n)) => match &**n {
                    Number::Int(n) => n.clone(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            let n2 = match self.store(a2) {
                Cell::Con(Constant::Number(n)) => match &**n {
                    Number::Int(n) => n.clone(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            let n = Number::from(PRational::from((n1, n2)));
            let num = Num::from(n);
            self.registers[3] = Cell::Con(Constant::Number(num));
            self.unify(Addr::Reg(0), Addr::Reg(3));
        } else {
            let n0 = match self.store(a0) {
                Cell::Con(Constant::Number(n)) => match &**n {
                    Number::Ratio(r) => r.clone(),
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            };
            let (n, d) = n0.into();
            let num = Num::from(Number::from(n));
            self.registers[3] = Cell::Con(Constant::Number(num));
            self.unify(Addr::Reg(1), Addr::Reg(3));
            if self.fail {
                return Ok(());
            }
            let num = Num::from(Number::from(d));
            self.registers[3] = Cell::Con(Constant::Number(num));
            self.unify(Addr::Reg(2), Addr::Reg(3));
        }
        Ok(())
    }

    pub(super) fn add(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match (*n0).clone() + &*n1 {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn sub(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match (*n0).clone() - &*n1 {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn mul(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match (*n0).clone() * &*n1 {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn div_rem_floor(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match n0.div_rem_floor(&n1) {
            Ok((q, r)) => {
                let num = Num::from(q);
                self.registers[4] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(4));
                if self.fail {
                    return Ok(());
                }
                let num = Num::from(r);
                self.registers[4] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(3), Addr::Reg(4));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn div(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match (*n0).clone() / &*n1 {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn rem(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match (*n0).clone() % &*n1 {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn neg(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match -(*n0).clone() {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn sign(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = n0.sign();
        let num = Num::from(n);
        self.registers[2] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }

    pub(super) fn powi(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match n0.power((*n1).clone()) {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn powf(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let f0 = match n0.to_f64() {
            Some(f) if f.is_finite() => f,
            _ => return Err(self.number_error(number::Error::FloatOverflow)),
        };
        let f1 = match n1.to_f64() {
            Some(f) if f.is_finite() => f,
            _ => return Err(self.number_error(number::Error::FloatOverflow)),
        };
        match f0.powf(f1) {
            f if f.is_finite() => {
                let n = Number::from(f);
                let num = Num::from(n);
                self.registers[3] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(2), Addr::Reg(3));
                Ok(())
            }
            f if f.is_nan() => Err(self.number_error(number::Error::Undefined)),
            _ => Err(self.number_error(number::Error::FloatOverflow)),
        }
    }

    pub(super) fn float(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let f0 = match n0.to_f64() {
            Some(f) if f.is_finite() => Ok(Number::from(f)),
            _ => Err(number::Error::FloatOverflow),
        };
        match f0 {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn log2(&mut self) -> Result<(), Cell> {
        use prolog::number::PRational;

        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match Number::compare(&n0, &Number::from(0)).unwrap() {
            Ordering::Greater => (),
            _ => return Err(self.number_error(number::Error::Undefined)),
        }
        let n = match &*n0 {
            Number::Ratio(r0) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => Ok(Number::from(f0.log2())),
                _ => {
                    let (t, _) = r0.trunc().into();
                    let msb = t.bits();
                    let mut m = PInteger::from(0);
                    m.set_bit(msb, true);
                    let r = PRational::from((t, m));
                    let f = r.to_f64().unwrap().log2();
                    Ok(Number::from(msb as f64 + f))
                }
            },
            Number::Float(f0) => Ok(Number::from(f0.log2())),
            Number::Int(n0) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => Ok(Number::from(f0.log2())),
                _ => {
                    let msb = n0.bits();
                    let mut m = PInteger::from(0);
                    m.set_bit(msb, true);
                    let r = PRational::from((n0.clone(), m));
                    let f = r.to_f64().unwrap().log2();
                    Ok(Number::from(msb as f64 + f))
                }
            },
        };
        match n {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn ceil(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.ceil() {
            Number::Ratio(r0) => {
                let (n, _) = r0.into();
                Number::from(n)
            }
            Number::Float(f0) => {
                let n = PInteger::try_from_f64(*f0).unwrap();
                Number::from(n)
            }
            n @ Number::Int(_) => n,
        };
        let num = Num::from(n);
        self.registers[2] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }

    pub(super) fn floor(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.floor() {
            Number::Ratio(r0) => {
                let (n, _) = r0.into();
                Number::from(n)
            }
            Number::Float(f0) => {
                let n = PInteger::try_from_f64(*f0).unwrap();
                Number::from(n)
            }
            n @ Number::Int(_) => n,
        };
        let num = Num::from(n);
        self.registers[2] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }

    pub(super) fn truncate(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.trunc() {
            Number::Ratio(r0) => {
                let (n, _) = r0.into();
                Number::from(n)
            }
            Number::Float(f0) => {
                let n = PInteger::try_from_f64(*f0).unwrap();
                Number::from(n)
            }
            n @ Number::Int(_) => n,
        };
        let num = Num::from(n);
        self.registers[2] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }

    pub(super) fn cos(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.to_f64() {
            Some(f) if f.is_finite() => Ok(Number::from(f.cos())),
            _ => Err(number::Error::FloatOverflow),
        };
        match n {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn sin(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.to_f64() {
            Some(f) if f.is_finite() => Ok(Number::from(f.sin())),
            _ => Err(number::Error::FloatOverflow),
        };
        match n {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn atan(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.to_f64() {
            Some(f) if f.is_finite() => Ok(Number::from(f.atan())),
            _ => Err(number::Error::FloatOverflow),
        };
        match n {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn exp(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        let n = match n0.to_f64() {
            Some(f) if f.is_finite() => Ok(Number::from(f.exp())),
            _ => Err(number::Error::FloatOverflow),
        };
        match n {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    pub(super) fn sqrt(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => n.clone(),
            _ => unreachable!(),
        };
        match Number::compare(&n0, &Number::from(0)).unwrap() {
            Ordering::Less => {
                return Err(self.number_error(number::Error::Undefined))
            }
            _ => (),
        }
        let n = match n0.to_f64() {
            Some(f) if f.is_finite() => Ok(Number::from(f.sqrt())),
            _ => Err(number::Error::FloatOverflow),
        };
        match n {
            Ok(n) => {
                let num = Num::from(n);
                self.registers[2] = Cell::Con(Constant::Number(num));
                self.unify(Addr::Reg(1), Addr::Reg(2));
                Ok(())
            }
            Err(e) => Err(self.number_error(e)),
        }
    }

    // Integer only.
    pub(super) fn rshift(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        if n1 < PInteger::from(0) {
            panic!()
        }
        let n = if let Some(0) = n0.to_isize() {
            Number::Int(n0)
        } else {
            let mut n = n0;
            let mut n1 = n1;
            loop {
                if let Some(0) = n.to_isize() {
                    break;
                }
                match n1.to_u32() {
                    Some(n1) => {
                        n >>= n1;
                        break;
                    }
                    None => {
                        n >>= u32::MAX;
                        n1 -= u32::MAX;
                    }
                }
            }
            Number::from(n)
        };
        let num = Num::from(n);
        self.registers[3] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(2), Addr::Reg(3));
        Ok(())
    }

    pub(super) fn lshift(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        if n1 < PInteger::from(0) {
            panic!()
        }
        let n = if let Some(0) = n0.to_isize() {
            Number::Int(n0)
        } else {
            let mut n = n0;
            let mut n1 = n1;
            loop {
                match n1.to_u32() {
                    Some(n1) => {
                        n <<= n1;
                        break;
                    }
                    None => {
                        n <<= u32::MAX;
                        n1 -= u32::MAX;
                    }
                }
            }
            Number::from(n)
        };
        let num = Num::from(n);
        self.registers[3] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(2), Addr::Reg(3));
        Ok(())
    }

    pub(super) fn bit_and(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n = Number::from(n0 & n1);
        let num = Num::from(n);
        self.registers[3] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(2), Addr::Reg(3));
        Ok(())
    }

    pub(super) fn bit_or(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n1 = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n = Number::from(n0 | n1);
        let num = Num::from(n);
        self.registers[3] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(2), Addr::Reg(3));
        Ok(())
    }

    pub(super) fn bit_complement(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let n0 = match self.store(a0) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.clone(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let n = Number::from(!n0);
        let num = Num::from(n);
        self.registers[2] = Cell::Con(Constant::Number(num));
        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }
}
