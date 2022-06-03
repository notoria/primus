use prolog_number::Number;

use crate::lexer::Token;
use crate::ops::{Ops, Priority, Specifier};
use crate::term::{Atom, Num};
use crate::term::{Constant, Term};

use std::error;
use std::fmt::{self, Debug, Display};

#[derive(Debug)]
pub enum Error {
    IncompleteReduction,
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::IncompleteReduction => {
                f.debug_tuple("incomplete_reduction").finish()
            }
        }
    }
}

impl error::Error for Error {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TermType {
    Atom,
    Number,
    Variable,
    Compound,
    Open,
    OpenCt,
    OpenList,
    OpenCurly,
    HtSep,
    Comma,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ExSpecifier {
    Specifier(Specifier),
    Term(Side),
    Delimiter,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Xterm(TermType, Priority, ExSpecifier, Term);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DoubleQuotes {
    Atom,
    Chars,
    Codes,
}

impl Default for DoubleQuotes {
    fn default() -> DoubleQuotes {
        DoubleQuotes::Chars
    }
}

#[derive(Debug, Clone)]
pub struct Parser<'ops> {
    ops: &'ops Ops,
    dquotes: DoubleQuotes,
    tokens: Vec<Token>,
    stack: Vec<Xterm>,
}

impl<'ops> Parser<'ops> {
    pub fn new(
        ops: &'ops Ops,
        dquotes: DoubleQuotes,
        tokens: Vec<Token>,
    ) -> Parser<'ops> {
        Parser {
            ops,
            dquotes,
            tokens,
            stack: Vec::new(),
        }
    }

    pub fn read_term(&mut self) -> Result<Term, Error> {
        match self.tokens.last() {
            Some(Token::End) => (),
            _ => return Err(Error::IncompleteReduction),
        }
        self.tokens.reverse();
        while self.shift()? {}
        self.reduce(1400);
        if self.stack.len() == 1 {
            match self.stack.pop().unwrap() {
                Xterm(_, _, ExSpecifier::Delimiter, _) => {
                    Err(Error::IncompleteReduction)
                }
                Xterm(
                    TermType::Atom
                    | TermType::Number
                    | TermType::Variable
                    | TermType::Compound,
                    _,
                    _,
                    term,
                ) => Ok(term),
                _ => Err(Error::IncompleteReduction),
            }
        } else {
            Err(Error::IncompleteReduction)
        }
    }

    fn reduce(&mut self, p: usize) {
        if self.stack.len() < 2 {
            return;
        }
        loop {
            if let Some(t0) = self.stack.pop() {
                if let Some(t1) = self.stack.pop() {
                    if let Some(t2) = self.stack.pop() {
                        match (&t0, &t1, &t2) {
                            (
                                Xterm(_, p0, ExSpecifier::Term(_), _),
                                Xterm(
                                    TermType::Atom | TermType::Comma,
                                    p1,
                                    ExSpecifier::Specifier(spec),
                                    Term::Atomic(Constant::Atom(atom)),
                                ),
                                Xterm(_, p2, ExSpecifier::Term(side), _),
                            ) => {
                                match validate_zfz(
                                    p, *spec, *p0, *p1, *p2, *side,
                                ) {
                                    Some(side) => {
                                        let args = vec![t2.3, t0.3];
                                        let term = Xterm(
                                            TermType::Compound,
                                            *p1,
                                            ExSpecifier::Term(side),
                                            Term::Compound(atom.clone(), args),
                                        );
                                        self.stack.push(term);
                                        continue;
                                    }
                                    None => (),
                                }
                            }
                            _ => (),
                        }
                        self.stack.push(t2);
                    }
                    match (&t0, &t1) {
                        (
                            Xterm(
                                TermType::Atom,
                                p0,
                                ExSpecifier::Specifier(spec),
                                Term::Atomic(Constant::Atom(atom)),
                            ),
                            Xterm(_, p1, ExSpecifier::Term(side), _),
                        ) => match validate_zf(p, *spec, *p0, *p1, *side) {
                            Some(side) => {
                                let term = Xterm(
                                    TermType::Compound,
                                    *p0,
                                    ExSpecifier::Term(side),
                                    Term::Compound(atom.clone(), vec![t1.3]),
                                );
                                self.stack.push(term);
                                continue;
                            }
                            None => (),
                        },
                        (
                            Xterm(_, p0, ExSpecifier::Term(side), _),
                            Xterm(
                                TermType::Atom,
                                p1,
                                ExSpecifier::Specifier(spec),
                                Term::Atomic(Constant::Atom(atom)),
                            ),
                        ) => match validate_fz(p, *spec, *p0, *side, *p1) {
                            Some(side) => {
                                let term = Xterm(
                                    TermType::Compound,
                                    *p1,
                                    ExSpecifier::Term(side),
                                    Term::Compound(atom.clone(), vec![t0.3]),
                                );
                                self.stack.push(term);
                                continue;
                            }
                            None => (),
                        },
                        _ => (),
                    }
                    self.stack.push(t1);
                }
                self.stack.push(t0);
            }
            break;
        }
    }

