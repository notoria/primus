use crate::term::Atom;

use std::collections::HashMap;
use std::ops::Index;

pub type Priority = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Specifier {
    FY,
    FX,
    XFX,
    YFX,
    XFY,
    YF,
    XF,
}

impl Specifier {
    pub const fn arity(&self) -> usize {
        match self {
            Specifier::FY | Specifier::FX | Specifier::YF | Specifier::XF => 1,
            Specifier::XFX | Specifier::YFX | Specifier::XFY => 2,
        }
    }

    pub const fn to_fixity(&self) -> Fixity {
        match self {
            Specifier::FY | Specifier::FX => Fixity::Pre,
            Specifier::XFX | Specifier::XFY | Specifier::YFX => Fixity::In,
            Specifier::YF | Specifier::XF => Fixity::Post,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Fixity {
    Pre,
    In,
    Post,
}

/// Operator associativity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpAs(Case);

impl OpAs {
    pub const fn new() -> OpAs {
        OpAs(Case::Zero)
    }

    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub const fn len(&self) -> usize {
        self.0.len()
    }

    pub const fn as_slice(&self) -> &[(Specifier, Priority)] {
        self.0.as_slice()
    }

    pub fn insert(
        &mut self,
        op: (Specifier, Priority),
    ) -> Option<(Specifier, Priority)> {
        self.0.insert(op)
    }

    pub fn pop(&mut self) -> Option<(Specifier, Priority)> {
        self.0.pop()
    }

    pub fn remove(
        &mut self,
        op: &(Specifier, Priority),
    ) -> Option<(Specifier, Priority)> {
        self.0.remove(op)
    }
}

impl From<(Specifier, Priority)> for OpAs {
    fn from(op: (Specifier, Priority)) -> OpAs {
        OpAs(Case::One([op]))
    }
}

impl<'a> TryFrom<&'a [(Specifier, Priority)]> for OpAs {
    type Error = &'a [(Specifier, Priority)];
    fn try_from(
        ops: &[(Specifier, Priority)],
    ) -> Result<OpAs, &[(Specifier, Priority)]> {
        match ops.len() {
            0 => Ok(OpAs::new()),
            1 => Ok(OpAs::from(ops[0])),
            2 => {
                let mut opsa = OpAs::from(ops[0]);
                match opsa.insert(ops[1]) {
                    None => Ok(opsa),
                    Some(_) => Err(ops),
                }
            }
            _ => Err(ops),
        }
    }
}

impl Index<usize> for OpAs {
    type Output = (Specifier, Priority);

    fn index(&self, index: usize) -> &Self::Output {
        &self.as_slice()[index]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Case {
    Zero,
    One([(Specifier, Priority); 1]),
    Two([(Specifier, Priority); 2]),
}

impl Case {
    const fn is_empty(&self) -> bool {
        match self {
            Case::Zero => true,
            _ => false,
        }
    }

    const fn len(&self) -> usize {
        match self {
            Case::Zero => 0,
            Case::One(_) => 1,
            Case::Two(_) => 2,
        }
    }

    const fn as_slice(&self) -> &[(Specifier, Priority)] {
        match self {
            Case::Zero => &[],
            Case::One(ops) => ops,
            Case::Two(ops) => ops,
        }
    }

    fn insert(
        &mut self,
        op: (Specifier, Priority),
    ) -> Option<(Specifier, Priority)> {
        match self {
            Case::Zero => {
                *self = Case::One([op]);
                None
            }
            Case::One([op0]) => match (op0.0.to_fixity(), op.0.to_fixity()) {
                (Fixity::Pre, Fixity::Pre) => {
                    let option = Some(*op0);
                    *op0 = op;
                    option
                }
                (Fixity::Pre, _) => {
                    *self = Case::Two([*op0, op]);
                    None
                }
                (_, Fixity::Pre) => {
                    *self = Case::Two([op, *op0]);
                    None
                }
                _ => {
                    let option = Some(*op0);
                    *op0 = op;
                    option
                }
            },
            Case::Two(ops) => {
                let option = match op.0.to_fixity() {
                    Fixity::Pre => {
                        let option = Some(ops[0]);
                        ops[0] = op;
                        option
                    }
                    _ => {
                        let option = Some(ops[1]);
                        ops[1] = op;
                        option
                    }
                };
                ops.sort();
                option
            }
        }
    }

    fn pop(&mut self) -> Option<(Specifier, Priority)> {
        match *self {
            Case::Zero => None,
            Case::One([op]) => {
                *self = Case::Zero;
                Some(op)
            }
            Case::Two([op0, op1]) => {
                *self = Case::One([op0]);
                Some(op1)
            }
        }
    }

    fn remove(
        &mut self,
        op: &(Specifier, Priority),
    ) -> Option<(Specifier, Priority)> {
        match self {
            Case::One([op0]) if op0 == op => {
                *self = Case::Zero;
                Some(*op)
            }
            Case::Two([op0, op1]) if op0 == op => {
                *self = Case::One([*op1]);
                Some(*op)
            }
            Case::Two([op0, op1]) if op1 == op => {
                *self = Case::One([*op0]);
                Some(*op)
            }
            _ => None,
        }
    }
}

pub type Ops = HashMap<Atom, OpAs>;

pub fn default() -> Ops {
    let mut ops = Ops::new();
    ops.insert(
        Atom::from(","),
        OpAs::from((Specifier::XFY, Priority::try_from(1000).unwrap())),
    );
    ops
}
