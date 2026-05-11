use crate::{Float, Integer, Rational};

use ryu;

use std::cmp::Ordering;
use std::error;
use std::fmt;
use std::hash::Hash;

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

// TODO: Avoid conversion to f64.

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Number {
    Ratio(Rational),
    Float(Float),
    Int(Integer),
}

impl From<Rational> for Number {
    fn from(r: Rational) -> Number {
        Number::Ratio(r)
    }
}

impl TryFrom<f64> for Number {
    type Error = Error;

    fn try_from(f: f64) -> Result<Number, Self::Error> {
        if f.is_finite() {
            Ok(Number::Float(Float::from(f)))
        } else {
            Err(Error::FloatOverflow)
        }
    }
}

impl From<Float> for Number {
    fn from(f: Float) -> Number {
        Number::Float(f)
    }
}

impl<T: Into<Integer>> From<T> for Number {
    fn from(n: T) -> Number {
        Number::Int(n.into())
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Number::Ratio(r) => write!(f, "{}", r),
            Number::Ratio(r) => write!(f, "{}r{}", r.numer(), r.denom()),
            Number::Float(f0) => {
                let z = Float::from(0.0);
                let f0 = match f0.cmp(&z) {
                    Ordering::Equal => z,
                    Ordering::Less | Ordering::Greater => f0.clone(),
                };
                let mut formatter = ryu::Buffer::new();
                let s = formatter.format_finite(f0.to_f64().unwrap());
                match s.find('.') {
                    Some(_) => write!(f, "{}", s),
                    None => match s.find('e') {
                        Some(i) => {
                            let (s0, s1) = s.split_at(i);
                            write!(f, "{}.0{}", s0, s1)
                        }
                        None => write!(f, "{}.0", s),
                    },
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
            Number::Ratio(r) => Number::Ratio(r.abs()),
            Number::Float(f) => {
                Number::Float(Float::from(f.to_f64().unwrap().abs()))
            }
            Number::Int(n) => Number::Int(n.abs()),
        }
    }

    pub fn compare(n0: &Number, n1: &Number) -> Result<Ordering, Error> {
        match (n0, n1) {
            (Number::Ratio(r0), Number::Ratio(r1)) => Ok(r0.cmp(r1)),
            (Number::Ratio(r), Number::Float(f)) => match r.to_f64() {
                Some(f0) if f0.is_finite() => Ok(Float::from(f0).cmp(f)),
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r), Number::Int(n)) => {
                if *r.denom() == Integer::from(1) {
                    Ok(r.numer().cmp(n))
                } else {
                    Ok(r.cmp(&Rational::from(n.clone())))
                }
            }
            (Number::Float(f), Number::Ratio(r)) => match r.to_f64() {
                Some(f0) if f0.is_finite() => Ok(f.cmp(&Float::from(f0))),
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Float(f1)) => Ok(f0.cmp(f1)),
            (Number::Float(f), Number::Int(n)) => match n.to_f64() {
                Some(f0) if f0.is_finite() => Ok(f.cmp(&Float::from(f0))),
                _ => Err(Error::FloatOverflow),
            },

            (Number::Int(n), Number::Ratio(r)) => {
                if *r.denom() == Integer::from(1) {
                    Ok(n.cmp(r.numer()))
                } else {
                    Ok(Rational::from(n.clone()).cmp(r))
                }
            }
            (Number::Int(n), Number::Float(f)) => match n.to_f64() {
                Some(f0) if f0.is_finite() => Ok(Float::from(f0).cmp(f)),
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => Ok(n0.cmp(n1)),
        }
    }

    pub fn sign(&self) -> Number {
        match self {
            Number::Ratio(r) => {
                let r0 = Rational::from(0);
                match r.cmp(&r0) {
                    Ordering::Less => Number::Ratio(Rational::from(-1)),
                    Ordering::Equal => Number::Ratio(r0),
                    Ordering::Greater => Number::Ratio(Rational::from(1)),
                }
            }
            Number::Float(f) => {
                let f0 = Float::from(0.0);
                match f.cmp(&f0) {
                    Ordering::Less => Number::Float(Float::from(-1.0)),
                    Ordering::Equal => Number::Float(f0),
                    Ordering::Greater => Number::Float(Float::from(1.0)),
                }
            }
            Number::Int(n) => {
                let n0 = Integer::from(0);
                match n.cmp(&n0) {
                    Ordering::Less => Number::Int(Integer::from(-1)),
                    Ordering::Equal => Number::Int(n0),
                    Ordering::Greater => Number::Int(Integer::from(1)),
                }
            }
        }
    }

    pub fn to_rational(&self) -> Option<Rational> {
        match self {
            Number::Ratio(r) => Some(r.clone()),
            Number::Float(f) => Rational::try_from(f.to_f64().unwrap()).ok(),
            Number::Int(n) => Some(Rational::from(n.clone())),
        }
    }

    pub fn to_float(&self) -> Option<Float> {
        match self {
            Number::Ratio(r) => match r.to_f64() {
                Some(f) if f.is_finite() => Some(Float::from(f)),
                _ => None,
            },
            Number::Float(f) => Some(f.clone()),
            Number::Int(n) => match n.to_f64() {
                Some(f) if f.is_finite() => Some(Float::from(f)),
                _ => None,
            },
        }
    }

    pub fn floor(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::from((*r).floor()),
            Number::Float(f) => {
                Number::from(Float::from(f.to_f64().unwrap().floor()))
            }
            n @ Number::Int(_) => n.clone(),
        }
    }

