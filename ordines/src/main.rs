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
mod predicate;
mod stack;
mod system;

use prolog::{lexer, Stream, Term};

use crate::instructions::Instr;
use crate::machine::Machine;
use crate::predicate::Clause;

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
        let clause = match Clause::try_from(term) {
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
        };
        m.reset();
        // eprintln!("{:?}", m);
        let (predicate, query) = match clause {
            Clause::Fact(Term::Compound(ref atom, ref args))
                if &**atom == "?-" && args.len() == 1 =>
            {
                if clauses.is_empty() {
                    (None, Some(clause))
                } else {
                    let option = Some(clauses);
                    clauses = Vec::new();
                    (option, Some(clause))
                }
            }
            clause => match clauses.last() {
                None => {
                    clauses.push(clause);
                    (None, None)
                }
                Some(cl)
                    if cl.name() == clause.name()
                        && cl.arity() == clause.arity() =>
                {
                    clauses.push(clause);
                    (None, None)
                }
                Some(_) => {
                    let option = Some(clauses);
                    clauses = vec![clause];
                    (option, None)
                }
            },
        };
        match predicate {
            Some(clauses) => {
                codegen::compile_predicates_from_clauses(clauses)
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
            Some(clause) => {
                let code = codegen::compile_clause(clause);
                // eprintln!("code: {:?}", code);
                m.query(&code);
            }
            None => (),
        }
    }
}
