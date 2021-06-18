use crate::{PInteger, PRational};

use ordered_float::OrderedFloat;

use std::cmp::Ordering;
use std::error;
use std::fmt;
use std::hash::Hash;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Error {
    FloatOverflow,
    Undefined,
    ZeroDivisor,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::FloatOverflow => write!(f, "float_overflow"),
            Error::Undefined => write!(f, "undefined"),
            Error::ZeroDivisor => write!(f, "zero_divisor"),
        }
    }
}

impl error::Error for Error {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Number {
    Ratio(Rc<PRational>),
    Float(OrderedFloat<f64>),
    Int(Rc<PInteger>),
}

impl From<PRational> for Number {
    fn from(r: PRational) -> Number {
        Number::Ratio(Rc::new(r))
    }
}

impl From<f64> for Number {
    fn from(f: f64) -> Number {
        Number::Float(OrderedFloat(f))
    }
}

impl From<OrderedFloat<f64>> for Number {
    fn from(f: OrderedFloat<f64>) -> Number {
        Number::Float(f)
    }
}

impl<T: Into<PInteger>> From<T> for Number {
    fn from(n: T) -> Number {
        Number::Int(Rc::new(n.into()))
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Number::Ratio(r) => write!(f, "{}", r),
            Number::Float(f0) => {
                /*
                use std::io::{Cursor, Write};

                // 20 spaces.
                let mut s = String::from("                    ")
                let mut cursor = Cursor::new(&mut s);
                write!(&mut cursor, "{}", f0);
                // */
                let s = f0.to_string();
                if s.contains('.') {
                    write!(f, "{}", s)
                } else {
                    write!(f, "{}.0", s)
                }
            }
            Number::Int(n) => write!(f, "{}", n),
        }
    }
}

impl Number {
    pub fn is_rational(&self) -> bool {
        if let Number::Ratio(_) = self {
            true
        } else {
            false
        }
    }

    pub fn is_float(&self) -> bool {
        if let Number::Float(_) = self {
            true
        } else {
            false
        }
    }

    pub fn is_integer(&self) -> bool {
        match self {
            Number::Int(_) => true,
            _ => false,
        }
    }