    fn shift_name(&mut self, atom: Atom) {
        match self.ops.get(&atom) {
            None => {
                let term = Xterm(
                    TermType::Atom,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(atom)),
                );
                self.stack.push(term)
            }
            Some(ops) if ops.len() == 1 => {
                let op = ops[0];
                self.reduce(op.1.into());
                let term = Xterm(
                    TermType::Atom,
                    op.1,
                    ExSpecifier::Specifier(op.0),
                    Term::Atomic(Constant::Atom(atom)),
                );
                self.stack.push(term)
            }
            Some(ops) if ops.len() == 2 => {
                match self.tokens.last() {
                    Some(Token::OpenCt) => {
                        self.reduce(ops[1].1.into());
                        let term = Xterm(
                            TermType::Atom,
                            ops[1].1,
                            ExSpecifier::Specifier(ops[1].0),
                            Term::Atomic(Constant::Atom(atom)),
                        );
                        self.stack.push(term);
                        return;
                    }
                    None => {
                        let term = Xterm(
                            TermType::Atom,
                            ops[0].1,
                            ExSpecifier::Specifier(ops[0].0),
                            Term::Atomic(Constant::Atom(atom)),
                        );
                        self.stack.push(term);
                        return;
                    }
                    _ => (),
                }
                self.reduce(ops[1].1.into());
                match self.stack.last() {
                    Some(Xterm(_, _, ExSpecifier::Term(_), _)) => {
                        let term = Xterm(
                            TermType::Atom,
                            ops[1].1,
                            ExSpecifier::Specifier(ops[1].0),
                            Term::Atomic(Constant::Atom(atom)),
                        );
                        self.stack.push(term);
                    }
                    Some(_) | None => {
                        let term = Xterm(
                            TermType::Atom,
                            ops[0].1,
                            ExSpecifier::Specifier(ops[0].0),
                            Term::Atomic(Constant::Atom(atom)),
                        );
                        self.stack.push(term);
                    }
                }
            }
            Some(ops) => panic!("{:?} {:?}", atom, ops),
        }
    }

