#![feature(once_cell)]
pub extern crate prolog_number as number;
pub extern crate prolog_stream as stream;

pub use number::{Number, OrderedFloat, PInteger, PRational};
pub use stream::Stream;

pub mod lexer;
pub mod ops;
pub mod parser;
pub mod term;

pub use lexer::{Lexer, Token};
// pub use ops::{Fixity, Ops, OpAs, Priority, Specifier};
pub use parser::{DoubleQuotes, Parser};
pub use term::{Atom, Constant, Num, Term, Var};

use std::fmt::{self, Debug, Display};

#[derive(Debug)]
pub enum Error {
    Lexer(lexer::Error),
    Parser(parser::Error),
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Lexer(e) => <&lexer::Error as Display>::fmt(&e, f),
            Error::Parser(e) => <&parser::Error as Display>::fmt(&e, f),
        }
    }
}

pub fn read_term(
    stream: &mut Stream,
    ops: &ops::Ops,
    dq: DoubleQuotes,
) -> Result<Term, Error> {
    let mut lexer = Lexer::new(stream);
    let mut tokens = Vec::new();
    loop {
        match lexer.token() {
            Ok(token) if token == Token::End => {
                tokens.push(token);
                break;
            }
            Ok(token) => tokens.push(token),
            Err(e @ lexer::Error::UnexpectedEof) => {
                if tokens.is_empty() {
                    return Err(Error::Lexer(e));
                } else {
                    break;
                }
            }
            Err(e) => return Err(Error::Lexer(e)),
        }
    }
    let mut parser = Parser::new(ops, dq, tokens);
    match parser.read_term() {
        Ok(term) => Ok(term),
        Err(e) => Err(Error::Parser(e)),
    }
}
