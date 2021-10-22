#![feature(once_cell)]
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
extern crate crossterm;
extern crate prolog_number;
// #[macro_use]
extern crate prolog_parser;
#[cfg(not(target_arch = "wasm32"))]
extern crate signal_hook;

mod clause;
mod codegen;
mod instructions;
mod machine;
mod stack;
mod stream;
mod system;

use crate::clause::Clause;
use crate::instructions::Instr;
use crate::machine::{Code, Machine};

use prolog_parser::ast;
use prolog_parser::{Parser, Term};

use std::convert::TryFrom;
use std::env;
use std::io;
use std::io::{Cursor, Read};

fn main() {
    let args: Vec<_> = env::args().collect();
    let mut m = Machine::new();
    #[cfg(not(target_arch = "wasm32"))]
    signal_hook::flag::register(
        signal_hook::consts::SIGINT,
        m.interrupt.clone(),
    )
    .unwrap();
    let read: Box<dyn Read> = if let Some(text) = args.get(1) {
        Box::new(Cursor::new(text))
    } else {
        Box::new(io::stdin())
    };
    let mut stream = ast::parsing_stream(read).unwrap();
    let mut clauses = Vec::new();

    loop {
        let clause = {
            let mut parser = Parser::new(&mut stream, m.flags.lexer, &m.ops);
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
                Err(Term::Compound(atom, ..)) if &*atom == ":-" => {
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
            Clause::Fact(Term::Compound(ref atom, ref args))
                if &**atom == "?-" && args.len() == 1 =>
            {
                // eprintln!("{:?}", clause::gather_predicates(&clauses));
                let (pis, codes) = codegen::compile_predicates(&clauses);
                // eprintln!("{:?}", &clauses);
                // eprintln!("{:?}", &pis);
                // codes.iter().for_each(|code| eprintln!("{:?}", code));
                codes
                    .into_iter()
                    .zip(pis.into_iter())
                    // .inspect(|p| eprintln!("{:?}", (&p.1, &p.0)))
                    .for_each(|(mut code, pi)| {
                        let code_addr = m.codes.len();
                        let has_cut = code[1..].iter().any(|i| match i {
                            Instr::Cut(_) => true,
                            _ => false,
                        });
                        m.codes.append(&mut code);
                        if has_cut {
                            m.pi_code.insert(pi, code_addr);
                        } else {
                            m.pi_code.insert(pi, code_addr + 1);
                        }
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
