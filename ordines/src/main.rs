#![allow(unused_imports)]

extern crate prolog_number;
#[macro_use]
extern crate prolog_parser;

mod clause;
mod codegen;
mod instructions;
mod machine;
mod stack;

use crate::clause::Clause;
use crate::codegen::TermCompilation;
use crate::instructions::{FactInstruction, QueryInstruction};
use crate::machine::{Code, Machine};

use prolog_parser::ast;
use prolog_parser::Parser;
use prolog_parser::{Constant, Interner, Sym, Term};

use std::convert::TryFrom;
use std::env;
use std::io;
use std::io::{Cursor, Read};

fn main() {
    let args: Vec<_> = env::args().collect();
    let interner = Interner::new();
    let mut m = Machine::new(&interner);
    let read: Box<dyn Read> = if let Some(text) = args.get(1) {
        Box::new(Cursor::new(text))
    } else {
        Box::new(io::stdin())
    };
    let mut stream = ast::parsing_stream(read).unwrap();
    let mut clauses = Vec::new();

    loop {
        // let mut parser = m.parser(&mut stream);
        let clause = {
            let mut parser =
                Parser::new(&interner, &mut stream, m.flags.lexer, &m.ops);
            let term = match parser.read_term() {
                Ok(term) => term,
                Err(ast::ParserError::UnexpectedEof) => break,
                Err(e) => {
                    eprintln!("Error: {:?}", e);
                    continue;
                }
            };
            // println!("Term: {:?}", term);
            // Clause::from(term)
            match Clause::try_from(term) {
                Ok(clause) => clause,
                Err(Term::Compound(sym, ..)) if sym == ":-" => {
                    eprintln!("Error: Inadmissible rule.");
                    continue;
                }
                _ => {
                    eprintln!("Error: Inadmissible fact.");
                    continue;
                }
            }
        };
        // println!("Clause: {:?}", clause);
        m.reset();
        // eprintln!("{:?}", m);
        match clause {
            Clause::Fact(Term::Compound(sym, ref args))
                if sym == "?-" && args.len() == 1 =>
            {
                // eprintln!("{:?}", clause::gather_predicates(&clauses));
                let (mut pis, mut codes) =
                    codegen::compile_predicates(&clauses);
                // eprintln!("{:?}", &clauses);
                // eprintln!("{:?}", &pis);
                // codes.iter().for_each(|code| eprintln!("{:?}", code));
                codes
                    .into_iter()
                    .zip(pis.iter())
                    // .inspect(|p| eprintln!("{:?}", (&p.1, &p.0)))
                    .for_each(|(mut code, pi)| {
                        let code_addr = m.codes.len();
                        m.codes.append(&mut code);
                        m.pi_code.insert(pi.clone(), code_addr);
                        m.p = m.codes.len();
                    });
                clauses.clear();
                let mut code = Code::new();

                codegen::compile_clause(&mut code, &clause);

                // code.iter().for_each(|i| eprintln!("{:?}", i));
                // eprintln!("");
                m.query(&code);
                // eprintln!("{:?}", m);
                // eprintln!("Stack: {:?}", m.stack);
                // eprintln!("Heap:");
                // m.heap
                //     .iter()
                //     .enumerate()
                //     .for_each(|(i, h)| eprintln!("{} -> {:?}", i, h));
                // eprintln!("Registers:");
                // m.registers.iter().for_each(|r| eprintln!("{:?}", r));
                // eprintln!("");
                if m.fail {
                    println!("false.");
                } else {
                    println!("true.");
                }
            }
            clause => clauses.push(clause),
        }
    }
}
