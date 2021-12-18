#![feature(once_cell)]
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
extern crate crossterm;
extern crate prolog;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
extern crate signal_hook;

mod codegen;
mod instructions;
mod machine;
mod predicate;
mod stack;
mod system;

use prolog::{lexer, Stream, Term};

use crate::instructions::Instr;
use crate::machine::Machine;
use crate::predicate::Clause;

use std::convert::TryFrom;
use std::env;

fn main() {
    let args: Vec<_> = env::args().collect();
    let mut m = Machine::new();
    let mut stream = if let Some(text) = args.get(1) {
        Stream::read_from_string(text.to_owned())
    } else {
        Stream::stdin()
    };
    let mut clauses = Vec::new();

    loop {
        let clause = {
            let term =
                match prolog::read_term(&mut stream, &m.ops, m.flags.parser) {
                    Ok(term) => term,
                    Err(prolog::Error::Lexer(lexer::Error::UnexpectedEof)) => {
                        break
                    }
                    Err(e) => {
                        eprintln!("Error: {:?}", e);
                        continue;
                    }
                };
            // println!("Term: {:?}", term);
            match Clause::try_from(term) {
                Ok(clause) => clause,
                Err(Term::Compound(atom, args))
                    if &*atom == ":-" && args.len() == 2 =>
                {
                    eprintln!("Error: Inadmissible rule.");
                    continue;
                }
                Err(Term::Compound(atom, args))
                    if &*atom == "?-" && args.len() == 1 =>
                {
                    eprintln!("Error: Inadmissible query.");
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
                let pi_code = codegen::compile_predicates_from_clauses(clauses);
                pi_code
                    .into_iter()
                    // .inspect(|pair| {
                    //     eprintln!("{:?}", pair.0);
                    //     pair.1
                    //         .iter()
                    //         .for_each(|instr| eprintln!("{:?}", instr));
                    // })
                    .for_each(|(pi, code)| {
                        let code_addr = m.codes.len();
                        let has_cut = code[1..].iter().any(|i| match i {
                            Instr::Cut(_) => true,
                            _ => false,
                        });
                        m.codes.extend(code);
                        if has_cut {
                            m.pi_code.insert(pi, code_addr);
                        } else {
                            m.pi_code.insert(pi, code_addr + 1);
                        }
                        m.p = m.codes.len();
                    });
                clauses = Vec::new();

                // eprintln!("clause: {:?}", clause);
                let code = codegen::compile_clause(clause);
                // eprintln!("code: {:?}", code);
                m.query(&code);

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
