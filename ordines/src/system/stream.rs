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
    pub(super) fn stream_mode(&mut self) {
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

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        };
        let constant = match stream.mode() {
            Mode::Read => {
                let atom = Atom::from("read");
                Constant::Atom(atom)
            }
            Mode::Write(false) => {
                let atom = Atom::from("write");
                Constant::Atom(atom)
            }
            Mode::Write(true) => {
                let atom = Atom::from("append");
                Constant::Atom(atom)
            }
        };

        self.registers[2] = Cell::Con(constant);

        self.unify(Addr::Reg(1), Addr::Reg(2));
    }

    pub(super) fn open_options(&mut self) {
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
        match fs::metadata(&*path) {
            Ok(metadata) => {
                if !metadata.is_file() {
                    let err_atom = Atom::from("err");
                    let constant = {
                        let atom = Atom::from("not_a_file");
                        Constant::Atom(atom)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[7] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(6), Addr::Reg(7));
                    return;
                }
                if let Mode::Write(_) = mode {
                    let permissions = metadata.permissions();
                    if permissions.readonly() {
                        let err_atom = Atom::from("err");
                        let constant = {
                            let atom = Atom::from("readonly");
                            Constant::Atom(atom)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(err_atom, 1)));
                        self.h += 2;

                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        self.registers[7] = Cell::Str(h + 1);
                        self.unify(Addr::Reg(6), Addr::Reg(7));
                        return;
                    }
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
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

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
                return;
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
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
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

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
            }
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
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

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
            }
            Err(e) if e.kind() == io::ErrorKind::Other => {
                panic!("Other: {:?}", e)
            }
            Err(e) => panic!("Unknown error: {:?}", e),
        }
    }

    pub(super) fn get_single_char(&mut self) {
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
            Some(id) => self.streams.get_mut(&id),
            None => None,
        };
        let mut stream = match stream {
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
        let stream_id = stream_id.unwrap();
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
                                    let atom = Atom::from("get_single_char");
                                    self.interruption_error(clause::Pi(
                                        atom, 1,
                                    ));
                                    return;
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
                            CodePoints::from(stream).next()
                        }
                    } else {
                        CodePoints::from(stream).next()
                    }
                }
                // FIXME: Alternative?
                #[cfg(any(target_arch = "wasm32", target_os = "android"))]
                CodePoints::from(stream).next()
            }
            _ => unreachable!(),
        };
        self.streams
            .get_mut(&stream_id)
            .unwrap()
            .update_end_of_stream();
        match c {
            Some(Ok(c)) => {
                let ok_atom = Atom::from("ok");
                let constant = {
                    let atom = Atom::from(String::from(c));
                    Constant::Atom(atom)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
            // TODO: Handle the error.
            Some(Err(e)) => panic!("{:?}", e),
            // TODO: FIXME.
            None => {
                let err_atom = Atom::from("err");
                let constant = {
                    let atom = Atom::from("interrupt");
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
            }
        }
    }

    pub(super) fn get_char(&mut self) {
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
        loop {
            let stream = self.streams.get_mut(&stream_id).unwrap();
            match stream.end_of_stream() {
                EndOfStream::Not => (),
                EndOfStream::At => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    let ok_atom = Atom::from("ok");
                    let constant = {
                        let atom = Atom::from("end_of_file");
                        Constant::Atom(atom)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    break;
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let err_atom = Atom::from("err");
                        let constant = {
                            let atom = Atom::from("past_end_of_stream");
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
                        break;
                    }
                    EofAction::EofCode => {
                        let ok_atom = Atom::from("ok");
                        let constant = {
                            let atom = Atom::from("end_of_file");
                            Constant::Atom(atom)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                        self.h += 2;

                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        self.registers[2] = Cell::Str(h + 1);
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
            let mut codepoints = CodePoints::from(stream);
            match codepoints.next() {
                Some(c) => {
                    self.streams
                        .get_mut(&stream_id)
                        .unwrap()
                        .update_end_of_stream();
                    let ok_atom = Atom::from("ok");
                    let constant = {
                        let c = c.unwrap(); // FIXME: Handle the `Err`or.
                        let atom = Atom::from(String::from(c));
                        Constant::Atom(atom)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                None => {
                    self.streams
                        .get_mut(&stream_id)
                        .unwrap()
                        .set_end_of_stream(EndOfStream::Past);
                    continue;
                }
            }
            break;
        }
    }

    pub(super) fn get_byte(&mut self) {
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
        loop {
            let stream = self.streams.get_mut(&stream_id).unwrap();
            match stream.end_of_stream() {
                EndOfStream::Not => (),
                EndOfStream::At => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    let ok_atom = Atom::from("ok");
                    let constant = {
                        let atom = Atom::from("end_of_file");
                        Constant::Atom(atom)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    break;
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let err_atom = Atom::from("err");
                        let constant = {
                            let atom = Atom::from("past_end_of_stream");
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
                        break;
                    }
                    EofAction::EofCode => {
                        let ok_atom = Atom::from("ok");
                        let constant = {
                            let atom = Atom::from("end_of_file");
                            Constant::Atom(atom)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                        self.h += 2;

                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        self.registers[2] = Cell::Str(h + 1);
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
                Some(b) => {
                    self.streams
                        .get_mut(&stream_id)
                        .unwrap()
                        .update_end_of_stream();
                    let ok_atom = Atom::from("ok");
                    let constant = {
                        let b = b.unwrap(); // FIXME: Handle the `Err`or.
                        let b: usize = b.try_into().unwrap();
                        Constant::from(Number::from(b))
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                None => {
                    self.streams
                        .get_mut(&stream_id)
                        .unwrap()
                        .set_end_of_stream(EndOfStream::Past);
                    continue;
                }
            }
            break;
        }
    }

    pub(super) fn read_term_from_stream(&mut self) {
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
        let term = {
            let mut stream = ast::parsing_stream(stream).unwrap();
            Parser::new(&mut stream, self.flags.lexer, &self.ops).read_term()
        };
        let term = match term {
            Ok(term) => term,
            Err(ast::ParserError::UnexpectedEof) => {
                let ok_atom = Atom::from("ok");
                let constant = {
                    let atom = Atom::from("end_of_file");
                    Constant::Atom(atom)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[5] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(5));
                return;
            }
            Err(e) => {
                let err_atom = Atom::from("err");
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

                self.registers[5] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(5));
                return;
            }
        };

        let (cell, vs, vs0, vns) = self.term_to_heap(term);
        let singletons: Vec<_> =
            vns.iter().filter(|(_, v)| vs0[v] <= 1).collect();

        let ok_atom = Atom::from("ok");
        let h = self.h;
        self.heap.push(Cell::Str(h + 1));
        self.heap.push(Cell::Fn(clause::Pi(ok_atom, 1)));
        self.h += 2;

        self.heap.push(cell);
        self.h += 1;

        self.registers[5] = Cell::Str(h + 1);
        self.unify(Addr::Reg(1), Addr::Reg(5));
        if self.fail {
            return;
        }

        let emptylist = {
            let emptylist_atom = Atom::from("[]");
            Constant::Atom(emptylist_atom)
        };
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
            return;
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
            let h = self.h;
            let cell = Cell::Str(h + 1);
            self.heap.push(cell.clone());
            self.heap.push(pi.clone());
            self.h += 2;
            self.heap.push(Cell::Con(Constant::Atom(atom.clone())));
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
            return;
        }

        let mut list = Cell::Con(emptylist);
        // let pi = {
        //     let eq_atom = Atom::from("=");
        //     Cell::Fn(clause::Pi(eq_atom, 2))
        // };
        for v in vs.iter().rev() {
            let (atom, v) = match singletons.iter().find(|(_, v0)| *v0 == v) {
                Some((atom, v)) => (*atom, v),
                None => continue,
            };
            let h = self.h;
            let cell = Cell::Str(h + 1);
            self.heap.push(cell.clone());
            self.heap.push(pi.clone());
            self.h += 2;
            self.heap.push(Cell::Con(Constant::Atom(atom.clone())));
            self.heap.push((*v).clone());
            self.h += 2; // Arity.

            let h = self.h;
            self.heap.push(cell);
            self.heap.push(list);
            self.h += 2;
            list = Cell::Lis(h);
        }

        self.registers[5] = list;
        self.unify(Addr::Reg(4), Addr::Reg(5));
    }

    pub(super) fn put_char(&mut self) {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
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
        let atom = match self.store(a1) {
            Cell::Con(Constant::Atom(atom)) => atom.clone(),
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

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        };
        match stream.mode() {
            Mode::Write(_) => (),
            Mode::Read => {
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
        stream.write_all(atom.as_bytes()).unwrap();
    }

    pub(super) fn flush_stream(&mut self) {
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

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        };
        match stream.mode() {
            Mode::Write(_) => stream.flush().unwrap(),
            Mode::Read => {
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
            }
        }
    }

    pub(super) fn write_atomic(&mut self) {
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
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
        let cell = self.store(a1).clone();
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

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        };
        match stream.mode() {
            Mode::Write(_) => (),
            Mode::Read => {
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
        match cell {
            Cell::Con(Constant::Atom(s)) => write!(stream, "{}", s).unwrap(),
            Cell::Con(Constant::Number(n)) => write!(stream, "{}", n).unwrap(),
            // cell => panic!("{:?} {:?}", cell, self.heap),
            _ => unreachable!(),
        }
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
