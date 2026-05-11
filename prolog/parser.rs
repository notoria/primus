use prolog_number::Number;

use crate::lexer::{self, Atom, Lexer, Num, Token};
use crate::ops::{Ops, Priority, Specifier};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TermType {
    Atom,
    Number,
    Variable,
    Compound,
    Open,
    OpenCt,
    OpenList,
    OpenCurly,
    Comma,
    HtSep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExSpecifier {
    Specifier(Specifier),
    Term(Side),
    Delimiter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Xterm(TermType, Priority, ExSpecifier, Term);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoubleQuotes {
    Atom,
    Chars,
    Codes,
}

pub struct Parser<'ops, I, E>
where
    I: Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    lexer: Lexer<I, E>,
    double_quotes: DoubleQuotes,
    ops: &'ops Ops,
    tokens: Vec<Token>,
    stack: Vec<Xterm>,
}

impl<'ops, I, E> Debug for Parser<'ops, I, E>
where
    I: Debug + Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Parser")
            .field("lexer", &self.lexer)
            .field("double_quotes", &self.double_quotes)
            .field("ops", &self.ops)
            .field("tokens", &self.tokens)
            .field("stack", &self.stack)
            .finish()
    }
}

/* TODO: Get rid of the lexer.
impl<'ops, I, E> Clone for Parser<'ops, I, E>
where
    I: Clone + Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    fn clone(&self) -> Self {
        Parser {
            lexer: self.lexer.clone(),
            double_quotes: self.double_quotes,
            ops: self.ops,
            tokens: self.tokens.clone(),
            stack: self.stack.clone(),
        }
    }
}
// */

