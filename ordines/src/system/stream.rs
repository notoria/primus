#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::terminal;
use prolog_number::Number;
use prolog_parser::{ast, Parser, Sym, Term};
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

impl<'sym> Machine<'sym> {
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let sym = self.interner.intern_str("read");
                Constant::Atom(sym)
            }
            Mode::Write(false) => {
                let sym = self.interner.intern_str("write");
                Constant::Atom(sym)
            }
            Mode::Write(true) => {
                let sym = self.interner.intern_str("append");
                Constant::Atom(sym)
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
        let path = match *self.store(a0) {
            Cell::Con(Constant::Atom(sym)) => sym,
            _ => unreachable!(),
        };
        let mode = match *self.store(a1) {
            Cell::Con(Constant::Atom(sym)) => sym,
            _ => unreachable!(),
        };
        let mode = match mode {
            "read" => Mode::Read,
            "write" => Mode::Write(false),
            "append" => Mode::Write(true),
            _ => unreachable!(),
        };
        let ty = match *self.store(a2) {
            Cell::Con(Constant::Atom(sym)) => Some(sym),
            _ => None,
        };
        let ty = match ty {
            None => StreamTy::Text,
            Some(ty) => match ty {
                "text" => StreamTy::Text,
                "binary" => StreamTy::Binary,
                _ => unreachable!(),
            },
        };
        let reposition = match *self.store(a3) {
            Cell::Con(Constant::Atom(sym)) => Some(sym),
            _ => None,
        };
        let reposition = match reposition {
            None => false,
            Some(reposition) => match reposition {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
        };
        let eof_action = match *self.store(a4) {
            Cell::Con(Constant::Atom(sym)) => Some(sym),
            _ => None,
        };
        let eof_action = match eof_action {
            None => EofAction::EofCode,
            Some(eof_action) => match eof_action {
                "error" => EofAction::Error,
                "eof_code" => EofAction::EofCode,
                "reset" => EofAction::Reset,
                _ => unreachable!(),
            },
        };
        let alias = match *self.store(a5) {
            Cell::Con(Constant::Atom(sym)) => Some(sym),
            _ => None,
        };
        let mut file = OpenOptions::new();
        match mode {
            Mode::Read => file.read(true),
            Mode::Write(true) => file.append(true),
            Mode::Write(false) => file.write(true),
        };
        match fs::metadata(path) {
            Ok(metadata) => {
                if !metadata.is_file() {
                    let err_sym = self.interner.intern_str("err");
                    let constant = {
                        let sym = self.interner.intern_str("not_a_file");
                        Constant::Atom(sym)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                        let err_sym = self.interner.intern_str("err");
                        let constant = {
                            let sym = self.interner.intern_str("readonly");
                            Constant::Atom(sym)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
                return;
            }
            Err(e) => panic!("fs::metadata: {:?}", e),
        }
        match file.open(path) {
            Ok(file) => {
                //*
                let file = Rc::new(RefCell::new(file));
                let file = stream::File {
                    inner: file,
                    name: String::from(path),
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
                let mut stream_id = 0;
                loop {
                    if self.streams.get(&stream_id).is_none() {
                        self.streams.insert(stream_id, stream);
                        break;
                    } else {
                        stream_id += 1;
                    }
                }
                if let Some(alias) = alias {
                    self.alias_stream.insert(alias, stream_id);
                }
                let id: isize = stream_id.try_into().unwrap();
                let constant = Constant::Number(Number::Isize(id));

                let stream_sym = self.interner.intern_str("stream");
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(stream_sym, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[7] = Cell::Str(h + 1);
                self.unify(Addr::Reg(6), Addr::Reg(7));
            }
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
            Stream::Stdin(stdin) => {
                #[cfg(not(any(
                    target_arch = "wasm32",
                    target_os = "android"
                )))]
                {
                    let try_raw_mode = stdin
                        .borrow_mut()
                        .buffer()
                        .is_empty();
                    if try_raw_mode {
                        if let Ok(_) = terminal::enable_raw_mode() {
                            let key;
                            loop {
                                let key_ = event::read();
                                if let Ok(key_) = key_ {
                                    if let Event::Key(key_) = key_ {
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
                                    let sym = self
                                        .interner
                                        .intern_str("get_single_char");
                                    self.interruption_error(clause::Pi(sym, 1));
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
                let ok_sym = self.interner.intern_str("ok");
                let constant = {
                    let sym = self.interner.intern(Atom::from(c));
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("interrupt");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                    let ok_sym = self.interner.intern_str("ok");
                    let constant = {
                        let sym = self.interner.intern_str("end_of_file");
                        Constant::Atom(sym)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    break;
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let err_sym = self.interner.intern_str("err");
                        let constant = {
                            let sym =
                                self.interner.intern_str("past_end_of_stream");
                            Constant::Atom(sym)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
                        self.h += 2;

                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        self.registers[2] = Cell::Str(h + 1);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                        break;
                    }
                    EofAction::EofCode => {
                        let ok_sym = self.interner.intern_str("ok");
                        let constant = {
                            let sym = self.interner.intern_str("end_of_file");
                            Constant::Atom(sym)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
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
                    let ok_sym = self.interner.intern_str("ok");
                    let constant = {
                        let c = c.unwrap(); // FIXME: Handle the `Err`or.
                        let sym = self.interner.intern(Atom::from(c));
                        Constant::Atom(sym)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                None => self
                    .streams
                    .get_mut(&stream_id)
                    .unwrap()
                    .set_end_of_stream(EndOfStream::Past),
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                    let ok_sym = self.interner.intern_str("ok");
                    let constant = {
                        let sym = self.interner.intern_str("end_of_file");
                        Constant::Atom(sym)
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    break;
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let err_sym = self.interner.intern_str("err");
                        let constant = {
                            let sym =
                                self.interner.intern_str("past_end_of_stream");
                            Constant::Atom(sym)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
                        self.h += 2;

                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        self.registers[2] = Cell::Str(h + 1);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                        break;
                    }
                    EofAction::EofCode => {
                        let ok_sym = self.interner.intern_str("ok");
                        let constant = {
                            let sym = self.interner.intern_str("end_of_file");
                            Constant::Atom(sym)
                        };
                        let h = self.h;
                        self.heap.push(Cell::Str(h + 1));
                        self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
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
                    let ok_sym = self.interner.intern_str("ok");
                    let constant = {
                        let b = b.unwrap(); // FIXME: Handle the `Err`or.
                        let b = b.try_into().unwrap();
                        Constant::Number(Number::Isize(b))
                    };
                    let h = self.h;
                    self.heap.push(Cell::Str(h + 1));
                    self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
                    self.h += 2;

                    self.heap.push(Cell::Con(constant));
                    self.h += 1;

                    self.registers[2] = Cell::Str(h + 1);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                }
                None => self
                    .streams
                    .get_mut(&stream_id)
                    .unwrap()
                    .set_end_of_stream(EndOfStream::Past),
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
            Parser::new(self.interner, &mut stream, self.flags.lexer, &self.ops)
                .read_term()
        };
        let term = match term {
            Ok(term) => term,
            Err(ast::ParserError::UnexpectedEof) => {
                let ok_sym = self.interner.intern_str("ok");
                let constant = {
                    let sym = self.interner.intern_str("end_of_file");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[5] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(5));
                return;
            }
            Err(e) => {
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str(e.as_str());
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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

        let ok_sym = self.interner.intern_str("ok");
        let h = self.h;
        self.heap.push(Cell::Str(h + 1));
        self.heap.push(Cell::Fn(clause::Pi(ok_sym, 1)));
        self.h += 2;

        self.heap.push(cell);
        self.h += 1;

        self.registers[5] = Cell::Str(h + 1);
        self.unify(Addr::Reg(1), Addr::Reg(5));
        if self.fail {
            return;
        }

        let emptylist = {
            let emptylist_sym = self.interner.intern_str("[]");
            Constant::Atom(emptylist_sym)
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
            let eq_sym = self.interner.intern_str("=");
            Cell::Fn(clause::Pi(eq_sym, 2))
        };
        for v in vs.iter().rev() {
            let (sym, v) = match vns.iter().filter(|(_, v0)| *v0 == v).next() {
                Some((sym, v)) => (*sym, v),
                None => continue,
            };
            let h = self.h;
            let cell = Cell::Str(h + 1);
            self.heap.push(cell.clone());
            self.heap.push(pi.clone());
            self.h += 2;
            self.heap.push(Cell::Con(Constant::Atom(sym.clone())));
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

        let mut list = Cell::Con(emptylist.clone());
        // let pi = {
        //     let eq_sym = self.interner.intern_str("=");
        //     Cell::Fn(clause::Pi(eq_sym, 2))
        // };
        for v in vs.iter().rev() {
            let (sym, v) =
                match singletons.iter().filter(|(_, v0)| *v0 == v).next() {
                    Some((sym, v)) => (*sym, v),
                    None => continue,
                };
            let h = self.h;
            let cell = Cell::Str(h + 1);
            self.heap.push(cell.clone());
            self.heap.push(pi.clone());
            self.h += 2;
            self.heap.push(Cell::Con(Constant::Atom(sym.clone())));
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
            }
            _ => unreachable!(),
        };
        let sym = match *self.store(a1) {
            Cell::Con(Constant::Atom(sym)) => sym,
            _ => unreachable!(),
        };
        let stream = match stream_id {
            Some(id) => self.streams.get_mut(&id),
            None => None,
        };
        let stream = match stream {
            Some(stream) => stream,
            None => {
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
            }
        }
        stream.write_all(sym.as_bytes()).unwrap();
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
                self.h += 2;

                self.heap.push(Cell::Con(constant));
                self.h += 1;

                self.registers[2] = Cell::Str(h + 1);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return;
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
                        Cell::Con(Constant::Number(n)) => {
                            if n.is_integer() {
                                n.to_isize().unwrap().try_into().ok()
                            } else {
                                unreachable!()
                            }
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            Cell::Con(Constant::Atom(sym)) => {
                self.alias_stream.get(sym).cloned()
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("existence");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
                let err_sym = self.interner.intern_str("err");
                let constant = {
                    let sym = self.interner.intern_str("permission_denied");
                    Constant::Atom(sym)
                };
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(clause::Pi(err_sym, 1)));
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
        term: Term<'sym>,
    ) -> (
        Cell<'sym>,
        Vec<Cell<'sym>>,
        HashMap<Cell<'sym>, usize>,
        HashMap<Sym<'sym>, Cell<'sym>>,
    ) {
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
                            (Some(Term::Var(sym)), None) => {
                                let cell = match vns.get(sym) {
                                    Some(cell) => cell.clone(),
                                    None => {
                                        let h = self.h;
                                        let cell = Cell::Ref(Addr::Heap(h));
                                        vns.insert(*sym, cell.clone());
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
                Term::Compound(sym, args) => {
                    assert!(!args.is_empty());
                    let arity = args.len();
                    let pi = clause::Pi(sym, arity);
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
                            (Some(Term::Var(sym)), None) => {
                                let cell = match vns.get(sym) {
                                    Some(cell) => cell.clone(),
                                    None => {
                                        let h = self.h;
                                        let cell = Cell::Ref(Addr::Heap(h));
                                        vns.insert(*sym, cell.clone());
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
            (Some(Term::Var(sym)), None) => {
                let cell = match vns.get(sym) {
                    Some(cell) => cell.clone(),
                    None => {
                        let h = self.h;
                        let cell = Cell::Ref(Addr::Heap(h));
                        vns.insert(sym, cell.clone());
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
