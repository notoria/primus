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
use prolog_parser::Parser;
use prolog_parser::{Interner, Term};

use std::convert::TryFrom;
use std::env;
use std::io;
use std::io::{Cursor, Read};

fn main() {
    let args: Vec<_> = env::args().collect();
    let interner = Interner::new();
    let mut m = Machine::new(&interner);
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

    {
        use crate::instructions::Reg;
        use crate::instructions::{
            ChoiceInstruction, ControlInstruction, CutInstruction,
            FactInstruction, QueryInstruction,
        };
        let exec = clause::Pi(m.interner.intern_str("$exec"), 1);
        /*
        let conjunction = vec![
            Instr::from(ControlInstruction::Allocate(2)),
            Instr::from(CutInstruction::GetLevel(1)),
            Instr::from(FactInstruction::GetVariable(Reg::X(2), 0)),
            Instr::from(FactInstruction::GetVariable(Reg::Y(0), 1)),
            Instr::from(QueryInstruction::PutValue(Reg::X(2), 0)),
            Instr::from(ControlInstruction::Call(exec.clone())),
            Instr::from(CutInstruction::SetLevel(Reg::Y(1))),
            Instr::from(QueryInstruction::PutValue(Reg::Y(0), 0)),
            Instr::from(ControlInstruction::Deallocate),
            Instr::from(ControlInstruction::Execute(exec.clone())),
        ];
        // */
        let conjunction = vec![
            Instr::from(ControlInstruction::Allocate(2)),
            Instr::from(CutInstruction::GetLevel(Reg::Y(1))),
            Instr::from(FactInstruction::GetVariable(Reg::Y(0), 1)),
            Instr::from(ControlInstruction::Call(exec.clone())),
            Instr::from(CutInstruction::SetLevel(Reg::Y(1))),
            Instr::from(QueryInstruction::PutValue(Reg::Y(0), 0)),
            // Instr::from(ControlInstruction::Deallocate),
            // Instr::from(ControlInstruction::Execute(exec.clone())),
            Instr::from(ControlInstruction::Call(exec.clone())),
            // Instr::from(CutInstruction::SetLevel(Reg::Y(1))),
            Instr::from(ControlInstruction::Deallocate),
            Instr::from(ControlInstruction::Proceed),
        ];
        /*
        let d3 = clause::Pi(m.interner.intern_str(";"), 3);
        let disjunction = vec![
            Instr::from(ControlInstruction::Allocate(1)),
            Instr::from(CutInstruction::GetLevel(Reg::Y(0))),
            Instr::from(QueryInstruction::PutValue(Reg::Y(0), 2)),
            Instr::from(ControlInstruction::Deallocate),
            Instr::from(ControlInstruction::Execute(d3)),
        ];
        // */
        // let disjunction = vec![
        //     Instr::from(CutInstruction::GetLevel(Reg::X(2))),
        //     Instr::from(ControlInstruction::Execute(d3)),
        // ];
        let once = clause::Pi(m.interner.intern_str("once"), 1);
        let if_then = clause::Pi(m.interner.intern_str("->"), 2);
        /*
        let disjunction3 = vec![
            Instr::from(ChoiceInstruction::TryMeElse(14)),
            Instr::from(ControlInstruction::Allocate(3)),
            Instr::from(CutInstruction::GetLevel(2)),
            Instr::from(FactInstruction::GetStructure(if_then, 0)),
            Instr::from(FactInstruction::UnifyVariable(Reg::X(1))),
            Instr::from(FactInstruction::UnifyVariable(Reg::Y(0))),
            Instr::from(FactInstruction::GetVariable(Reg::Y(1), 2)),
            Instr::from(QueryInstruction::PutValue(Reg::X(1), 0)),
            Instr::from(ControlInstruction::Call(once)),
            Instr::from(CutInstruction::Cut(2)),
            Instr::from(CutInstruction::SetLevel(Reg::Y(1))),
            Instr::from(QueryInstruction::PutValue(Reg::Y(0), 0)),
            Instr::from(ControlInstruction::Deallocate),
            Instr::from(ControlInstruction::Execute(exec.clone())),
            //
            Instr::from(ChoiceInstruction::RetryMeElse(3)),
            Instr::from(CutInstruction::SetLevel(Reg::X(2))),
            Instr::from(ControlInstruction::Execute(exec.clone())),
            //
            Instr::from(ChoiceInstruction::TrustMe),
            Instr::from(CutInstruction::SetLevel(Reg::X(2))),
            Instr::from(QueryInstruction::PutValue(Reg::X(1), 0)),
            Instr::from(ControlInstruction::Execute(exec.clone())),
        ];
        // */
        let disjunction = vec![
            // Instr::from(ChoiceInstruction::TryMeElse(13)),
            Instr::from(ChoiceInstruction::TryMeElse(14)),
            Instr::from(ControlInstruction::Allocate(3)),
            Instr::from(CutInstruction::GetLevel(Reg::Y(2))),
            Instr::from(FactInstruction::GetStructure(if_then.clone(), 0)),
            Instr::from(FactInstruction::UnifyVariable(Reg::X(0))),
            Instr::from(FactInstruction::UnifyVariable(Reg::Y(0))),
            Instr::from(FactInstruction::GetVariable(Reg::Y(1), 2)),
            Instr::from(ControlInstruction::Call(once.clone())),
            Instr::from(CutInstruction::Cut(Reg::Y(2))),
            Instr::from(CutInstruction::SetLevel(Reg::Y(1))),
            Instr::from(QueryInstruction::PutValue(Reg::Y(0), 0)),
            //
            // Instr::from(ControlInstruction::Deallocate),
            // Instr::from(ControlInstruction::Execute(exec.clone())),
            //
            Instr::from(ControlInstruction::Call(exec.clone())),
            Instr::from(ControlInstruction::Deallocate),
            Instr::from(ControlInstruction::Proceed),
            //
            Instr::from(ChoiceInstruction::RetryMeElse(3)),
            Instr::from(CutInstruction::SetLevel(Reg::X(2))),
            Instr::from(ControlInstruction::Execute(exec.clone())),
            //
            Instr::from(ChoiceInstruction::TrustMe),
            Instr::from(CutInstruction::SetLevel(Reg::X(2))),
            Instr::from(QueryInstruction::PutValue(Reg::X(1), 0)),
            Instr::from(ControlInstruction::Execute(exec.clone())),
        ];
        let cut = vec![
            Instr::from(CutInstruction::NeckCut),
            Instr::from(ControlInstruction::Proceed),
        ];
        let if_then_code = vec![
            Instr::from(ControlInstruction::Allocate(1)),
            Instr::from(FactInstruction::GetVariable(Reg::Y(0), 1)),
            Instr::from(ControlInstruction::Call(once.clone())),
            Instr::from(QueryInstruction::PutValue(Reg::Y(0), 0)),
            Instr::from(ControlInstruction::Deallocate),
            Instr::from(ControlInstruction::Execute(exec.clone())),
        ];

        let pis = vec![
            clause::Pi(m.interner.intern_str(","), 2),
            clause::Pi(m.interner.intern_str(";"), 2),
            // clause::Pi(m.interner.intern_str(";"), 3),
            clause::Pi(m.interner.intern_str("!"), 0),
            if_then,
        ];
        let codes = vec![conjunction, disjunction, cut, if_then_code];
        codes
            .into_iter()
            .zip(pis.into_iter())
            // .inspect(|p| eprintln!("{:?}", (&p.1, &p.0)))
            .for_each(|(mut code, pi)| {
                let code_addr = m.codes.len();
                m.codes.append(&mut code);
                m.pi_code.insert(pi, code_addr);
                m.p = m.codes.len();
            });
    }

    loop {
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