    fn shift(&mut self) -> Result<bool, Error> {
        match self.tokens.pop().unwrap() {
            Token::Atom(atom) => self.shift_name(atom),
            Token::Variable(v) => {
                let term = Xterm(
                    TermType::Variable,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    Term::Variable(v),
                );
                self.stack.push(term)
            }
            Token::Number(n0) => {
                let n = match self.stack.last() {
                    Some(Xterm(TermType::Atom, _, xspec, atom))
                        if &**atom.name().unwrap() == "-" =>
                    {
                        match xspec {
                            ExSpecifier::Specifier(
                                Specifier::FX | Specifier::FY,
                            )
                            | ExSpecifier::Term(_) => {
                                let _ = self.stack.pop().unwrap();
                                negate_number(n0)
                            }
                            ExSpecifier::Specifier(
                                Specifier::XFX
                                | Specifier::XFY
                                | Specifier::YFX,
                            ) => match self.stack.iter().rev().nth(1) {
                                Some(Xterm(
                                    TermType::Atom,
                                    _,
                                    ExSpecifier::Specifier(_),
                                    _,
                                )) => {
                                    let _ = self.stack.pop().unwrap();
                                    negate_number(n0)
                                }
                                Some(Xterm(
                                    TermType::Atom
                                    | TermType::Number
                                    | TermType::Variable
                                    | TermType::Compound,
                                    ..,
                                )) => n0,
                                _ => {
                                    let _ = self.stack.pop().unwrap();
                                    negate_number(n0)
                                }
                            },
                            _ => n0,
                        }
                    }
                    _ => n0,
                };
                let term = Xterm(
                    TermType::Number,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Number(n)),
                );
                self.stack.push(term)
            }
            Token::DoubleQuotedList(l) => match self.dquotes {
                DoubleQuotes::Atom => {
                    let term = Xterm(
                        TermType::Compound,
                        Priority::try_from(0).unwrap(),
                        ExSpecifier::Term(Side::Right),
                        Term::Atomic(Constant::Atom(Atom::from(l))),
                    );
                    self.stack.push(term)
                }
                DoubleQuotes::Chars => {
                    let dot = Atom::from(".");
                    let mut list =
                        Term::Atomic(Constant::Atom(Atom::from("[]")));
                    for c in l.chars().rev() {
                        let s = String::from(c);
                        let constant = Constant::Atom(Atom::from(s));
                        let args = vec![Term::Atomic(constant), list];

                        list = Term::Compound(dot.clone(), args);
                    }
                    let term = Xterm(
                        TermType::Compound,
                        Priority::try_from(0).unwrap(),
                        ExSpecifier::Term(Side::Right),
                        list,
                    );
                    self.stack.push(term)
                }
                DoubleQuotes::Codes => {
                    let dot = Atom::from(".");
                    let mut list =
                        Term::Atomic(Constant::Atom(Atom::from("[]")));
                    for c in l.chars().rev() {
                        let n = Number::from(c as u32);
                        let constant = Constant::Number(Num::from(n));
                        let args = vec![Term::Atomic(constant), list];

                        list = Term::Compound(dot.clone(), args);
                    }
                    let term = Xterm(
                        TermType::Compound,
                        Priority::try_from(0).unwrap(),
                        ExSpecifier::Term(Side::Right),
                        list,
                    );
                    self.stack.push(term)
                }
            },
            Token::Open => {
                let term = Xterm(
                    TermType::Open,
                    Priority::try_from(1300).unwrap(),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("("))),
                );
                self.stack.push(term)
            }
            Token::OpenCt => {
                let term = Xterm(
                    TermType::OpenCt,
                    Priority::try_from(1300).unwrap(),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("("))),
                );
                self.stack.push(term)
            }
            Token::Close => {
                if !self.reduce_compound()? {
                    // Reduce brackets if it's not possible to reduce a
                    // compound term.
                    self.reduce_brackets()?
                }
            }
            Token::OpenList => {
                let term = Xterm(
                    TermType::OpenList,
                    Priority::try_from(1300).unwrap(),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("["))),
                );
                self.stack.push(term)
            }
            Token::CloseList => self.reduce_list()?,
            Token::OpenCurly => {
                let term = Xterm(
                    TermType::OpenCurly,
                    Priority::try_from(1300).unwrap(),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("{"))),
                );
                self.stack.push(term)
            }
            Token::CloseCurly => self.reduce_curly()?,
            Token::HtSep => {
                self.reduce(1000);
                let term = Xterm(
                    TermType::HtSep,
                    Priority::try_from(1000).unwrap(),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("|"))),
                );
                self.stack.push(term)
            }
            Token::Comma => {
                self.reduce(1000);
                let term = Xterm(
                    TermType::Comma,
                    Priority::try_from(1000).unwrap(),
                    ExSpecifier::Specifier(Specifier::XFY),
                    Term::Atomic(Constant::Atom(Atom::from(","))),
                );
                self.stack.push(term)
            }
            Token::End => return Ok(false),
        }
        Ok(true)
    }

    fn reduce_compound(&mut self) -> Result<bool, Error> {
        self.reduce(1000);
        let comma = Xterm(
            TermType::Comma,
            Priority::try_from(1000).unwrap(),
            ExSpecifier::Specifier(Specifier::XFY),
            Term::Atomic(Constant::Atom(Atom::from(","))),
        );
        let open_ct = Xterm(
            TermType::OpenCt,
            Priority::try_from(1300).unwrap(),
            ExSpecifier::Delimiter,
            Term::Atomic(Constant::Atom(Atom::from("("))),
        );
        let mut arity = 0;
        let mut iter = self.stack.iter().rev();
        loop {
            let term = match iter.next() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match *term {
                Xterm(_, p, ExSpecifier::Term(_), _) if p < 1000 => (),
                Xterm(TermType::Atom, p, _, _) if p > 0 => (),
                _ => return Err(Error::IncompleteReduction),
            }
            arity += 1;
            let term = match iter.next() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match term {
                term if *term == comma => (),
                term if *term == open_ct => break,
                _ => return Ok(false),
            }
        }
        let term = match iter.next() {
            Some(term) => term,
            None => return Ok(false),
        };
        let atom = match term {
            Xterm(
                TermType::Atom,
                _,
                xspec,
                Term::Atomic(Constant::Atom(atom)),
            ) => match xspec {
                ExSpecifier::Specifier(spec) if spec.arity() == 2 => {
                    match iter.next() {
                        Some(term) => match term {
                            Xterm(
                                TermType::Open
                                | TermType::OpenCt
                                | TermType::OpenList
                                | TermType::OpenCurly
                                | TermType::HtSep,
                                ..,
                            ) => (),
                            Xterm(_, _, ExSpecifier::Specifier(_), _) => (),
                            _ => return Ok(false),
                        },
                        None => (),
                    }
                    atom.clone()
                }
                _ => atom.clone(),
            },
            _ => return Ok(false),
        };
        let len = self.stack.len();
        let mut iter = self.stack.drain(len - 2 * arity - 1..).skip(2);
        let mut args = Vec::with_capacity(arity);
        loop {
            match iter.next() {
                Some(Xterm(.., term)) => args.push(term),
                None => break,
            }
            let _ = iter.next();
        }
        let term = Xterm(
            TermType::Compound,
            Priority::try_from(0).unwrap(),
            ExSpecifier::Term(Side::Right),
            Term::Compound(atom, args),
        );
        drop(iter);
        self.stack.push(term);
        Ok(true)
    }

    fn reduce_brackets(&mut self) -> Result<(), Error> {
        self.reduce(1300);
        match self.stack.iter().rev().nth(1) {
            Some(Xterm(
                TermType::Open | TermType::OpenCt,
                p,
                ExSpecifier::Delimiter,
                _,
            )) if *p == 1300 => {
                let term = self.stack.pop().unwrap();
                if let ExSpecifier::Delimiter = term.2 {
                    return Err(Error::IncompleteReduction);
                }
                let term = Xterm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    term.3,
                );
                let _ = self.stack.pop();
                self.stack.push(term);
            }
            _ => return Err(Error::IncompleteReduction),
        }
        Ok(())
    }

    fn reduce_list(&mut self) -> Result<(), Error> {
        match self.stack.last() {
            Some(Xterm(TermType::OpenList, p, ExSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let _ = self.stack.pop();
                let term = Xterm(
                    TermType::Atom,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(Atom::from("[]"))),
                );
                self.stack.push(term);
                return Ok(());
            }
            _ => (),
        }
        self.reduce(1000);
        let dot = Atom::from(".");
        let comma = Xterm(
            TermType::Comma,
            Priority::try_from(1000).unwrap(),
            ExSpecifier::Specifier(Specifier::XFY),
            Term::Atomic(Constant::Atom(Atom::from(","))),
        );
        let open_list = Xterm(
            TermType::OpenList,
            Priority::try_from(1300).unwrap(),
            ExSpecifier::Delimiter,
            Term::Atomic(Constant::Atom(Atom::from("["))),
        );
        let mut list = match self.stack.iter().rev().nth(1) {
            Some(Xterm(TermType::HtSep, p, ExSpecifier::Delimiter, _))
                if *p == 1000 =>
            {
                let term = match self.stack.pop() {
                    Some(term) => term,
                    None => return Err(Error::IncompleteReduction),
                };
                match term {
                    Xterm(_, p, ExSpecifier::Term(_), _) if p < 1000 => (),
                    Xterm(TermType::Atom, p, _, _) if p > 0 => (),
                    _ => return Err(Error::IncompleteReduction),
                }
                let _ = self.stack.pop();
                term.3
            }
            _ => Term::Atomic(Constant::Atom(Atom::from("[]"))),
        };
        loop {
            let term = match self.stack.pop() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match term {
                Xterm(_, p, ExSpecifier::Term(_), _) if p < 1000 => (),
                Xterm(TermType::Atom, p, _, _) if p > 0 => (),
                _ => return Err(Error::IncompleteReduction),
            }
            list = Term::Compound(dot.clone(), vec![term.3, list]);
            let term = match self.stack.pop() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match term {
                term if term == comma => (),
                term if term == open_list => break,
                _ => return Err(Error::IncompleteReduction),
            }
        }
        let term = Xterm(
            TermType::Compound,
            Priority::try_from(0).unwrap(),
            ExSpecifier::Term(Side::Right),
            list,
        );
        self.stack.push(term);
        Ok(())
    }

    fn reduce_curly(&mut self) -> Result<(), Error> {
        match self.stack.last() {
            Some(Xterm(TermType::OpenCurly, p, ExSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let _ = self.stack.pop();
                let term = Xterm(
                    TermType::Atom,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(Atom::from("{}"))),
                );
                self.stack.push(term);
                return Ok(());
            }
            _ => (),
        }
        self.reduce(1300);
        match self.stack.iter().rev().nth(1) {
            Some(Xterm(TermType::OpenCurly, p, ExSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let term = self.stack.pop().unwrap();
                if let ExSpecifier::Delimiter = term.2 {
                    return Err(Error::IncompleteReduction);
                }
                match term.0 {
                    TermType::Atom
                    | TermType::Number
                    | TermType::Variable
                    | TermType::Compound => (),
                    _ => return Err(Error::IncompleteReduction),
                }
                let term = Xterm(
                    TermType::Compound,
                    Priority::try_from(0).unwrap(),
                    ExSpecifier::Term(Side::Right),
                    Term::Compound(Atom::from("{}"), vec![term.3]),
                );
                let _ = self.stack.pop();
                self.stack.push(term);
            }
            _ => return Err(Error::IncompleteReduction),
        }
        Ok(())
    }
}

