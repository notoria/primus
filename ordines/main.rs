#![feature(unix_sigpipe)]
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
extern crate crossterm;
extern crate prolog;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
extern crate signal_hook;

mod codegen;
mod gcollector;
mod instructions;
mod machine;
mod stack;
mod system;

use prolog::{lexer, Stream};

use crate::instructions::Instr;
use crate::machine::Machine;

#[unix_sigpipe = "inherit"]
fn main() {
    let mut m = Machine::new();
    m.f = 1 << 23;
    let mut stream = Stream::options()
        .read(true)
        .open_with_bytes(include_str!("../bootstrap.pl"));
    // let mut stream = Stream::stdin();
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
        let (predicate, query) = match term.indicator() {
            Some((name, 1)) if &**name == "?-" => {
                if clauses.is_empty() {
                    (None, Some(term))
                } else {
                    let option = Some(clauses);
                    clauses = Vec::new();
                    (option, Some(term))
                }
            }
            Some(_) => {
                clauses.push(term);
                (None, None)
            }
            None => {
                eprintln!("Error: Inadmissible clause.");
                continue;
            }
        };
        match predicate {
            Some(clauses) => {
                let codes =
                    match codegen::compile_predicates_from_clauses(clauses) {
                        Ok(codes) => codes,
                        Err((pi, _)) => {
                            eprintln!("Error: Inadmissible clause {:?}.", pi);
                            continue;
                        }
                    };
                codes
                    .into_iter()
                    // .inspect(|(pi, code)| {
                    //     eprintln!("{:?}", pi);
                    //     code.iter().for_each(|instr| eprintln!("{:?}", instr));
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
            }
            None => (),
        }
        match query {
            Some(term) => {
                let code = match codegen::compile_query(term) {
                    Ok(code) => code,
                    Err(_) => {
                        eprintln!("Error: Inadmissible query.");
                        continue;
                    }
                };
                // eprintln!("code: {:?}", code);
                m.query(&code);
            }
            None => (),
        }
    }
}
