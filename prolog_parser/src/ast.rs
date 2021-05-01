use prolog_number::{Number, OrderedFloat, PInteger, PRational};

use crate::interner::Sym;
use crate::put_back_n::*;

// use std::fmt;
use std::hash::Hash;
use std::io::{Bytes, Error as IOError, Read};
use std::rc::Rc;
use std::vec::Vec;

use unicode_reader::CodePoints;

pub type Atom = String;

pub type Var = String;

pub type Priority = u16;

pub const MAX_ARITY: usize = 1023;

#[macro_export]
macro_rules! rc_var {
    ($e:expr) => {
        Rc::new(Var::from($e))
    };
}

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct ExSpecifier {
    pub specifier: Option<Specifier>,
    pub is_delimiter: bool,
    pub is_term: bool,
    pub is_lterm: bool,
    pub is_neg_sign: bool,
}

impl From<Specifier> for ExSpecifier {
    fn from(specifier: Specifier) -> ExSpecifier {
        let mut es = ExSpecifier::new();
        es.specifier = Some(specifier);
        es
    }
}

impl ExSpecifier {
    pub fn new() -> ExSpecifier {
        ExSpecifier {
            specifier: None,
            is_delimiter: false,
            is_term: false,
            is_lterm: false,
            is_neg_sign: false,
        }
    }

    #[inline]
    pub fn delimiter() -> ExSpecifier {
        let mut es = ExSpecifier::new();
        es.is_delimiter = true;
        es
    }

    #[inline]
    pub fn term() -> ExSpecifier {
        let mut es = ExSpecifier::new();
        es.is_term = true;
        es
    }

    #[inline]
    pub fn lterm() -> ExSpecifier {
        let mut es = ExSpecifier::term();
        es.is_lterm = true;
        es
    }

    #[inline]
    pub fn neg_sign() -> ExSpecifier {
        let mut es = ExSpecifier::new();
        es.is_neg_sign = true;
        es
    }

    #[inline]
    pub fn is_op(&self) -> bool {
        self.specifier.is_some()
    }

