#![allow(clippy::all)]
extern crate lexical_core;
extern crate ordered_float;
extern crate prolog_integer;
extern crate string_interner;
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

pub use crate::ast::parsing_stream;
pub use crate::ast::{Atom, Constant, Term};
pub use crate::ast::{Fixity, Specifier};
pub use crate::interner::{Interner, Sym};
pub use crate::lexer::{Lexer, LexerFlags};
pub use crate::ops::{default_ops, Ops};
pub use crate::parser::Parser;
