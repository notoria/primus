use ordered_float::*;
use prolog_integer::{PInteger, PRational};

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
pub enum ExSpecifier {
    Specifier(Specifier),
    Delimiter,
    Term,
    LTerm,
    NegSign,
}

impl ExSpecifier {
    #[inline]
    pub fn is_term(&self) -> bool {
        *self == ExSpecifier::Term
    }

    #[inline]
    pub fn is_lterm(&self) -> bool {
        *self == ExSpecifier::LTerm
    }

    #[inline]
    pub fn is_negate(&self) -> bool {
        *self == ExSpecifier::NegSign
    }

    #[inline]
    pub fn is_op(&self) -> bool {
        //*self == ExSpecifier::Specifier(_)
        match *self {
            ExSpecifier::Specifier(_) => true,
            _ => false,
        }
    }

    #[inline]
    pub fn is_xfx(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::XFX)
    }

    #[inline]
    pub fn is_xfy(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::XFY)
    }

    #[inline]
    pub fn is_yfx(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::YFX)
    }

    #[inline]
    pub fn is_xf(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::XF)
    }

    #[inline]
    pub fn is_yf(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::YF)
    }

    #[inline]
    pub fn is_fx(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::FX)
    }

    #[inline]
    pub fn is_fy(&self) -> bool {
        *self == ExSpecifier::Specifier(Specifier::FY)
    }

    #[inline]
    pub fn get_specifier(&self) -> Option<Specifier> {
        match *self {
            ExSpecifier::Specifier(specifier) => Some(specifier),
            _ => None,
        }
    }

    #[inline]
    pub fn is_infix(&self) -> bool {
        match self {
            ExSpecifier::Specifier(specifier) => specifier.is_infix(),
            _ => false,
        }
    }

    #[inline]
    pub fn is_prefix(&self) -> bool {
        match self {
            ExSpecifier::Specifier(specifier) => specifier.is_prefix(),
            _ => false,
        }
    }

    #[inline]
    pub fn is_postfix(&self) -> bool {
        match self {
            ExSpecifier::Specifier(specifier) => specifier.is_postfix(),
            _ => false,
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

    // pub fn to_op_position(self) -> OpPosition {
    //     match self {
    //         Specifier::XFX | Specifier::XFY | Specifier::YFX => OpPosition::In,
    //         Specifier::XF | Specifier::YF => OpPosition::Pre,
    //         Specifier::FX | Specifier::FY => OpPosition::Post,
    //     }
    // }

    pub fn to_fixity(self) -> Fixity {
        match self {
            Specifier::XFX | Specifier::XFY | Specifier::YFX => Fixity::In,
            Specifier::XF | Specifier::YF => Fixity::Pre,
            Specifier::FX | Specifier::FY => Fixity::Post,
        }
    }
}

// #[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, PartialOrd, Ord)]
// pub enum OpPosition {
//     In,
//     Post,
//     Pre,
// }

// Associativity.
// Priority, Specifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Associativity(Priority, Specifier);

impl Associativity {
    #[inline]
    pub fn new(priority: Priority, fix: Specifier) -> Self {
        debug_assert!(priority <= 1200, "Invalid priority");
        Associativity(priority, fix)
    }

    #[inline]
    pub fn arity(&self) -> Priority {
        if !self.1.is_infix() {
            1
        } else {
            2
        }
    }

    #[inline]
    pub fn priority(&self) -> Priority {
        self.0
    }

    #[inline]
    pub fn specifier(&self) -> Specifier {
        self.1
    }
}

/*
pub type OpDirKey = (Sym, Fixity);

#[derive(Debug, Clone)]
pub struct OpDirValue(pub SharedOpDesc, pub Sym);

impl OpDirValue {
    pub fn new(spec: Specifier, priority: Priority, module_name: Sym) -> Self {
        OpDirValue(SharedOpDesc::new(priority, spec), module_name)
    }

    #[inline]
    pub fn shared_op_desc(&self) -> SharedOpDesc {
        self.0.clone()
    }

    #[inline]
    pub fn owning_module(&self) -> Sym {
        self.1.clone()
    }
}

// name and fixity -> operator type and precedence.
pub type OpDir = HashMap<OpDirKey, OpDirValue>;

// (name, fixity) -> (priority, specifier).
// pub type OpDir = HashMap<(Sym, Fixity), (Priority, Specifier)>;

pub fn default_op_dir(interner: &mut Interner) -> OpDir {
    let module_name = interner.get_or_intern(Atom::from("builtins"));
    let mut op_dir = OpDir::new();

    op_dir.insert(
        (interner.get_or_intern(Atom::from(":-")), Fixity::In),
        OpDirValue::new(Specifier::XFX, 1200, module_name.clone()),
    );
    op_dir.insert(
        (interner.get_or_intern(Atom::from(":-")), Fixity::Pre),
        OpDirValue::new(Specifier::FX, 1200, module_name.clone()),
    );
    op_dir.insert(
        (interner.get_or_intern(Atom::from("?-")), Fixity::Pre),
        OpDirValue::new(Specifier::FX, 1200, module_name.clone()),
    );
    op_dir.insert(
        (interner.get_or_intern(Atom::from(",")), Fixity::In),
        OpDirValue::new(Specifier::XFY, 1000, module_name),
    );

    op_dir
}
// */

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

/*
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SharedOpDesc(Priority, Specifier);

impl SharedOpDesc {
    #[inline]
    pub fn new(priority: Priority, spec: Specifier) -> Self {
        SharedOpDesc(priority, spec)
    }

    // #[inline]
    // pub fn ptr_eq(lop_desc: &SharedOpDesc, rop_desc: &SharedOpDesc) -> bool {
    //     Rc::ptr_eq(&lop_desc.0, &rop_desc.0)
    // }

    #[inline]
    pub fn arity(&self) -> usize {
        self.1.arity()
    }

    #[inline]
    pub fn get(&self) -> (Priority, Specifier) {
        (self.0, self.1)
    }

    #[inline]
    pub fn set(&mut self, prec: Priority, spec: Specifier) {
        self.0 = prec;
        self.1 = spec;
    }

    #[inline]
    pub fn prec(&self) -> Priority {
        self.0
    }

    #[inline]
    pub fn assoc(&self) -> Specifier {
        self.1
    }
}

// this ensures that SharedOpDesc (which is not consistently placed in
// every atom!) doesn't affect the value of an atom hash. If
// SharedOpDesc values are to be indexed, a BTreeMap or BTreeSet
// should be used, obviously.
impl Hash for SharedOpDesc {
    // TODO: Inspect this.
    fn hash<H: Hasher>(&self, state: &mut H) {
        0.hash(state)
    }
}
// */

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Constant<'sym> {
    Atom(Sym<'sym>),
    Char(char),
    EmptyList,
    Fixnum(isize),
    Integer(Rc<PInteger>),
    Rational(Rc<PRational>),
    Float(OrderedFloat<f64>),
    String(Rc<String>),
    // Usize(usize),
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
            (Constant::Fixnum(n), Constant::Integer(i))
            | (Constant::Integer(i), Constant::Fixnum(n)) => {
                if let Some(m) = i.to_isize() {
                    m == *n
                } else {
                    false
                }
            }
            _ => false,
        }
    }
}