    #[inline]
    pub fn is_xfx(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::XFX,
            None => false,
        }
    }

    #[inline]
    pub fn is_xfy(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::XFY,
            None => false,
        }
    }

    #[inline]
    pub fn is_yfx(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::YFX,
            None => false,
        }
    }

    #[inline]
    pub fn is_xf(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::XF,
            None => false,
        }
    }

    #[inline]
    pub fn is_yf(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::YF,
            None => false,
        }
    }

    #[inline]
    pub fn is_fx(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::FX,
            None => false,
        }
    }

    #[inline]
    pub fn is_fy(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier == Specifier::FY,
            None => false,
        }
    }

    #[inline]
    pub fn is_infix(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier.is_infix(),
            None => false,
        }
    }

    #[inline]
    pub fn is_prefix(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier.is_prefix(),
            None => false,
        }
    }

    #[inline]
    pub fn is_postfix(&self) -> bool {
        match self.specifier {
            Some(specifier) => specifier.is_postfix(),
            None => false,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub enum Specifier {
    XFX,
    XFY,
    YFX,
    XF,
    YF,
    FX,
    FY,
}

impl Specifier {
    #[inline]
    pub fn is_prefix(&self) -> bool {
        match *self {
            Specifier::FX | Specifier::FY => true,
            _ => false,
        }
    }

    #[inline]
    pub fn is_postfix(&self) -> bool {
        match *self {
            Specifier::XF | Specifier::YF => true,
            _ => false,
        }
    }

    #[inline]
    pub fn is_infix(&self) -> bool {
        match *self {
            Specifier::XFX | Specifier::XFY | Specifier::YFX => true,
            _ => false,
        }
    }

    #[inline]
    pub fn arity(&self) -> usize {
        match self {
            Specifier::XFX | Specifier::XFY | Specifier::YFX => 2,
            _ => 1,
        }
    }

    pub fn to_fixity(self) -> Fixity {
        match self {
            Specifier::XFX | Specifier::XFY | Specifier::YFX => Fixity::In,
            Specifier::FX | Specifier::FY => Fixity::Pre,
            Specifier::XF | Specifier::YF => Fixity::Post,
        }
    }
}

#[derive(Debug)]
pub enum ParserError {
    BackQuotedString(usize, usize),
    BadPendingByte,
    UnexpectedChar(char, usize, usize),
    UnexpectedEof,
    IO(IOError),
    IncompleteReduction(usize, usize),
    InvalidSingleQuotedCharacter(char),
    MissingQuote(usize, usize),
    NonPrologChar(usize, usize),
    ParseBigInt(usize, usize),
    ParseFloat(usize, usize),
    Utf8Error(usize, usize),
}

impl ParserError {
    pub fn line_and_col_num(&self) -> Option<(usize, usize)> {
        match *self {
            ParserError::BackQuotedString(line_num, col_num)
            | ParserError::UnexpectedChar(_, line_num, col_num)
            | ParserError::IncompleteReduction(line_num, col_num)
            | ParserError::MissingQuote(line_num, col_num)
            | ParserError::NonPrologChar(line_num, col_num)
            | ParserError::ParseBigInt(line_num, col_num)
            | ParserError::ParseFloat(line_num, col_num)
            | ParserError::Utf8Error(line_num, col_num) => {
                Some((line_num, col_num))
            }
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match *self {
            ParserError::BackQuotedString(..) => "back_quoted_string",
            ParserError::BadPendingByte => "bad_pending_byte",
            ParserError::UnexpectedChar(..) => "unexpected_char",
            ParserError::UnexpectedEof => "unexpected_end_of_file",
            ParserError::IncompleteReduction(..) => "incomplete_reduction",
            ParserError::InvalidSingleQuotedCharacter(..) => {
                "invalid_single_quoted_character"
            }
            ParserError::IO(_) => "input_output_error",
            ParserError::MissingQuote(..) => "missing_quote",
            ParserError::NonPrologChar(..) => "non_prolog_character",
            ParserError::ParseBigInt(..) => "cannot_parse_big_int",
            ParserError::ParseFloat(..) => "cannot_parse_float",
            ParserError::Utf8Error(..) => "utf8_conversion_error",
        }
    }
}

impl From<IOError> for ParserError {
    fn from(err: IOError) -> ParserError {
        ParserError::IO(err)
    }
}

impl From<&IOError> for ParserError {
    fn from(error: &IOError) -> ParserError {
        if error.get_ref().filter(|e| e.is::<BadUtf8Error>()).is_some() {
            ParserError::Utf8Error(0, 0)
        } else {
            ParserError::IO(error.kind().into())
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub enum Fixity {
    In,
    Post,
    Pre,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Constant<'sym> {
    Atom(Sym<'sym>),
    Char(char),
    EmptyList,
    Number(Number),
    String(Rc<String>),
}

impl<'sym> From<Sym<'sym>> for Constant<'sym> {
    fn from(sym: Sym<'sym>) -> Constant<'sym> {
        Constant::Atom(sym) // Char?
    }
}

impl<'sym> From<isize> for Constant<'sym> {
    fn from(n: isize) -> Constant<'sym> {
        Constant::Number(Number::from(n))
    }
}

impl<'sym> From<PInteger> for Constant<'sym> {
    fn from(n: PInteger) -> Constant<'sym> {
        Constant::Number(Number::from(n))
    }
}

impl<'sym> From<PRational> for Constant<'sym> {
    fn from(r: PRational) -> Constant<'sym> {
        Constant::Number(Number::from(r))
    }
}

impl<'sym> From<f64> for Constant<'sym> {
    fn from(f: f64) -> Constant<'sym> {
        Constant::Number(Number::from(f))
    }
}

impl<'sym> From<OrderedFloat<f64>> for Constant<'sym> {
    fn from(f: OrderedFloat<f64>) -> Constant<'sym> {
        Constant::Number(Number::from(f))
    }
}

impl<'sym> Constant<'sym> {
    pub fn equal(c0: &Constant<'sym>, c1: &Constant<'sym>) -> bool {
        match (c0, c1) {
            (c0, c1) if c0 == c1 => true,
            (Constant::Atom(sym), Constant::Char(c))
            | (Constant::Char(c), Constant::Atom(sym)) => {
                // c.to_string() == *sym
                let mut chars = sym.chars();
                if let Some(ch) = chars.next() {
                    if chars.next().is_some() {
                        false
                    } else {
                        ch == *c
                    }
                } else {
                    false
                }
            }
            (Constant::Atom(sym), Constant::EmptyList)
            | (Constant::EmptyList, Constant::Atom(sym)) => *sym == "[]",
            _ => false,
        }
    }
}

/*
use std::fmt;

// TODO: Implement the printer in Prolog. This is incomplete.
impl<'sym> fmt::Display for Constant<'sym> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Constant::Atom(sym) => {
                let first = sym.chars().next();
                match first {
                    None => write!(f, "''"),
                    Some(first) => {
                        if alpha_char!(first)
                            && (first.is_uppercase() || first == '_')
                        {
                            write!(f, "'{}'", sym)
                        } else if decimal_digit_char!(first) {
                            write!(f, "'{}'", sym)
                        } else if sym.chars().any(|c| {
                            !(alpha_numeric_char!(c) || graphic_token_char!(c))
                        }) {
                            write!(f, "'{}'", sym)
                        } else {
                            write!(f, "{}", sym)
                        }
                    }
                }
            }
            Constant::Char(c) => {
                if c == ',' || c == '_' || (alpha_char!(c) && c.is_uppercase())
                {
                    write!(f, "'{}'", c)
                } else {
                    write!(f, "{}", c)
                }
            }
            Constant::EmptyList => write!(f, "[]"),
            Constant::Fixnum(n) => write!(f, "{}", n),
            Constant::Integer(ref n) => write!(f, "{}", n),
            Constant::Rational(ref n) => write!(f, "{}", n),
            Constant::Float(ref n) => write!(f, "{}", n),
            Constant::String(ref s) => write!(f, "\"{}\"", &s),
        }
    }
}
// */
#[allow(dead_code)]
fn defrock_brackets(s: &str) -> &str {
    if s.starts_with('(') && s.ends_with(')') {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/*
impl Constant {
    pub fn try_into_atom(self) -> Result<Sym, &'static str> {
        match self {
            Constant::Atom(a) => Ok(a.defrock_brackets()),
            _ => Err("cannot convert into an atom"),
        }
    }
}
// */

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Term<'sym> {
    AnonVar,
    Atomic(Constant<'sym>),
    Compound(Sym<'sym>, Vec<Term<'sym>>),
    // Compound(Sym, Box<[Term]>),
    Cons(Box<Term<'sym>>, Box<Term<'sym>>),
    Var(Sym<'sym>),
}

impl<'sym> Term<'sym> {
    /*
    pub fn shared_op_desc(&self) -> Option<SharedOpDesc> {
        match *self {
            Term::Compound(_, _, ref spec) => spec.clone(),
            Term::Atomic(Constant::Atom(_, ref spec)) => spec.clone(),
            _ => None,
        }
    }
    // */

    pub fn try_into_constant(self) -> Result<Constant<'sym>, Term<'sym>> {
        match self {
            Term::Atomic(c) => Ok(c),
            term => Err(term),
        }
    }

    pub fn args(&self) -> Option<&[Term<'sym>]> {
        match *self {
            Term::Compound(_, ref args) => {
                if args.is_empty() {
                    None
                } else {
                    Some(args)
                }
            }
            _ => None,
        }
    }

    pub fn set_name(&mut self, new_name: Sym<'sym>) {
        match *self {
            Term::Atomic(Constant::Atom(ref mut atom))
            | Term::Compound(ref mut atom, ..) => *atom = new_name,
            _ => unreachable!(),
        }
    }

    pub fn name(&self) -> Option<Sym<'sym>> {
        match *self {
            Term::Atomic(Constant::Atom(ref atom))
            | Term::Compound(ref atom, ..) => Some(atom.clone()),
            _ => None,
        }
    }

    pub fn arity(&self) -> usize {
        match *self {
            Term::Compound(_, ref child_terms, ..) => child_terms.len(),
            _ => 0,
        }
    }
}

/*
#[derive(Debug, Clone, Copy)]
pub struct CompositeOp<'a, 'b> {
    pub op_dir: &'a OpDir,
    pub static_op_dir: Option<&'b OpDir>,
}

#[macro_export]
macro_rules! composite_op {
    ($include_machine_p:expr, $op_dir:expr, $machine_op_dir:expr) => {
        CompositeOp {
            op_dir: $op_dir,
            static_op_dir: if !$include_machine_p {
                Some($machine_op_dir)
            } else {
                None
            },
        }
    };
    ($op_dir:expr) => {
        CompositeOp {
            op_dir: $op_dir,
            static_op_dir: None,
        }
    };
}

impl<'a, 'b> CompositeOp<'a, 'b> {
    #[inline]
    pub(crate) fn get(&self, name: Sym, fixity: Fixity) -> Option<OpDirValue> {
        let entry = if let Some(ref static_op_dir) = &self.static_op_dir {
            static_op_dir.get(&(name.clone(), fixity))
        } else {
            None
        };

        entry
            .or_else(move || self.op_dir.get(&(name, fixity)))
            .cloned()
    }
}
// */

fn unfold_by_str_once<'sym>(
    term: &mut Term<'sym>,
    s: &str,
) -> Option<(Term<'sym>, Term<'sym>)> {
    if let Term::Compound(atom, ref mut subterms) = *term {
        if atom == s && subterms.len() == 2 {
            let snd = subterms.pop().unwrap();
            let fst = subterms.pop().unwrap();

            return Some((fst, snd));
        }
    }

    None
}

pub fn unfold_by_str<'sym>(mut term: Term<'sym>, s: &str) -> Vec<Term<'sym>> {
    let mut terms = vec![];

    while let Some((fst, snd)) = unfold_by_str_once(&mut term, s) {
        terms.push(fst);
        term = snd;
    }

    terms.push(term);
    terms
}

pub type ParsingStream<R> = PutBackN<CodePoints<Bytes<R>>>;

use unicode_reader::BadUtf8Error;

#[inline]
pub fn parsing_stream<R: Read>(
    src: R,
) -> Result<ParsingStream<R>, ParserError> {
    let mut stream = put_back_n(CodePoints::from(src.bytes()));
    match stream.peek() {
        None => Ok(stream), // empty stream is handled gracefully by Lexer::eof
        Some(Err(error)) => Err(ParserError::from(error)),
        Some(Ok(c)) => {
            if *c == '\u{feff}' {
                // skip UTF-8 BOM
                stream.next();
            }
            Ok(stream)
        }
    }
}
