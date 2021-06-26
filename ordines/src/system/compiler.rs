use prolog_number::Number;
use prolog_parser::{ast, Parser, Term};
use prolog_parser::{Atom, Constant};

use crate::clause;
use crate::clause::Clause;
use crate::codegen;
use crate::instructions::Instr;
use crate::machine::{Addr, Cell, Machine};
use crate::stream::Mode;

use std::convert::TryFrom;

impl Machine {
    pub(super) fn compile(&mut self) {
        let a0 = self.deref(Addr::Reg(0));
        let stream_id: Option<usize> = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => n.to_usize(),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                self.alias_stream.get(&**atom).cloned()
            }
            _ => unreachable!(),
        };
        let stream = match stream_id {
            Some(id) => self.streams.get(&id),
            None => None,
        };
        let stream = match stream {
            Some(stream) => stream,
            None => {
                let err_atom = Atom::from("err");
                let constant = {
                    let atom = Atom::from("existence");
                    Constant::Atom(atom)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        };
        match stream.mode() {
            Mode::Read => (),
            Mode::Write(_) => {
                let err_atom = Atom::from("err");
                let constant = {
                    let atom = Atom::from("permission_denied");
                    Constant::Atom(atom)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        }
        let stream_id = stream_id.unwrap();
        let mut clauses = Vec::with_capacity(16);
        let term;
        loop {
            let stream = self.streams.get_mut(&stream_id).unwrap();
            let mut stream = ast::parsing_stream(stream).unwrap();
            let clause = {
                let mut parser =
                    Parser::new(&mut stream, self.flags.lexer, &self.ops);
                let term = match parser.read_term() {
                    Ok(term) => term,
                    Err(ast::ParserError::UnexpectedEof) => {
                        let eof_atom = Atom::from("end_of_file");
                        term = Term::Atomic(Constant::Atom(eof_atom));
                        break;
                    }
                    Err(e) => {
                        eprintln!("Error: {:?}", e);
                        continue;
                    }
                };
                // println!("Term: {:?}", term);
                // Clause::from(term)
                // TODO: Return proper error.
                match Clause::try_from(term) {
                    Ok(clause) => clause,
                    Err(Term::Compound(atom, ..)) if &*atom == "?-" => {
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
            match clause {
                Clause::Fact(Term::Atomic(Constant::Atom(atom)))
                    if &*atom == "end_of_file" =>
                {
                    term = Term::Atomic(Constant::Atom(atom));
                    break;
                }
                Clause::Fact(Term::Compound(atom, args))
                    if &*atom == "?-" && args.len() == 1 =>
                {
                    term = Term::Compound(atom, args);
                    break;
                }
                clause => clauses.push(clause),
            }
        }

        {
            let (pis, codes) = codegen::compile_predicates(&clauses);
            // eprintln!("{:?}", &clauses);
            // eprintln!("{:?}", &pis);
            codes
                .into_iter()
                .zip(pis.into_iter())
                // .inspect(|p| eprintln!("{:?}", (&p.1, &p.0)))
                .for_each(|(mut code, pi)| {
                    let code_addr = self.codes.len();
                    let has_cut = code[1..].iter().any(|i| match i {
                        Instr::Cut(_) => true,
                        _ => false,
                    });
                    self.codes.append(&mut code);
                    if has_cut {
                        self.pi_code.insert(pi, code_addr);
                    } else {
                        self.pi_code.insert(pi, code_addr + 1);
                    }
                });
        }
        let (cell, _, _, _) = self.term_to_heap(term);

        let ok_atom = Atom::from("ok");
        let h = self.h;
        self.heap.push(Cell::Str(h + 1));
        self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
        self.h += 2;

        self.heap.push(cell);
        self.h += 1;

        self.registers[2] = Cell::Str(h + 1);
        self.unify(Addr::Reg(1), Addr::Reg(2));
    }
}