    pub fn ceil(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::from(r.ceil()),
            Number::Float(f) => {
                Number::from(Float::from(f.to_f64().unwrap().ceil()))
            }
            n @ Number::Int(_) => n.clone(),
        }
    }

    pub fn trunc(&self) -> Number {
        match self {
            Number::Ratio(r) => Number::from(r.trunc()),
            Number::Float(f) => {
                Number::from(Float::from(f.to_f64().unwrap().trunc()))
            }
            n @ Number::Int(_) => n.clone(),
        }
    }

    pub fn div_rem(&self, other: &Number) -> Result<(Number, Number), Error> {
        match other {
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = r0.clone() / r1;
                let r = r0.clone() - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = f0 / f1;
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = r0.clone() / n1;
                let r = r0.clone() - q.clone() * n1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f0 = f0.to_f64().unwrap();
                let f1 = f1.to_f64().unwrap();
                let q = f0 / f1;
                let r = f0 - q * f1;
                if q.is_finite() && r.is_finite() {
                    Ok((
                        Number::from(Float::from(q)),
                        Number::from(Float::from(r)),
                    ))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = f0 / f1;
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = f0 / f1;
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let (q, r) = n0.div_rem(n1);
                Ok((Number::Int(q), Number::Int(r)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0.clone());
                let q = n0.clone() / r1;
                let r = n0 - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = f0 / f1;
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }

    pub fn div_rem_ceil(
        &self,
        other: &Number,
    ) -> Result<(Number, Number), Error> {
        match other {
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = (r0.clone() / r1).ceil();
                let r = r0.clone() - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = (f0 / f1).ceil();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = (r0.clone() / n1).ceil();
                let r = r0.clone() - q.clone() * n1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f0 = f0.to_f64().unwrap();
                let f1 = f1.to_f64().unwrap();
                let q = (f0 / f1).ceil();
                let r = f0 - q * f1;
                if q.is_finite() && r.is_finite() {
                    Ok((
                        Number::from(Float::from(q)),
                        Number::from(Float::from(r)),
                    ))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = (f0 / f1).ceil();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = (f0 / f1).ceil();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let (q, r) = n0.div_rem_ceil(n1);
                Ok((Number::Int(q), Number::Int(r)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0.clone());
                let q = (n0.clone() / r1).ceil();
                let r = n0 - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = (f0 / f1).ceil();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }

    pub fn div_rem_floor(
        &self,
        other: &Number,
    ) -> Result<(Number, Number), Error> {
        match other {
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = (r0.clone() / r1).floor();
                let r = r0.clone() - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = (f0 / f1).floor();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = (r0.clone() / n1).floor();
                let r = r0.clone() - q.clone() * n1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f0 = f0.to_f64().unwrap();
                let f1 = f1.to_f64().unwrap();
                let q = (f0 / f1).floor();
                let r = f0 - q * f1;
                if q.is_finite() && r.is_finite() {
                    Ok((
                        Number::from(Float::from(q)),
                        Number::from(Float::from(r)),
                    ))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = (f0 / f1).floor();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = (f0 / f1).floor();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let (q, r) = n0.div_rem_floor(n1);
                Ok((Number::Int(q), Number::Int(r)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0.clone());
                let q = (n0.clone() / r1).floor();
                let r = n0 - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = (f0 / f1).floor();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }

    /*
    pub fn div_rem_trunc(
        &self,
        other: &Number,
    ) -> Result<(Number, Number), Error> {
        match other {
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = (r0.clone() / r1).trunc();
                let r = r0.clone() - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = (f0 / f1).trunc();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = (r0.clone() / n1).trunc();
                let r = r0.clone() - q.clone() * n1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f0 = f0.to_f64().unwrap();
                let f1 = f1.to_f64().unwrap();
                let q = (f0 / f1).trunc();
                let r = f0 - q * f1;
                if q.is_finite() && r.is_finite() {
                    Ok((
                        Number::from(Float::from(q)),
                        Number::from(Float::from(r)),
                    ))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = (f0 / f1).trunc();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f0 = f0.to_f64().unwrap();
                    let q = (f0 / f1).trunc();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let (q, r) = n0.div_rem_trunc(n1);
                Ok((Number::Int(q), Number::Int(r)))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0.clone());
                let q = (n0.clone() / r1).trunc();
                let r = n0 - q.clone() * r1;
                Ok((Number::Ratio(q), Number::Ratio(r)))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f1 = f1.to_f64().unwrap();
                    let q = (f0 / f1).trunc();
                    let r = f0 - q * f1;
                    if q.is_finite() && r.is_finite() {
                        Ok((
                            Number::from(Float::from(q)),
                            Number::from(Float::from(r)),
                        ))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
        }
    }
    // */

    pub fn power(&self, exponent: Number) -> Result<Number, Error> {
        let mut exponent = match exponent {
            Number::Ratio(r) => {
                if *r.denom() == Integer::from(1) {
                    r.numer().clone()
                } else {
                    return Err(Error::Undefined);
                }
            }
            Number::Float(_) => return Err(Error::Undefined),
            Number::Int(n) => n,
        };
        match self {
            Number::Ratio(r) => {
                let one = Integer::from(1);
                let s = exponent.signum();
                let zero = Integer::from(0);
                if s == zero {
                    return Ok(Number::Int(one));
                }
                let mut r = r.clone();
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
                    r = power(r, exponent, Rational::from(1));
                }
                Ok(Number::Ratio(r))
            }
            Number::Float(f) => {
                let one = Integer::from(1);
                let s = exponent.signum();
                if s == Integer::from(0) {
                    return Ok(Number::Float(Float::from(1.0)));
                }
                let mut f = f.to_f64().unwrap();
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
                Ok(Number::Float(Float::from(f)))
            }
            Number::Int(n) => {
                let one = Integer::from(1);
                let s = exponent.signum();
                if s == Integer::from(0) {
                    return Ok(Number::Int(one));
                }
                let mut n = n.clone();
                if s < one {
                    let minus_one = -&one;
                    if !(n == one || n == minus_one) {
                        return Err(Error::Undefined);
                    } else {
                        if exponent.is_even() {
                            return Ok(Number::Int(one));
                        } else {
                            return Ok(Number::Int(minus_one));
                        }
                    }
                }
                if let Some(exponent) = exponent.to_u32() {
                    n = n.pow(exponent);
                } else {
                    n = power(n, exponent, Integer::from(1));
                }
                Ok(Number::Int(n))
            }
        }
    }
}

// https://cp-algorithms.com/algebra/binary-exp.html
fn power<T>(mut a: T, exponent: Integer, one_t: T) -> T
where
    for<'a> T: Clone + Mul<&'a T, Output = T>,
{
    let zero = Integer::from(0);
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
            Number::Ratio(r) => Ok(Number::Ratio(r)),
            Number::Float(f) => Ok(Number::Float(-f)),
            Number::Int(n) => Ok(Number::Int(-n)),
        }
    }
}

impl Neg for &Number {
    type Output = Result<Number, Error>;

    fn neg(self) -> Self::Output {
        match self {
            Number::Ratio(r) => Ok(Number::Ratio(-r)),
            Number::Float(f) => Ok(Number::Float(-f)),
            Number::Int(n) => Ok(Number::Int(-n)),
        }
    }
}

impl Div for Number {
    type Output = Result<Number, Error>;

    fn div(self, other: Self) -> Self::Output {
        match &other {
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = r0 / r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = r0 / Rational::from(n1);
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = f0.to_f64().unwrap() / f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() / f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() / f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 / n1;
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = Rational::from(n0) / r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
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
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = r0 / r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = r0 / Rational::from(n1.clone());
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = f0.to_f64().unwrap() / f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() / f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() / f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 / n1;
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = Rational::from(n0) / r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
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
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let r = r0 / r1.clone();
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = r0 / Rational::from(n1.clone());
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = f0.to_f64().unwrap() / f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() / f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() / f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 / n1.clone();
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = Rational::from(n0.clone()) / r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 / f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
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
        match &other {
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = (r0.clone() / &r1).trunc();
                let r = r0 - q * r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = (r0.clone() / &n1).trunc();
                let r = r0 - q * n1;
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = f0.to_f64().unwrap() % f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() % f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() % f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 % n1;
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0);
                let q = (n0.clone() / &r1).trunc();
                let r = n0 - q * r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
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
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = (r0.clone() / r1).trunc();
                let r = r0 - q * r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = (r0.clone() / n1).trunc();
                let r = r0 - q * n1;
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = f0.to_f64().unwrap() % f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() % f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() % f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 % n1;
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0);
                let q = (n0.clone() / r1).trunc();
                let r = n0 - q * r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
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
            Number::Ratio(r) => {
                if *r.numer() == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Float(f) => {
                if f.to_f64().unwrap() == 0.0 {
                    return Err(Error::ZeroDivisor);
                }
            }
            Number::Int(n) => {
                if *n == Integer::from(0) {
                    return Err(Error::ZeroDivisor);
                }
            }
        }
        match (self, other) {
            (Number::Ratio(r0), Number::Ratio(r1)) => {
                let q = (r0.clone() / r1).trunc();
                let r = r0 - q * r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => match r0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Ratio(r0), Number::Int(n1)) => {
                let q = (r0.clone() / n1).trunc();
                let r = r0 - q * n1;
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                let f = f0.to_f64().unwrap() % f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => match r1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() % f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Float(f0), Number::Int(n1)) => match n1.to_f64() {
                Some(f1) if f1.is_finite() => {
                    let f = f0.to_f64().unwrap() % f1;
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
                    } else {
                        Err(Error::FloatOverflow)
                    }
                }
                _ => Err(Error::FloatOverflow),
            },
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 % n1.clone();
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let n0 = Rational::from(n0.clone());
                let q = (n0.clone() / r1).trunc();
                let r = n0 - q * r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => match n0.to_f64() {
                Some(f0) if f0.is_finite() => {
                    let f = f0 % f1.to_f64().unwrap();
                    if f.is_finite() {
                        Ok(Number::from(Float::from(f)))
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
                let r = r0 $op r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => {
                match r0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        // Number::try_from(f0 $op f1.to_f64().unwrap())
                        let f = f0 $op f1.to_f64().unwrap();
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = r0 $op n1;
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                // Number::try_from(f0.to_f64().unwrap() $op f1.to_f64().unwrap())
                let f = f0.to_f64().unwrap() $op f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => {
                match r1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        // Number::try_from(f0.to_f64().unwrap() $op f1)
                        let f = f0.to_f64().unwrap() $op f1;
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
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
                        // Number::try_from(f0.to_f64().unwrap() $op f1)
                        let f = f0.to_f64().unwrap() $op f1;
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 $op n1;
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = Rational::from(n0.clone()) $op r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => {
                match n0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        // Number::try_from(f0 $op f1.to_f64().unwrap())
                        let f = f0 $op f1.to_f64().unwrap();
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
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
                let r = r0 $op r1.clone();
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => {
                match r0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        // Number::try_from(f0 $op f1.to_f64().unwrap())
                        let f = f0 $op f1.to_f64().unwrap();
                        if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = r0 $op Rational::from(n1.clone());
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                // Number::try_from(f0.to_f64().unwrap() $op f1.to_f64().unwrap())
                let f = f0.to_f64().unwrap() $op f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => {
                match r1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        // Number::try_from(f0.to_f64().unwrap() $op f1)
                        let f = f0.to_f64().unwrap() $op f1;
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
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
                        // Number::try_from(f0.to_f64().unwrap() $op f1)
                        let f = f0.to_f64().unwrap() $op f1;
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 $op n1.clone();
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = Rational::from(n0.clone()) $op r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => {
                match n0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        // Number::try_from(f0 $op f1.to_f64().unwrap())
                        let f = f0 $op f1.to_f64().unwrap();
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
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
                let r = r0 $op r1;
                Ok(Number::Ratio(r))
            }
            (Number::Ratio(r0), Number::Float(f1)) => {
                match r0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        // Number::try_from(f0 $op f1.to_f64().unwrap())
                        let f = f0 $op f1.to_f64().unwrap();
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Ratio(r0), Number::Int(n1)) => {
                let r = r0 $op n1;
                Ok(Number::Ratio(r))
            }
            (Number::Float(f0), Number::Float(f1)) => {
                // Number::try_from(f0.to_f64().unwrap() $op f1.to_f64().unwrap())
                let f = f0.to_f64().unwrap() $op f1.to_f64().unwrap();
                if f.is_finite() {
                    Ok(Number::from(Float::from(f)))
                } else {
                    Err(Error::FloatOverflow)
                }
            }
            (Number::Float(f0), Number::Ratio(r1)) => {
                match r1.to_f64() {
                    Some(f1) if f1.is_finite() => {
                        // Number::try_from(f0.to_f64().unwrap() $op f1)
                        let f = f0.to_f64().unwrap() $op f1;
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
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
                        // Number::try_from(f0.to_f64().unwrap() $op f1)
                        let f = f0.to_f64().unwrap() $op f1;
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
                        } else {
                            Err(Error::FloatOverflow)
                        }
                    }
                    _ => Err(Error::FloatOverflow),
                }
            }
            (Number::Int(n0), Number::Int(n1)) => {
                let n = n0 $op n1;
                Ok(Number::Int(n))
            }
            (Number::Int(n0), Number::Ratio(r1)) => {
                let r = Rational::from(n0.clone()) $op r1;
                Ok(Number::Ratio(r))
            }
            (Number::Int(n0), Number::Float(f1)) => {
                match n0.to_f64() {
                    Some(f0) if f0.is_finite() => {
                        // Number::try_from(f0 $op f1.to_f64().unwrap())
                        let f = f0 $op f1.to_f64().unwrap();
                        if f.is_finite() {
                            Ok(Number::from(Float::from(f)))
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
