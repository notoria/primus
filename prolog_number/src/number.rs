use crate::{PInteger, PRational};

use ordered_float::OrderedFloat;

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

// #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[derive(Debug, Clone)]
pub enum Number {
    Isize(isize),
    Int(Rc<PInteger>),
    Ratio(Rc<PRational>),
    Float(OrderedFloat<f64>),
}

impl Ord for Number {
    fn cmp(&self, other: &Number) -> Ordering {
        // Isize or Int < Rational < Float
        match (self, other) {
            (Number::Isize(n0), Number::Isize(n1)) => n0.cmp(n1),
            (Number::Isize(n0), Number::Int(n1)) => {
                if let Some(n2) = n1.to_isize() {
                    n0.cmp(&n2)
                } else {
                    PInteger::from(*n0).cmp(&**n1)
                }
            }
            (Number::Isize(_), _) => Ordering::Less,
            // (Number::Isize(n0), Number::Int(n1)) => n0.cmp(n1),
            // (Number::Isize(n0), Number::Ratio(r1)) => n0.cmp(n1),
            // (Number::Isize(n0), Number::Float(f1)) => n0.cmp(n1),
            (Number::Int(n0), Number::Isize(n1)) => {
                if let Some(n2) = n0.to_isize() {
                    n2.cmp(n1)
                } else {
                    (**n0).cmp(&PInteger::from(*n1))
                }
            }
            (Number::Int(n0), Number::Int(n1)) => n0.cmp(n1),
            (Number::Int(_), _) => Ordering::Less,
            // (Number::Int(n0), Number::Isize(n1)) => n0.cmp(n1),
            // (Number::Int(n0), Number::Ratio(r1)) => n0.cmp(n1),
            // (Number::Int(n0), Number::Float(f1)) => n0.cmp(n1),
            (Number::Ratio(r0), Number::Ratio(r1)) => r0.cmp(r1),
            (Number::Ratio(_), Number::Float(_)) => Ordering::Less,
            (Number::Ratio(_), _) => Ordering::Greater,
            // (Number::Ratio(r0), Number::Isize(n1)) => r0.cmp(r1),
            // (Number::Ratio(r0), Number::Int(n1)) => r0.cmp(r1),
            // (Number::Ratio(r0), Number::Float(f1)) => r0.cmp(r1),
            (Number::Float(f0), Number::Float(f1)) => f0.cmp(f1),
            (Number::Float(_), _) => Ordering::Greater,
        }
    }
}

impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Number) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Number) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Number {}

impl Hash for Number {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Number::Isize(n) => n.hash(state),
            Number::Int(n) => {
                if let Some(n0) = n.to_isize() {
                    n0.hash(state)
                } else {
                    n.hash(state)
                }
            }
            Number::Ratio(r) => {
                /*
                if *r.denom() == PInteger::from(1) {
                    let n = r.numer();
                    if let Some(n0) = n.to_isize() {
                        n0.hash(state)
                    } else {
                        n.hash(state)
                    }
                } else {
                    r.hash(state)
                }
                // */
                r.hash(state)
            }
            Number::Float(f) => {
                /*
                if f.fract() == 0. {
                    if let Ok(n) = PInteger::try_from_f64(f.trunc()) {
                        if let Some(n0) = n.to_isize() {
                            n0.hash(state)
                        } else {
                            n.hash(state)
                        }
                    } else {
                        f.hash(state)
                    }
                } else {
                    f.hash(state)
                }
                // */
                f.hash(state)
            }
        }
    }
}

impl From<isize> for Number {
    fn from(n: isize) -> Number {
        Number::Isize(n)
    }
}

impl From<PInteger> for Number {
    fn from(n: PInteger) -> Number {
        if let Some(n0) = n.to_isize() {
            Number::Isize(n0)
        } else {
            Number::Int(Rc::new(n))
        }
    }
}

impl From<PRational> for Number {
    fn from(r: PRational) -> Number {
        /*
        if r.denom() == PInteger::from(1) {
            Number::From(r.numer().clone())
        } else {
            Number::Ratio(Rc::new(r))
        }
        // */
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

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Number::Isize(n) => write!(f, "{}", n),
            Number::Int(n) => write!(f, "{}", n),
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
        }
    }
}

// TODO: Create number from a string.
impl Number {
    pub fn is_integer(&self) -> bool {
        match self {
            Number::Isize(_) | Number::Int(_) => true,
            _ => false,
        }
    }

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

    pub fn to_isize(&self) -> Option<isize> {
        match self {
            Number::Isize(n) => Some(*n),
            Number::Int(n) => n.to_isize(),
            // Number::Rational(r) => r.to_isize(),
            // Number::Float(f) => f.to_isize(),
            // FIXME:
            _ => None,
        }
    }

    // FIXME: Find a better name.
    pub fn partial_cmp2(n0: &Number, n1: &Number) -> Option<Ordering> {
        match (n0, n1) {
            (Number::Isize(n0), Number::Isize(n1)) => Some(n0.cmp(n1)),
            (Number::Isize(n0), Number::Int(n1)) => {
                if let Some(n2) = n1.to_isize() {
                    Some(n0.cmp(&n2))
                } else {
                    Some(PInteger::from(*n0).cmp(&**n1))
                }
            }
            (Number::Isize(n), Number::Ratio(r)) => {
                Some(PRational::from(*n).cmp(&**r))
            }
            (Number::Isize(n), Number::Float(f)) => {
                Some(OrderedFloat(*n as f64).cmp(f))
            }
            (Number::Int(n0), Number::Isize(n1)) => {
                if let Some(n2) = n0.to_isize() {
                    Some(n2.cmp(n1))
                } else {
                    Some((**n0).cmp(&PInteger::from(*n1)))
                }
            }
            (Number::Int(n0), Number::Int(n1)) => Some(n0.cmp(n1)),
            (Number::Int(n), Number::Ratio(r)) => {
                if *r.denom() == PInteger::from(1) {
                    Some((**n).cmp(r.numer()))
                } else {
                    Some(PRational::from((**n).clone()).cmp(r))
                }
            }
            (Number::Int(n), Number::Float(f)) => match n.to_f64() {
                Some(f0) if f0.is_finite() => Some(OrderedFloat(f0).cmp(f)),
                None | Some(_) => None,
            },
            (Number::Ratio(r), Number::Isize(n)) => {
                Some((**r).cmp(&PRational::from(*n)))
            }
            (Number::Ratio(r), Number::Int(n)) => {
                Some((**r).cmp(&PRational::from((**n).clone())))
            }
            (Number::Ratio(r0), Number::Ratio(r1)) => Some(r0.cmp(r1)),
            (Number::Ratio(r), Number::Float(f)) => match r.to_f64() {
                Some(f0) if f0.is_finite() => Some(OrderedFloat(f0).cmp(f)),
                None | Some(_) => None,
            },
            (Number::Float(f), Number::Isize(n)) => {
                Some(f.cmp(&OrderedFloat(*n as f64)))
            }
            (Number::Float(f), Number::Int(n)) => match n.to_f64() {
                Some(f0) if f0.is_finite() => Some(f.cmp(&OrderedFloat(f0))),
                None | Some(_) => None,
            },
            (Number::Float(f), Number::Ratio(r)) => match r.to_f64() {
                Some(f0) if f0.is_finite() => Some(f.cmp(&OrderedFloat(f0))),
                None | Some(_) => None,
            },
            (Number::Float(f0), Number::Float(f1)) => Some(f0.cmp(f1)),
        }
    }
}

// TODO: Implement operations?
