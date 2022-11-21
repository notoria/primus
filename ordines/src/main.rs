#![feature(unix_sigpipe)]
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
extern crate crossterm;
#[cfg(feature = "logger")]
extern crate env_logger;
extern crate log;
extern crate prolog;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
extern crate signal_hook;

mod codegen;
mod instructions;
mod machine;
mod stack;
mod system;

use prolog::{lexer, Stream};

use crate::codegen::{Clause, Query};
use crate::instructions::Instr;
use crate::machine::Machine;

#[unix_sigpipe = "inherit"]
fn main() {
    #[cfg(feature = "logger")]
    {
        env_logger::builder().format_timestamp(None).init()
    }
    let mut m = Machine::new();
    // let mut stream = Stream::options()
    //     .read(true)
    //     .open_with_bytes(include_str!("../bootstrap.pl"));
    let mut stream = Stream::stdin();
    let mut clauses = Vec::new();
    loop {
        let term =
            match prolog::read_term(&mut stream, &m.ops, m.flags.double_quotes)
            {
                Ok(term) => term,
                Err(prolog::Error::Lexer(lexer::Error::UnexpectedEof)) => break,
                Err(e) => {
                    eprintln!("Error: {:?}", e);
                    continue;
                }
            };
        m.reset();
        // eprintln!("{:?}", m);
        let (predicates, query) = match term.indicator() {
            Some((name, 1)) if (&**name == "?-" || &**name == ":-") => {
                let query = match Query::try_from(term) {
                    Ok(query) => query,
                    Err(_) => {
                        eprintln!("Error: Inadmissible query.");
                        continue;
                    }
                };
                if clauses.is_empty() {
                    (None, Some(query))
                } else {
                    let option = Some(clauses);
                    clauses = Vec::new();
                    (option, Some(query))
                }
            }
            Some(_) => {
                let clause = match Clause::try_from(term) {
                    Ok(clause) => clause,
                    Err(_) => {
                        eprintln!("Error: Inadmissible clause.");
                        continue;
                    }
                };
                clauses.push(clause);
                (None, None)
            }
            None => {
                eprintln!("Error: Inadmissible clause.");
                continue;
            }
        };
        match predicates {
            Some(clauses) => {
                let mut p = m.codes.len();
                codegen::compile_predicates_from_clauses(clauses)
                    .into_iter()
                    .inspect(|(pi, code)| {
                        log::info!("{:?}", pi);
                        code.iter().for_each(|instr| {
                            log::info!("{} {:?}", p, instr);
                            p += 1
                        });
                    })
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
            }
            None => (),
        }
        match query {
            Some(query) => {
                let code = codegen::compile_query(query);
                // eprintln!("code: {:?}", code);
                m.query(&code);
            }
            None => (),
        }
    }
}