impl<'ops> Parser<'ops>
{
    pub fn new(dq: DoubleQuotes, ops: &'ops Ops, tokens: Vec<Token>) -> Parser<'ops> {
        Parser {
            double_quotes: dq,
            ops,
            tokens,
            stack: Vec::new(),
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
                                    TermType::Atom,
                                    p1,
                                    ExSpecifier::Specifier(spec),
                                    Term::Atomic(Constant::Atom(atom)),
                                ),
                                Xterm(_, p2, ExSpecifier::Term(side), _),
                            ) => {
                                match validate2(p, *spec, *p0, *p1, *p2, *side)
                                {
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
                        ) => match validate1(p, *spec, *p0, *p1, *side) {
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
                        ) => match validate1(p, *spec, *p1, *p0, *side) {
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
                    Priority::from(0u16),
                    ExSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Atom(atom)),
                );
                self.stack.push(term)
            }
            Some(ops) if ops.len() == 1 => {
                let op = ops[0];
                let term = Xterm(
                    TermType::Atom,
                    op.1,
                    ExSpecifier::Specifier(op.0),
                    Term::Atomic(Constant::Atom(atom)),
                );
                self.stack.push(term)
            }
            Some(ops) if ops.len() == 2 => {
                let mut ops = ops.clone();
                ops.sort();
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

    fn shift(&mut self) -> Result<(), Error<E>> {
        let token = match self.tokens.pop() {
            Some(token) => token,
            None => return Err(Error::UnexpectedEof),
        };
        match token {
            Token::Atom(atom) => self.shift_name(atom),
            Token::Variable(v) => {
                let term = Xterm(
                    TermType::Variable,
                    Priority::from(0u16),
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
                            _ => n0,
                        }
                    }
                    _ => n0,
                };
                let term = Xterm(
                    TermType::Number,
                    Priority::from(0u16),
                    ExSpecifier::Term(Side::Right),
                    Term::Atomic(Constant::Number(n)),
                );
                self.stack.push(term)
            }
            Token::DoubleQuotedList(l) => match self.double_quotes {
                DoubleQuotes::Atom => {
                    let term = Xterm(
                        TermType::Compound,
                        Priority::from(0u16),
                        ExSpecifier::Term(Side::Right),
                        Term::Atomic(Constant::Atom(Atom::from(l))),
                    );
                    self.stack.push(term)
                }
                DoubleQuotes::Chars => {
                    let dot = Atom::from(".");
                    let mut list =
                        Term::Atomic(Constant::Atom(Atom::from("[]")));
                    for c in l.chars() {
                        let s = String::from(c);
                        let constant = Constant::Atom(Atom::from(s));
                        let args = vec![Term::Atomic(constant), list];

                        list = Term::Compound(dot.clone(), args);
                    }
                    let term = Xterm(
                        TermType::Compound,
                        Priority::from(0u16),
                        ExSpecifier::Term(Side::Right),
                        list,
                    );
                    self.stack.push(term)
                }
                DoubleQuotes::Codes => {
                    let dot = Atom::from(".");
                    let mut list =
                        Term::Atomic(Constant::Atom(Atom::from("[]")));
                    for c in l.chars() {
                        let n = Number::from(c as u32);
                        let constant = Constant::Number(Num::from(n));
                        let args = vec![Term::Atomic(constant), list];

                        list = Term::Compound(dot.clone(), args);
                    }
                    let term = Xterm(
                        TermType::Compound,
                        Priority::from(0u16),
                        ExSpecifier::Term(Side::Right),
                        list,
                    );
                    self.stack.push(term)
                }
            },
            Token::Open => {
                let term = Xterm(
                    TermType::Open,
                    Priority::from(1300u16),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("("))),
                );
                self.stack.push(term)
            }
            Token::OpenCt => {
                let term = Xterm(
                    TermType::OpenCt,
                    Priority::from(1300u16),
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
                    Priority::from(1300u16),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("["))),
                );
                self.stack.push(term)
            }
            Token::CloseList => self.reduce_list()?,
            Token::OpenCurly => {
                let term = Xterm(
                    TermType::OpenCurly,
                    Priority::from(1300u16),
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
                    Priority::from(1000u16),
                    ExSpecifier::Delimiter,
                    Term::Atomic(Constant::Atom(Atom::from("|"))),
                );
                self.stack.push(term)
            }
            Token::Comma => {
                self.reduce(1000);
                let term = Xterm(
                    TermType::Atom,
                    Priority::from(1000u16),
                    ExSpecifier::Specifier(Specifier::XFY),
                    Term::Atomic(Constant::Atom(Atom::from(","))),
                );
                self.stack.push(term)
            }
            Token::End => unreachable!(),
        }
        Ok(())
    }

    fn reduce_compound(&mut self) -> Result<bool, Error<E>> {
        self.reduce(1000);
        let comma = Xterm(
            TermType::Atom,
            Priority::from(1000u16),
            ExSpecifier::Specifier(Specifier::XFY),
            Term::Atomic(Constant::Atom(Atom::from(","))),
        );
        let open_ct = Xterm(
            TermType::OpenCt,
            Priority::from(1300u16),
            ExSpecifier::Delimiter,
            Term::Atomic(Constant::Atom(Atom::from("("))),
        );
        let open = Xterm(
            TermType::Open,
            Priority::from(1300u16),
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
                term if *term == open => return Ok(false),
                _ => return Err(Error::IncompleteReduction),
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
                                | TermType::HtSep
                                | TermType::Comma,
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
            Priority::from(0u16),
            ExSpecifier::Term(Side::Right),
            Term::Compound(atom, args),
        );
        drop(iter);
        self.stack.push(term);
        Ok(true)
    }

    fn reduce_brackets(&mut self) -> Result<(), Error<E>> {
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
                    Priority::from(0u16),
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

    fn reduce_list(&mut self) -> Result<(), Error<E>> {
        match self.stack.last() {
            Some(Xterm(TermType::OpenList, p, ExSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let _ = self.stack.pop();
                let term = Xterm(
                    TermType::Atom,
                    Priority::from(0u16),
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
            TermType::Atom,
            Priority::from(1000u16),
            ExSpecifier::Specifier(Specifier::XFY),
            Term::Atomic(Constant::Atom(Atom::from(","))),
        );
        let open_list = Xterm(
            TermType::OpenCt,
            Priority::from(1300u16),
            ExSpecifier::Delimiter,
            Term::Atomic(Constant::Atom(Atom::from("["))),
        );
        let mut list;
        let term = match self.stack.pop() {
            Some(term) => term,
            None => return Err(Error::IncompleteReduction),
        };
        match term {
            Xterm(_, p, ExSpecifier::Term(_), _) if p < 1000 => (),
            Xterm(TermType::Atom, p, _, _) if p > 0 => (),
            _ => return Err(Error::IncompleteReduction),
        }
        match self.stack.last() {
            Some(Xterm(TermType::HtSep, p, ExSpecifier::Delimiter, _))
                if *p == 1000 =>
            {
                list = term.3;
            }
            _ => {
                let constant = Constant::Atom(Atom::from("[]"));
                let args = vec![term.3, Term::Atomic(constant)];
                list = Term::Compound(dot.clone(), args);
            }
        }
        loop {
            let term = match self.stack.pop() {
                Some(term) => term,
                None => return Err(Error::IncompleteReduction),
            };
            match term {
                term if term == comma => (),
                term if term == open_list => break,
                _ => return Err(Error::IncompleteReduction),
            }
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
        }
        let term = Xterm(
            TermType::Compound,
            Priority::from(0u16),
            ExSpecifier::Term(Side::Right),
            list,
        );
        self.stack.push(term);
        Ok(())
    }

    fn reduce_curly(&mut self) -> Result<(), Error<E>> {
        match self.stack.last() {
            Some(Xterm(TermType::OpenCurly, p, ExSpecifier::Delimiter, _))
                if *p == 1300 =>
            {
                let _ = self.stack.pop();
                let term = Xterm(
                    TermType::Atom,
                    Priority::from(0u16),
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
                let term = Xterm(
                    TermType::Compound,
                    Priority::from(0u16),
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
}

fn validate2(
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
                && (p2 < p1 || s2 == Side::Left && p2 == p1)
                && p0 < p1 =>
        {
            Some(Side::Left)
        }
        (p, Specifier::XFY, p0, p1, p2, _) if p1 < p && p2 < p1 && p0 <= p1 => {
            Some(Side::Right)
        }
        // (_, spec, ..) if spec.arity() == 1 => {
        //     panic!("{:?}", (p, spec, p0, p1, p2, s2))
        // }
        _ => None,
    }
}

fn validate1(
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
        (_, Specifier::XF, p0, p1, side) if p1 < p0 => Some(Side::Left),
        (p, Specifier::FY, p0, p1, side) if p0 < p && p1 < p0 => {
            Some(Side::Right)
        }
        (p, Specifier::FX, p0, p1, side) if p0 <= p && p1 < p0 => {
            Some(Side::Left)
        }
        _ => None,
    }
}

fn negate_number(n: Num) -> Num {
    use std::rc::Rc;

    match Rc::try_unwrap(n) {
        Ok(n) => Num::from((-n).unwrap()),
        Err(n) => Num::from((-(*n).clone()).unwrap()),
    }
}

pub fn read_term<'ops, I, E>(
    iter: I,
    ops: &'ops Ops,
    dq: DoubleQuotes,
) -> Result<Term, prolog::Error<E>>
where
    I: Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    let mut lexer = Lexer::new(iter);
    let mut tokens = match lexer.tokens() {
        Ok(mut tokens) => {
            assert!(Token::End == tokens.pop().unwrap());
            tokens
        }
        Err(e) => return Err(prolog::Error::Lexer(e)),
    };
    let mut parser = Parser::new(ops, dq, tokens);
    match parser.read_term() {
        Ok(term) => Ok(term),
        Err(e) => Err(prolog::Error::Parser(e)),
    }
}