/*
    Stack:
    |0|: term
    |1|: operator
    |2|: term
*/
fn validate_zfz(
    p: usize,
    spec: Specifier,
    p0: Priority,
    p1: Priority,
    p2: Priority,
    s2: Side,
) -> Option<Side> {
    let p = Priority::try_from(p).unwrap();
    match (p, spec, p0, p1, p2, s2) {
        (p, Specifier::XFX, p0, p1, p2, _) if p1 <= p && p2 < p1 && p0 < p1 => {
            Some(Side::Left)
        }
        (p, Specifier::YFX, p0, p1, p2, s2)
            if p1 <= p
                && (p2 < p1 || (s2 == Side::Left && p2 == p1))
                && p0 < p1 =>
        {
            Some(Side::Left)
        }
        (p, Specifier::XFY, p0, p1, p2, _) if p1 < p && p2 < p1 && p0 <= p1 => {
            Some(Side::Right)
        }
        _ => None,
    }
}

/*
    Stack:
    |0|: operator
    |1|: term
*/
fn validate_zf(
    p: usize,
    spec: Specifier,
    p0: Priority,
    p1: Priority,
    s1: Side,
) -> Option<Side> {
    let p = Priority::try_from(p).unwrap();
    match (p, spec, p0, p1, s1) {
        (_, Specifier::YF, p0, p1, side)
            if p1 < p0 || (side == Side::Left && p1 == p0) =>
        {
            Some(Side::Left)
        }
        (_, Specifier::XF, p0, p1, _) if p1 < p0 => Some(Side::Left),
        _ => None,
    }
}

/*
    Stack:
    |0|: term
    |1|: operator
*/
fn validate_fz(
    p: usize,
    spec: Specifier,
    p0: Priority,
    s0: Side,
    p1: Priority,
) -> Option<Side> {
    let p = Priority::try_from(p).unwrap();
    match (p, spec, p0, s0, p1) {
        (p, Specifier::FY, p0, _, p1) if p1 < p && p0 <= p1 => {
            Some(Side::Right)
        }
        (p, Specifier::FX, p0, _, p1) if p1 <= p && p0 < p1 => Some(Side::Left),
        _ => None,
    }
}

fn negate_number(n: Num) -> Num {
    match Num::try_unwrap(n) {
        Ok(n) => Num::from((-n).unwrap()),
        Err(n) => Num::from((-(*n).clone()).unwrap()),
    }
}
