#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::terminal;
use prolog_number::Number;
use prolog_parser::{ast, Parser, Term};
use prolog_parser::{Atom, CodePoints, Constant};

use crate::clause;
use crate::machine::{Addr, Cell, Machine};
use crate::stream;
use crate::stream::{EndOfStream, EofAction, Mode, Stream, StreamTy};

use std::cell::RefCell;
use std::collections::HashMap;
use std::convert::TryInto;
use std::fs;
use std::fs::OpenOptions;
use std::io;
use std::io::{Read, Write};
use std::rc::Rc;

impl Machine {
    pub(super) fn permission_error(
        &mut self,
        operation: Constant,
        ty: Constant,
        term: Cell,
        pi: clause::Pi,
    ) -> Cell {
        let clause::Pi(atom, arity) = pi;
        // error(permission_error(Operation, Type, Term),A/N))
        let c1 = Cell::Con(Constant::Atom(atom));
        let c2 = Cell::Con(Constant::from(Number::from(arity)));
        let fn0 = Cell::Fn(clause::Pi(Atom::from("permission_error"), 3));
        let fn1 = Cell::Fn(clause::Pi(Atom::from("/"), 2));
        let fn2 = Cell::Fn(clause::Pi(Atom::from("error"), 2));

        let h = self.h;
        let cell0 = Cell::Str(h + 1);
        // PutStructure
        self.heap.push(cell0.clone()); // permission_error/3
        self.heap.push(fn0);
        self.h += 2;
        // PutConstant
        self.heap.push(Cell::Con(operation));
        self.heap.push(Cell::Con(ty));
        self.heap.push(term);
        self.h += 3;

        let h = self.h;
        let cell1 = Cell::Str(h + 1);
        // PutStructure
        self.heap.push(cell1.clone()); // (/)/2
        self.heap.push(fn1);
        self.h += 2;
        // PutConstant
        self.heap.push(c1);
        self.heap.push(c2);
        self.h += 2;

        let h = self.h;
        let cell = Cell::Str(h + 1);
        // PutStructure
        self.heap.push(cell.clone()); // error/2
        self.heap.push(fn2);
        self.h += 2;
        // PutConstant
        self.heap.push(cell0);
        self.heap.push(cell1); // (/)/2
        self.h += 2;

        cell
    }

