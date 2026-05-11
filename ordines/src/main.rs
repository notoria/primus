#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
extern crate crossterm;
#[cfg(feature = "logger")]
extern crate env_logger;
extern crate log;
extern crate prolog;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
extern crate signal_hook;

// #[global_allocator]
// static GLOBAL: jemallocator::Jemalloc = jemallocator::Jemalloc;

mod codegen;
// mod exception;
#[cfg(feature = "gc_memory")]
mod gcollector;
mod instructions;
mod machine;
mod stack;
mod system;

use prolog::{lexer, Stream};

use codegen::{Clause, Query};
use instructions::Instr;
use machine::Machine;

fn main() {
    #[cfg(feature = "logger")]
    {
        env_logger::builder().format_timestamp(None).init()
    }
    let mut m = Machine::options()
        .registers(32)
        .stream_alias(Stream::stdin(), "user_input")
        .stream_alias(Stream::stdout(), "user_output")
        .stream_alias(Stream::stderr(), "user_error")
        .build();
    #[cfg(feature = "gc_memory")]
    {
        m.f = 1 << 10
    }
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
                    log::error!("{:?}", e);
                    continue;
                }
            };
        m.reset();
        let (predicates, query) = match term.indicator() {
            Some((name, 1)) if (&**name == "?-" || &**name == ":-") => {
                let query = match Query::try_from(term) {
                    Ok(query) => query,
                    Err(_) => {
                        log::error!("Inadmissible query.");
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
                        log::error!("Inadmissible clause.");
                        continue;
                    }
                };
                clauses.push(clause);
                (None, None)
            }
            None => {
                log::error!("Inadmissible clause.");
                continue;
            }
        };
        match predicates {
            Some(clauses) => {
                let mut p = m.code.len();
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
                        use instructions::Control;

                        let mut ca = m.code.len();
                        if !code[1..].iter().any(|i| match i {
                            Instr::Cut(_) => true,
                            Instr::Control(
                                Control::Call(pi, _) | Control::Execute(pi),
                            ) => match (&**pi.name(), pi.arity()) {
                                (";", 2) | ("->", 2) => true,
                                _ => false,
                            },
                            _ => false,
                        }) {
                            ca += 1
                        }
                        m.code.extend(code);
                        if m.pi_code.insert(pi.clone(), ca).is_some() {
                            log::warn!("Overwriting predicate {:?}", pi)
                        }
                    });
            }
            None => (),
        }
        match query {
            Some(query) => {
                let code = codegen::compile_query(query);
                m.query(&code);
            }
            None => (),
        }
    }
}
