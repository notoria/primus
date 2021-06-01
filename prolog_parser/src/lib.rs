#![allow(clippy::all)]
extern crate lexical_core;
extern crate prolog_number;
extern crate unicode_reader;

pub mod interner;
#[macro_use]
pub mod macros;
pub mod ops;
#[macro_use]
pub mod ast;
pub mod parser;
pub mod put_back_n;
#[macro_use]
pub mod lexer;
pub mod term;

pub use unicode_reader::CodePoints;

pub use crate::ast::parsing_stream;
pub use crate::ast::{Atom, Constant};
pub use crate::ast::{Fixity, Specifier};
pub use crate::interner::{Interner, Sym};
pub use crate::lexer::{Lexer, LexerFlags};
pub use crate::ops::{default_ops, Ops};
pub use crate::parser::Parser;
pub use crate::term::Term;