    pub(super) fn stream_mode(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("$stream_mode"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        let constant = match stream.mode() {
            Mode::Read => Constant::Atom(Atom::from("read")),
            Mode::Write(false) => Constant::Atom(Atom::from("write")),
            Mode::Write(true) => Constant::Atom(Atom::from("append")),
        };

        self.registers[2] = Cell::Con(constant);

        self.unify(Addr::Reg(1), Addr::Reg(2));
        Ok(())
    }

    pub(super) fn open_file_stream(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let a2 = self.deref(Addr::Reg(2));
        let a3 = self.deref(Addr::Reg(3));
        let a4 = self.deref(Addr::Reg(4));
        let a5 = self.deref(Addr::Reg(5));
        // let a6 = self.deref(Addr::Reg(6));
        // let a7 = self.deref(Addr::Reg(7));
        let path = match self.store(a0) {
            Cell::Con(Constant::Atom(atom)) => atom.clone(),
            _ => unreachable!(),
        };
        let mode = match self.store(a1) {
            Cell::Con(Constant::Atom(atom)) => atom,
            _ => unreachable!(),
        };
        let mode = match &**mode {
            "read" => Mode::Read,
            "write" => Mode::Write(false),
            "append" => Mode::Write(true),
            _ => unreachable!(),
        };
        let ty = match self.store(a2) {
            Cell::Con(Constant::Atom(atom)) => Some(atom),
            _ => None,
        };
        let ty = match ty {
            None => StreamTy::Text,
            Some(ty) => match &**ty {
                "text" => StreamTy::Text,
                "binary" => StreamTy::Binary,
                _ => unreachable!(),
            },
        };
        let reposition = match self.store(a3) {
            Cell::Con(Constant::Atom(atom)) => Some(atom),
            _ => None,
        };
        let reposition = match reposition {
            None => false,
            Some(reposition) => match &**reposition {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
        };
        let eof_action = match self.store(a4) {
            Cell::Con(Constant::Atom(atom)) => Some(atom),
            _ => None,
        };
        let eof_action = match eof_action {
            None => EofAction::EofCode,
            Some(eof_action) => match &**eof_action {
                "error" => EofAction::Error,
                "eof_code" => EofAction::EofCode,
                "reset" => EofAction::Reset,
                _ => unreachable!(),
            },
        };
        let alias = match self.store(a5) {
            Cell::Con(Constant::Atom(atom)) => Some(atom.clone()),
            _ => None,
        };
        let mut file = OpenOptions::new();
        match mode {
            Mode::Read => file.read(true),
            Mode::Write(true) => file.append(true),
            Mode::Write(false) => file.write(true),
        };
        let pi = clause::Pi(Atom::from("$open_file_stream"), 7);
        match fs::metadata(&*path) {
            Ok(metadata) => {
                if !metadata.is_file() {
                    let operation = Constant::Atom(Atom::from("open"));
                    let ty = Constant::Atom(Atom::from("source_sink"));
                    let path = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, path, pi));
                }
                if let Mode::Write(_) = mode {
                    let permissions = metadata.permissions();
                    if permissions.readonly() {
                        let operation = Constant::Atom(Atom::from("open"));
                        let ty = Constant::Atom(Atom::from("source_sink"));
                        let path = self.store(a0).clone();
                        let cell =
                            self.permission_error(operation, ty, path, pi);
                        return Err(cell);
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let category = Constant::Atom(Atom::from("source_sink"));
                let path = self.store(a0).clone();
                return Err(self.existence_error(category, path, pi));
            }
            Err(e) => panic!("fs::metadata: {:?}", e),
        }
        match file.open(&*path) {
            Ok(file) => {
                //*
                let file = Rc::new(RefCell::new(file));
                let file = stream::File {
                    inner: file,
                    name: String::from(&*path),
                    mode,
                    ty,
                    reposition,
                    eof_action,
                    end_of_stream: EndOfStream::Not,
                };
                // */
                /*
                let mut file = stream::File::new(file, mode);
                file.name = String::from(path);
                file.ty = ty;
                file.reposition = reposition;
                file.eof_action = eof_action;
                // */
                let stream = Stream::File(file);
                let mut id = 0;
                loop {
                    if self.streams.get(&id).is_none() {
                        self.streams.insert(id, stream);
                        break;
                    } else {
                        id += 1;
                    }
                }
                if let Some(alias) = alias {
                    self.alias_stream.insert(String::from(&*alias), id);
                }
                let constant = Constant::from(Number::from(id));

                let stream_atom = Atom::from("stream");
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(stream_atom, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
                Ok(())
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let category = Constant::Atom(Atom::from("source_sink"));
                let path = self.store(a0).clone();
                Err(self.existence_error(category, path, pi))
            }
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                let operation = Constant::Atom(Atom::from("open"));
                let ty = Constant::Atom(Atom::from("source_sink"));
                let path = self.store(a0).clone();
                Err(self.permission_error(operation, ty, path, pi))
            }
            Err(e) if e.kind() == io::ErrorKind::Other => {
                panic!("Other: {:?}", e)
            }
            Err(e) => panic!("Unknown error: {:?}", e),
        }
    }

    pub(super) fn get_single_char(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("get_single_char"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let mut stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => (),
            Mode::Write(_) => {
                let operation = Constant::Atom(Atom::from("input"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
        }
        loop {
            match stream {
                Stream::BoxedStream(boxed_stream) => {
                    stream = &mut boxed_stream.stream
                }
                _ => break,
            }
        }
        let c = match stream {
            Stream::BoxedStream(_) => unreachable!(),
            Stream::Cursor(cursor) => {
                let inner = &mut *cursor.inner.borrow_mut();
                let mut codepoints = CodePoints::from(inner);
                codepoints.next()
            }
            Stream::File(file) => {
                let inner = &mut *file.inner.borrow_mut();
                let mut codepoints = CodePoints::from(inner);
                codepoints.next()
            }
            Stream::Stdin => {
                let stdin = stream::stdin();
                let handle = stdin.lock();
                #[cfg(not(any(
                    target_arch = "wasm32",
                    target_os = "android"
                )))]
                {
                    let try_raw_mode = handle.buffer().is_empty();
                    if try_raw_mode {
                        if terminal::enable_raw_mode().is_ok() {
                            let key;
                            loop {
                                let key_ = event::read();
                                if let Ok(Event::Key(key_)) = key_ {
                                    match key_.code {
                                        KeyCode::Char(_)
                                        | KeyCode::Enter
                                        | KeyCode::Tab => {
                                            key = key_;
                                            break;
                                        }
                                        _ => (),
                                    }
                                }
                            }
                            if let Err(e) = terminal::disable_raw_mode() {
                                panic!("failed to disable raw mode: {:?}", e);
                            }
                            let ctrl_c = KeyEvent {
                                code: KeyCode::Char('c'),
                                modifiers: KeyModifiers::CONTROL,
                            };
                            if key == ctrl_c {
                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    return Err(self.interruption_error(pi));
                                }
                                #[cfg(target_arch = "wasm32")]
                                None
                            } else {
                                match key.code {
                                    KeyCode::Enter => Some(Ok('\n')),
                                    KeyCode::Tab => Some(Ok('\t')),
                                    KeyCode::Char(c) => Some(Ok(c)),
                                    _ => unreachable!(),
                                }
                            }
                        } else {
                            eprintln!("failed to enable raw mode");
                            CodePoints::from(handle).next()
                        }
                    } else {
                        CodePoints::from(handle).next()
                    }
                }
                // FIXME: Alternative?
                #[cfg(any(target_arch = "wasm32", target_os = "android"))]
                {
                    let tmp = CodePoints::from(handle).next();
                    tmp
                }
            }
            _ => unreachable!(),
        };
        stream.update_end_of_stream();
        match c {
            Some(Ok(c)) => {
                let constant = Constant::Atom(Atom::from(String::from(c)));
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
            // TODO: Handle the error.
            Some(Err(e)) => panic!("{:?}", e),
            // TODO: FIXME.
            None => panic!("get_single_char"),
        }
        Ok(())
    }

    pub(super) fn get_char(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("get_char"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let mut stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => (),
            Mode::Write(_) => {
                let operation = Constant::Atom(Atom::from("input"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
        }
        loop {
            match stream.end_of_stream() {
                EndOfStream::Not => (),
                EndOfStream::At => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    let constant = Constant::Atom(Atom::from("end_of_file"));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    break;
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let err_atom = Atom::from("error");
                        let constant = {
                            let atom = Atom::from("past_end_of_stream");
                            Constant::Atom(atom)
                        };
                        // PutStructure
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                        self.h += 2;
                        // SetValue
                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        return Err(Cell::Str(h + 1));
                    }
                    EofAction::EofCode => {
                        let constant =
                            Constant::Atom(Atom::from("end_of_file"));
                        self.registers[2] = Cell::Con(constant);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                        break;
                    }
                    EofAction::Reset => {
                        stream.set_end_of_stream(EndOfStream::Not);
                        // FIXME: Handle the `Err`or.
                        let _ = stream.reset();
                    }
                },
            }
            let mut codepoints = CodePoints::from(&mut stream);
            match codepoints.next() {
                Some(Ok(c)) => {
                    stream.update_end_of_stream();
                    let constant = Constant::Atom(Atom::from(String::from(c)));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                Some(Err(e)) => panic!("get_char: {:?}", e),
                None => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    continue;
                }
            }
            break;
        }
        Ok(())
    }

    pub(super) fn get_byte(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("get_byte"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => (),
            Mode::Write(_) => {
                let operation = Constant::Atom(Atom::from("input"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
        }
        loop {
            match stream.end_of_stream() {
                EndOfStream::Not => (),
                EndOfStream::At => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    let constant = Constant::from(Number::from(-1));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    break;
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let err_atom = Atom::from("error");
                        let constant = {
                            let atom = Atom::from("past_end_of_stream");
                            Constant::Atom(atom)
                        };
                        // PutStructure
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                        self.h += 2;
                        // SetValue
                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        return Err(Cell::Str(h + 1));
                    }
                    EofAction::EofCode => {
                        let constant = Constant::from(Number::from(-1));
                        self.registers[2] = Cell::Con(constant);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                        break;
                    }
                    EofAction::Reset => {
                        stream.set_end_of_stream(EndOfStream::Not);
                        // FIXME: Handle the `Err`or.
                        let _ = stream.reset();
                    }
                },
            }
            let mut bytes = stream.bytes();
            match bytes.next() {
                Some(Ok(b)) => {
                    stream.update_end_of_stream();
                    let b: usize = b.try_into().unwrap();
                    let constant = Constant::from(Number::from(b));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                Some(Err(e)) => panic!("get_byte: {:?}", e),
                None => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    continue;
                }
            }
            break;
        }
        Ok(())
    }

    pub(super) fn read_term_from_stream(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("get_byte"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => (),
            Mode::Write(_) => {
                let operation = Constant::Atom(Atom::from("input"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
        }
        /*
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
            Some(id) => self.streams.get_mut(&id),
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

                self.registers[5] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(5));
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
        // */
        let term = {
            let mut stream = ast::parsing_stream(stream).unwrap();
            Parser::new(&mut stream, self.flags.lexer, &self.ops).read_term()
        };
        let term = match term {
            Ok(term) => term,
            Err(ast::ParserError::UnexpectedEof) => {
                let constant = Constant::Atom(Atom::from("end_of_file"));
                self.registers[5] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(5));
                return Ok(());
            }
            Err(e) => {
                let err_atom = Atom::from("error");
                let constant = {
                    let atom = Atom::from(e.as_str());
                    Constant::Atom(atom)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                return Err(Cell::Str(h + 1));
            }
        };

        let (cell, vs, vs0, vns) = self.term_to_heap(term);
        let singletons: Vec<_> =
            vns.iter().filter(|(_, v)| vs0[v] <= 1).collect();

        self.registers[5] = cell;
        self.unify(Addr::Reg(1), Addr::Reg(5));
        if self.fail {
            return Ok(());
        }

        let emptylist = Constant::Atom(Atom::from("[]"));
        let mut list = Cell::Con(emptylist.clone());
        for v in vs.iter().rev() {
            let h = self.h;
            self.heap.push(v.clone());
            self.heap.push(list);
            self.h += 2;
            list = Cell::Lis(h);
        }

        self.registers[5] = list;
        self.unify(Addr::Reg(2), Addr::Reg(5));
        if self.fail {
            return Ok(());
        }

        let mut list = Cell::Con(emptylist.clone());
        let pi = {
            let eq_atom = Atom::from("=");
            Cell::Fn(clause::Pi(eq_atom, 2))
        };
        for v in vs.iter().rev() {
            let (atom, v) = match vns.iter().find(|(_, v0)| *v0 == v) {
                Some((atom, v)) => (atom.clone(), v),
                None => continue,
            };
            // PutStructure
            let h = self.h;
            let cell = Cell::Str(h + 1);
            self.heap.push(cell.clone());
            self.heap.push(pi.clone());
            self.h += 2;
            // SetValue
            self.heap.push(Cell::Con(Constant::Atom(atom)));
            self.heap.push(v.clone());
            self.h += 2; // Arity.

            let h = self.h;
            self.heap.push(cell);
            self.heap.push(list);
            self.h += 2;
            list = Cell::Lis(h);
        }

        self.registers[5] = list;
        self.unify(Addr::Reg(3), Addr::Reg(5));
        if self.fail {
            return Ok(());
        }

        let mut list = Cell::Con(emptylist);
        // let pi = {
        //     let eq_atom = Atom::from("=");
        //     Cell::Fn(clause::Pi(eq_atom, 2))
        // };
        for v in vs.iter().rev() {
            let (atom, v) = match singletons.iter().find(|(_, v0)| *v0 == v) {
                Some((atom, v)) => ((*atom).clone(), (*v).clone()),
                None => continue,
            };
            let h = self.h;
            let cell = Cell::Str(h + 1);
            self.heap.push(cell.clone());
            self.heap.push(pi.clone());
            self.h += 2;
            self.heap.push(Cell::Con(Constant::Atom(atom)));
            self.heap.push(v);
            self.h += 2; // Arity.

            let h = self.h;
            self.heap.push(cell);
            self.heap.push(list);
            self.h += 2;
            list = Cell::Lis(h);
        }

        self.registers[5] = list;
        self.unify(Addr::Reg(4), Addr::Reg(5));
        Ok(())
    }

    /*
    pub(super) fn put_char(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let atom = match self.store(a1) {
            Cell::Con(Constant::Atom(atom)) => atom.clone(),
            _ => unreachable!(),
        };
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("$put_char"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => {
                let operation = Constant::Atom(Atom::from("output"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
            Mode::Write(_) => (),
        }
        stream.write_all(atom.as_bytes()).unwrap();
        Ok(())
    }
    // */

    pub(super) fn flush_stream(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("$flush_stream"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => {
                let operation = Constant::Atom(Atom::from("output"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
            Mode::Write(_) => (),
        }
        stream.flush().unwrap();
        Ok(())
    }

    pub(super) fn write_atomic(&mut self) -> Result<(), Cell> {
        let a0 = self.deref(Addr::Reg(0));
        let cell = self.store(Addr::Reg(1)).clone();
        let (term, stream_id) = match *self.store(a0) {
            Cell::Str(a) => {
                let pi = match &self.heap[a] {
                    Cell::Fn(pi) => pi,
                    _ => unreachable!(),
                };
                /*
                if pi.pair() != ("stream", 1) {
                    unreachable!()
                }
                match self.store(Addr::Heap(a + 1)) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => (Cell::Str(a), n.to_usize()),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
                // */
                match pi.pair() {
                    ("stream", 1) => match &self.heap[a + 1] {
                        Cell::Con(Constant::Number(n)) => match &**n {
                            Number::Int(n) => (Cell::Str(a), n.to_usize()),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(ref atom)) => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (Cell::Con(Constant::Atom(atom.clone())), stream_id)
            }
            _ => unreachable!(),
        };
        let pi = clause::Pi(Atom::from("$write_atomic"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: clause::Pi| -> Cell {
                let category = Constant::Atom(Atom::from("stream"));
                m.existence_error(category, cell, pi)
            };
        let stream = match stream_id {
            Some(stream_id) => match self.streams.get_mut(&stream_id) {
                Some(stream) => stream,
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        match stream.mode() {
            Mode::Read => {
                let operation = Constant::Atom(Atom::from("output"));
                let ty = Constant::Atom(Atom::from("stream"));
                return Err(self.permission_error(operation, ty, term, pi));
            }
            Mode::Write(_) => (),
        }
        match cell {
            Cell::Con(Constant::Atom(s)) => write!(stream, "{}", s).unwrap(),
            Cell::Con(Constant::Number(n)) => write!(stream, "{}", n).unwrap(),
            // cell => panic!("{:?} {:?}", cell, self.heap),
            _ => unreachable!(),
        }
        Ok(())
    }

    pub(super) fn term_to_heap(
        &mut self,
        term: Term,
    ) -> (Cell, Vec<Cell>, HashMap<Cell, usize>, HashMap<Atom, Cell>) {
        // TODO: Convert all `AnonVar` to `Var("_{}")` where {} is an integer.
        // Store the references first.
        let mut vns: HashMap<_, Cell> = HashMap::new();
        let mut vs = Vec::new();
        let mut vs0 = HashMap::new();
        let mut terms_cells = Vec::new();
        for term in term.post_order_iter() {
            match term {
                term @ Term::AnonVar => terms_cells.push((Some(term), None)),
                term @ Term::Var(_) => terms_cells.push((Some(term), None)),
                Term::Atomic(constant) => {
                    terms_cells.push((None, Some(Cell::Con(constant.clone()))))
                }
                Term::Cons(..) => {
                    let h = self.h;
                    let len = terms_cells.len();
                    for term_cell in terms_cells.drain(len - 2..) {
                        match term_cell {
                            (Some(Term::AnonVar), None) => {
                                let h = self.h;
                                let cell = Cell::Ref(Addr::Heap(h));
                                let n = vs0.entry(cell.clone()).or_insert(0);
                                if *n == 0 {
                                    vs.push(cell.clone());
                                }
                                *n += 1;
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            (Some(Term::Var(var)), None) => {
                                let cell = match vns.get(var) {
                                    Some(cell) => cell.clone(),
                                    None => {
                                        let h = self.h;
                                        let cell = Cell::Ref(Addr::Heap(h));
                                        vns.insert(var.clone(), cell.clone());
                                        cell
                                    }
                                };
                                let n = vs0.entry(cell.clone()).or_insert(0);
                                if *n == 0 {
                                    vs.push(cell.clone());
                                }
                                *n += 1;
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            (None, Some(cell)) => {
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            _ => unreachable!(),
                        }
                    }
                    terms_cells.push((None, Some(Cell::Lis(h))));
                }
                Term::Compound(atom, args) => {
                    assert!(!args.is_empty());
                    let arity = args.len();
                    let pi = clause::Pi(atom.clone(), arity);
                    let len = terms_cells.len();
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(pi));
                    self.h += 2;
                    for term_cell in terms_cells.drain(len - arity..) {
                        match term_cell {
                            (Some(Term::AnonVar), None) => {
                                let h = self.h;
                                let cell = Cell::Ref(Addr::Heap(h));
                                let n = vs0.entry(cell.clone()).or_insert(0);
                                if *n == 0 {
                                    vs.push(cell.clone());
                                }
                                *n += 1;
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            (Some(Term::Var(var)), None) => {
                                let cell = match vns.get(var) {
                                    Some(cell) => cell.clone(),
                                    None => {
                                        let h = self.h;
                                        let cell = Cell::Ref(Addr::Heap(h));
                                        vns.insert(var.clone(), cell.clone());
                                        cell
                                    }
                                };
                                let n = vs0.entry(cell.clone()).or_insert(0);
                                if *n == 0 {
                                    vs.push(cell.clone());
                                }
                                *n += 1;
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            (None, Some(cell)) => {
                                self.heap.push(cell);
                                self.h += 1;
                            }
                            _ => unreachable!(),
                        }
                    }
                    // self.h += arity;
                    terms_cells.push((None, Some(Cell::Str(h + 1))));
                }
            }
        }
        assert!(terms_cells.len() == 1);
        let cell = match terms_cells.pop().unwrap() {
            (Some(Term::AnonVar), None) => {
                let h = self.h;
                let cell = Cell::Ref(Addr::Heap(h));
                let n = vs0.entry(cell.clone()).or_insert(0);
                if *n == 0 {
                    vs.push(cell.clone());
                }
                *n += 1;
                self.heap.push(cell.clone());
                self.h += 1;
                cell
            }
            (Some(Term::Var(var)), None) => {
                let cell = match vns.get(var) {
                    Some(cell) => cell.clone(),
                    None => {
                        let h = self.h;
                        let cell = Cell::Ref(Addr::Heap(h));
                        vns.insert(var.clone(), cell.clone());
                        cell
                    }
                };
                let n = vs0.entry(cell.clone()).or_insert(0);
                if *n == 0 {
                    vs.push(cell.clone());
                }
                *n += 1;
                self.heap.push(cell.clone());
                self.h += 1;
                cell
            }
            (None, Some(cell)) => cell,
            _ => unreachable!(),
        };
        (cell, vs, vs0, vns)
    }
}
