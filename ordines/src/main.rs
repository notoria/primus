#![allow(unused_imports)]

extern crate prolog_integer;
#[macro_use]
extern crate prolog_parser;

mod clause;
mod codegen;
mod instructions;
mod machine;

use crate::codegen::TermCompilation;
use crate::instructions::{FactInstruction, QueryInstruction};
use crate::machine::Machine;

use prolog_parser::ast;
use prolog_parser::Parser;
use prolog_parser::{Constant, Interner, Sym, Term};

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

    loop {
        // let mut parser = m.parser(&mut stream);
        let term = {
            let mut parser = Parser::new(
                &interner,
                &mut stream,
                m.flags.lexer,
                &m.ops,
            );
            match parser.read_term() {
                Ok(term) => term,
                Err(ast::ParserError::UnexpectedEof) => break,
                Err(e) => {
                    eprintln!("Error: {:?}", e);
                    break;
                }
            }
        };
        // println!("parser: {:?}", parser);
        // parser.reset();
        // println!("Term: {:?}", term);
        m.reset();
        // eprintln!("{:?}", m);
        match term {
            // No comma and not empty.
            Term::Clause(sym, terms) if sym == "?-" => {
                let term = terms.first().unwrap();
                match &term {
                    Term::Constant(Constant::Atom(_)) | Term::Clause(..) => (),
                    _ => {
                        println!("Error: inadmissible query.");
                        continue;
                    }
                }
                let instr = codegen::compile_term::<QueryInstruction>(term);
                // instr.iter().for_each(|i| eprintln!("{:?}", i));
                // println!("");
                m.query(&instr);
                // eprintln!("Heap:");
                // m.heap.iter().for_each(|h| eprintln!("{:?}", h));
                // eprintln!("Registers:");
                // m.registers.iter().for_each(|r| eprintln!("{:?}", r));
                // println!("");
                if m.fail {
                    println!("false.");
                } else {
                    println!("true.");
                }
            }
            _ => {
                let pi = match &term {
                    Term::Constant(Constant::Atom(sym)) => {
                        clause::Pi::new(*sym, 0)
                    }
                    Term::Clause(sym, ref args) => {
                        clause::Pi::new(*sym, args.len())
                    }
                    _ => {
                        println!("Error: inadmissible fact.");
                        continue;
                    }
                };
                let mut instr = codegen::compile_term::<FactInstruction>(&term);
                // instr.iter().for_each(|i| eprintln!("{:?}", i));
                // println!("");
                let code_addr = m.codes.len();
                m.codes.append(&mut instr);
                m.pi_code.insert(pi, code_addr);
            }
        }
    }
}