    pub fn abs(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::Ratio(Rc::new((*r).abs())),
            Number::Float(f) => Number::Float(OrderedFloat((*f).abs())),
            Number::Int(n) => Number::Int(Rc::new((*n).abs())),
        }
    }

    pub fn compare(n0: &Number, n1: &Number) -> Result<Ordering, Error> {
        match (n0, n1) {
            (Number::Ratio(r0), Number::Ratio(r1)) => Ok(r0.cmp(r1)),
            (Number::Ratio(r), Number::Float(f)) => match r.to_f64() {
                Some(f0) if f0.is_finite() => Ok(OrderedFloat(f0).cmp(f)),
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r), Number::Int(n)) => {
                if *r.denom() == PInteger::from(1) {
                    Ok((*r).numer().cmp(&*n))
                } else {
                    Ok((**r).cmp(&PRational::from((**n).clone())))
                }
            }
            (Number::Float(f), Number::Ratio(r)) => match r.to_f64() {
                Some(f0) if f0.is_finite() => Ok(f.cmp(&OrderedFloat(f0))),
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Float(f1)) => Ok(f0.cmp(f1)),
            (Number::Float(f), Number::Int(n)) => match n.to_f64() {
                Some(f0) if f0.is_finite() => Ok(f.cmp(&OrderedFloat(f0))),
                _ => Err(Error::FloatOverflow),
            },

            (Number::Int(n), Number::Ratio(r)) => {
                if *r.denom() == PInteger::from(1) {
                    Ok((**n).cmp(r.numer()))
                } else {
                    Ok(PRational::from((**n).clone()).cmp(r))
                }
            }
            (Number::Int(n), Number::Float(f)) => match n.to_f64() {
                Some(f0) if f0.is_finite() => Ok(OrderedFloat(f0).cmp(f)),
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => Ok(n0.cmp(n1)),
        }
    }

    pub fn sign(&self) -> Number {
        match self {
            Number::Ratio(r) => {
                let r0 = PRational::from(0);
                match (**r).cmp(&r0) {
                    Ordering::Less => {
                        Number::Ratio(Rc::new(PRational::from(-1)))
                    }
                    Ordering::Equal => Number::Ratio(Rc::new(r0)),
                    Ordering::Greater => {
                        Number::Ratio(Rc::new(PRational::from(1)))
                    }
                }
            }
            Number::Float(f) => {
                let f0 = OrderedFloat(0.0);
                match f.cmp(&f0) {
                    Ordering::Less => Number::Float(OrderedFloat(-1.0)),
                    Ordering::Equal => Number::Float(f0),
                    Ordering::Greater => Number::Float(OrderedFloat(1.0)),
                }
            }
            Number::Int(n) => {
                let n0 = PInteger::from(0);
                match (**n).cmp(&n0) {
                    Ordering::Less => Number::Int(Rc::new(PInteger::from(-1))),
                    Ordering::Equal => Number::Int(Rc::new(n0)),
                    Ordering::Greater => {
                        Number::Int(Rc::new(PInteger::from(1)))
                    }
                }
            }
        }
    }

    pub fn floor(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::from((*r).floor()),
            Number::Float(f) => Number::from(f.floor()),
            n @ Number::Int(_) => n.clone(),
        }
    }

    pub fn ceil(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::from((*r).ceil()),
            Number::Float(f) => Number::from(f.ceil()),
            n @ Number::Int(_) => n.clone(),
        }
    }

    pub fn trunc(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::from((*r).trunc()),
            Number::Float(f) => Number::from(f.trunc()),
            n @ Number::Int(_) => n.clone(),
        }
    }

    pub fn div_rem_floor(
        &self,
        other: &Number,
    ) -> Result<(Number, Number), Error> {
        match other {
            Number::Ratio(ref r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(ref f) => {
                if *f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(ref n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = ((**r0).clone() / &**r1).floor();
                let r = (**r0).clone() - q.clone() * &**r1;
                Ok((Number::Ratio(Rc::new(q)), Number::Ratio(Rc::new(r))))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let q = (f0 / **f1).floor();
                    let r = f0 - q * **f1;
                    if r.is_finite() {
                        Ok((Number::from(q), Number::from(r)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = ((**r0).clone() / &**n1).floor();
                let r = (**r0).clone() - q.clone() * &**n1;
                Ok((Number::Ratio(Rc::new(q)), Number::Ratio(Rc::new(r))))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let q = (**f0 / **f1).floor();
                    let r = **f0 - q * **f1;
                if r.is_finite() {
                    Ok((Number::from(q), Number::from(r)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let q = (**f0 / f1).floor();
                    let r = **f0 - q * f1;
                    if r.is_finite() {
                        Ok((Number::from(q), Number::from(r)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let q = (**f0 / f1).floor();
                    let r = **f0 - q * f1;
                    if r.is_finite() {
                        Ok((Number::from(q), Number::from(r)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let (q, r) = (**n0).div_rem_floor(&**n1);
                Ok((Number::Int(Rc::new(q)), Number::Int(Rc::new(r))))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = PRational::from((**n0).clone());
                let q = (n0.clone() / &**r1).floor();
                let r = n0 - q.clone() * &**r1;
                Ok((Number::Ratio(Rc::new(q)), Number::Ratio(Rc::new(r))))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let q = (f0 / **f1).floor();
                    let r = f0 - q * **f1;
                    if r.is_finite() {
                        Ok((Number::from(q), Number::from(r)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }

    pub fn power(&self, exponent: Number) -> Result<Number, Error> {
        let mut exponent = match exponent {
            Number::Ratio(r) => {
                if *r.denom() == PInteger::from(1) {
                    r.numer().clone()
                } else {
                    return Err(Error::Undefined);
                }
            }
            Number::Float(_) => return Err(Error::Undefined),
            Number::Int(n) => (*n).clone(),
        };
        match self {
            Number::Ratio(r) => {
                let one = PInteger::from(1);
                let s = exponent.signum();
                let zero = PInteger::from(0);
                if s == zero {
                    return Ok(Number::Int(Rc::new(one)));
                }
                let mut r = (**r).clone();
                if s < one {
                    if *r.numer() == zero {
                        return Err(Error::Undefined);
                    }
                    r = r.recip();
                    exponent = -exponent;
                }
                if let Some(exponent) = exponent.to_i32() {
                    r = r.pow(exponent);
                } else {
                    r = power(r, exponent, PRational::from(1));
                }
                Ok(Number::Ratio(Rc::new(r)))
            }
            Number::Float(f) => {
                let one = PInteger::from(1);
                let s = exponent.signum();
                if s == PInteger::from(0) {
                    return Ok(Number::Float(OrderedFloat(1.0)));
                }
                let mut f = **f;
                if s < one {
                    if f == 0.0 {
                        return Err(Error::Undefined);
                    }
                    f = 1.0 / f;
                    exponent = -exponent;
                }
                if let Some(exponent) = exponent.to_i32() {
                    f = f.powi(exponent);
                } else {
                    f = power(f, exponent, 1.0);
                }
                Ok(Number::Float(OrderedFloat(f)))
            }
            Number::Int(n) => {
                let one = PInteger::from(1);
                let s = exponent.signum();
                if s == PInteger::from(0) {
                    return Ok(Number::Int(Rc::new(one)));
                }
                let mut n = (**n).clone();
                if s < one {
                    let minus_one = -&one;
                    if !(n == one || n == minus_one) {
                        return Err(Error::Undefined);
                    } else {
                        if exponent.is_even() {
                            return Ok(Number::Int(Rc::new(one)));
                        } else {
                            return Ok(Number::Int(Rc::new(minus_one)));
                        }
                    }
                }
                if let Some(exponent) = exponent.to_u32() {
                    n = n.pow(exponent);
                } else {
                    n = power(n, exponent, PInteger::from(1));
                }
                Ok(Number::Int(Rc::new(n)))
            }
        }
    }

    pub fn to_f64(&self) -> Option<f64> {
        match self {
            Number::Ratio(r) => r.to_f64(),
            Number::Float(f) => Some(**f),
            Number::Int(n) => n.to_f64(),
        }
    }
}

// https://cp-algorithms.com/algebra/binary-exp.html
fn power<T>(mut a: T, exponent: PInteger, one_t: T) -> T
where
    for<'a> T: Clone + Mul<&'a T, Output = T>,
{
    let zero = PInteger::from(0);
    if exponent == zero {
        return one_t;
    }
    let mut exponent = exponent.abs();
    let mut res = one_t;
    while exponent > zero {
        if exponent.is_odd() {
            res = res * &a;
        }
        a = a.clone() * &a;
        exponent >>= 1;
    }
    a
}

// Operations.

use std::ops::Neg;
use std::ops::{Add, Div, Mul, Rem, Sub};

impl Neg for Number {
    type Output = Result<Number, Error>;

    fn neg(self) -> Self::Output {
        match self {
            Number::Ratio(r) => Ok(Number::Ratio(Rc::new(-(*r).clone()))),
            Number::Float(f) => Ok(Number::Float(-f)),
            Number::Int(n) => Ok(Number::Int(Rc::new(-(*n).clone()))),
        }
    }
}

impl Neg for &Number {
    type Output = Result<Number, Error>;

    fn neg(self) -> Self::Output {
        match self {
            Number::Ratio(r) => Ok(Number::Ratio(Rc::new(-(**r).clone()))),
            Number::Float(f) => Ok(Number::Float(-f)),
            Number::Int(n) => Ok(Number::Int(Rc::new(-(**n).clone()))),
        }
    }
}

impl Div for Number {
    type Output = Result<Number, Error>;

    fn div(self, other: Self) -> Self::Output {
        match &other {
            Number::Ratio(r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if **f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = (*r0).clone() / &*r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / *f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = (*r0).clone() / PRational::from((*n1).clone());
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = *f0 / *f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 / f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 / f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (*n0).clone() / &*n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = PRational::from((*n0).clone());
                let q = (n0.clone() / &*r1).trunc();
                let r = n0 - q * &*r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % *f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
}

impl Div<&Number> for Number {
    type Output = Result<Number, Error>;

    fn div(self, other: &Self) -> Self::Output {
        match other {
            Number::Ratio(r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if **f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = (*r0).clone() / &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = (*r0).clone() / PRational::from((**n1).clone());
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = *f0 / **f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 / f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 / f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (*n0).clone() / &**n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = PRational::from((*n0).clone()) / &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
}

impl Div for &Number {
    type Output = Result<Number, Error>;

    fn div(self, other: Self) -> Self::Output {
        match other {
            Number::Ratio(r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if **f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = (**r0).clone() / &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = (**r0).clone() / &**n1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = **f0 / **f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = **f0 / f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = **f0 / f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (**n0).clone() / &**n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n = PRational::from((**n0).clone()) / &**r1;
                Ok(Number::Ratio(Rc::new(n)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
}

impl Rem for Number {
    type Output = Result<Number, Error>;

    fn rem(self, other: Self) -> Self::Output {
        match other {
            Number::Ratio(ref r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(ref f) => {
                if *f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(ref n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = ((*r0).clone() / &*r1).trunc();
                let r = (*r0).clone() - q * &*r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % *f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = ((*r0).clone() / &*n1).trunc();
                let r = (*r0).clone() - q * &*n1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = *f0 % *f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 % f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 % f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (*n0).clone() % &*n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = PRational::from((*n0).clone());
                let q = (n0.clone() / &*r1).trunc();
                let r = n0 - q * &*r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % *f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
}

impl Rem<&Number> for Number {
    type Output = Result<Number, Error>;

    fn rem(self, other: &Self) -> Self::Output {
        match other {
            Number::Ratio(ref r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(ref f) => {
                if **f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(ref n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = ((*r0).clone() / &**r1).trunc();
                let r = (*r0).clone() - q * &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = ((*r0).clone() / &**n1).trunc();
                let r = (*r0).clone() - q * &**n1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = *f0 % **f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 % f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = *f0 % f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (*n0).clone() % &**n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = PRational::from((*n0).clone());
                let q = (n0.clone() / &**r1).trunc();
                let r = n0 - q * &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
}

impl Rem for &Number {
    type Output = Result<Number, Error>;

    fn rem(self, other: Self) -> Self::Output {
        match other {
            Number::Ratio(ref r) => {
                if *r.numer() == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(ref f) => {
                if *f == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(ref n) => {
                if **n == PInteger::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = ((**r0).clone() / &**r1).trunc();
                let r = (**r0).clone() - q * &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = ((**r0).clone() / &**n1).trunc();
                let r = (**r0).clone() - q * &**n1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = **f0 % **f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = **f0 % f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = **f0 % f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (**n0).clone() % &**n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = PRational::from((**n0).clone());
                let q = (n0.clone() / &**r1).trunc();
                let r = n0 - q * &**r1;
                Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % **f1;
                    if f.is_finite() {
                        Ok(Number::from(f))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
}

macro_rules! impl_trait_method_op {
    ($trait:ident, $method:ident, $op:tt) => {
impl $trait for Number {
    type Output = Result<Number, Error>;

    fn $method(self, other: Self) -> Self::Output {
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = (*r0).clone() $op &*r1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => {
                match r0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        let f = f0 $op *f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = (*r0).clone() $op &*n1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = *f0 $op *f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => {
                match r1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        let f = *f0 $op f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Float(f0), Number::Int(n1)) => {
                match n1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        let f = *f0 $op f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (*n0).clone() $op &*n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = PRational::from((*n0).clone()) $op &*r1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => {
                match n0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        let f = f0 $op *f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
        }
    }
}

impl $trait for &Number {
    type Output = Result<Number, Error>;

    fn $method(self, other: Self) -> Self::Output {
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = (**r0).clone() $op &**r1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => {
                match r0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        let f = f0 $op **f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = (**r0).clone() $op PRational::from((**n1).clone());
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = **f0 $op **f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => {
                match r1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        let f = **f0 $op f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Float(f0), Number::Int(n1)) => {
                match n1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        let f = **f0 $op f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (**n0).clone() $op &**n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = PRational::from((**n0).clone()) $op &**r1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => {
                match n0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        let f = f0 $op **f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
        }
    }
}

impl $trait<&Number> for Number {
    type Output = Result<Number, Error>;

    fn $method(self, other: &Self) -> Self::Output {
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = (*r0).clone() $op &**r1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => {
                match r0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        let f = f0 $op **f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = (*r0).clone() $op &**n1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = *f0 $op **f1;
                if f.is_finite() {
                    Ok(Number::from(f))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => {
                match r1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        let f = *f0 $op f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Float(f0), Number::Int(n1)) => {
                match n1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        let f = *f0 $op f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Int(n0), Number::Int(n1)) => {
                let n = (*n0).clone() $op &**n1;
                Ok(Number::Int(Rc::new(n)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = PRational::from((*n0).clone()) $op &**r1;
                    Ok(Number::Ratio(Rc::new(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => {
                match n0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        let f = f0 $op **f1;
                        if f.is_finite() {
                            Ok(Number::from(f))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
        }
    }
}
    }
}

impl_trait_method_op!(Add, add, +);
impl_trait_method_op!(Sub, sub, -);
impl_trait_method_op!(Mul, mul, *);
// impl_trait_method_op!(Div, div, /);
// impl_trait_method_op!(Rem, rem, %);
