#![allow(unused_imports)]

extern crate prolog_integer;
#[macro_use]
extern crate prolog_parser;

mod clause;
mod codegen;
mod instructions;
mod machine;

use crate::codegen::CompilationTarget;
use crate::instructions::{FactInstruction, QueryInstruction};
use crate::machine::Machine;

use prolog_parser::ast;
use prolog_parser::Parser;
use prolog_parser::Term;

use std::env;
use std::io;
use std::io::{Cursor, Read};

fn main() {
    let args: Vec<_> = env::args().collect();
    let mut m = Machine::new();
    let read: Box<dyn Read> = if let Some(text) = args.get(1) {
        Box::new(Cursor::new(text))
    } else {
        Box::new(io::stdin())
    };
    let mut stream = ast::parsing_stream(read).unwrap();
    let q = m.interner.get_or_intern("?-");
    let mut program: Option<Vec<_>> = None;

    loop {
        let mut parser = m.parser(&mut stream);
        let term = match parser.read_term() {
            Ok(term) => term,
            Err(ast::ParserError::UnexpectedEof) => break,
            Err(e) => {
                eprintln!("Error: {:?}", e);
                break;
            }
        };
        // println!("parser: {:?}", parser);
        // parser.reset();
        // println!("Term: {:?}", term);
        m.reset();
        match term {
            // No comma and not empty.
            Term::Clause(sym, terms) if sym == q => {
                let code = match &program {
                    Some(code) => code,
                    None => {
                        eprintln!("First input a program!");
                        continue;
                    }
                };
                let term = terms.first().unwrap();
                let instr = codegen::compile_target::<QueryInstruction>(term);
                for i in instr.iter() {
                    m.execute_query(i);
                }
                // eprintln!("m: {:?}", m);
                // eprintln!("Heap: {:?}", m.heap);
                // m.heap
                //     .iter()
                //     .enumerate()
                //     .for_each(|(i, c)| eprintln!("{} -> {:?}", i, c));
                for c in code.iter() {
                    m.execute_fact(c);
                }
                if m.fail {
                    println!("false.");
                } else {
                    println!("true.");
                }
            }
            _ => {
                let instr = codegen::compile_target::<FactInstruction>(&term);
                program = Some(instr);
            }
        }
    }
}