/*
impl fmt::Display for Constant {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Constant::Atom(ref atom) => {
                let str_atom = atom.as_str();
                let first = str_atom.chars().next();
                match first {
                    None => write!(f, "''"),
                    Some(first) => {
                        // TODO: Finish this.
                        if alpha_char!(first)
                            && (first.is_uppercase() || first == '_')
                        {
                            write!(f, "'{}'", atom.as_str())
                        } else if decimal_digit_char!(first) {
                            write!(f, "'{}'", atom.as_str())
                        } else if str_atom
                            .chars()
                            .any(|c| !alpha_numeric_char!(c))
                        {
                            write!(f, "'{}'", atom.as_str())
                        } else {
                            write!(f, "{}", atom.as_str())
                        }
                    }
                }
            }
            Constant::Char(c) => write!(f, "'{}'", c as u32),
            Constant::EmptyList => write!(f, "[]"),
            Constant::Fixnum(n) => write!(f, "{}", n),
            Constant::Integer(ref n) => write!(f, "{}", n),
            Constant::Rational(ref n) => write!(f, "{}", n),
            Constant::Float(ref n) => write!(f, "{}", n),
            Constant::String(ref s) => write!(f, "\"{}\"", &s),
            Constant::Usize(integer) => write!(f, "u{}", integer),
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
