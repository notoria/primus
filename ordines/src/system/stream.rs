#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::terminal;
use prolog::stream::{EndOfStream, EofAction, Mode, StreamTy};
use prolog::{
    self, lexer, Atom, Constant, Num, Number, RawStream, Stream, Term,
};

use crate::machine::{Addr, Cell, Machine};
use crate::predicate::Pi;

use std::cell::RefCell;
use std::convert::TryInto;
use std::fs;
use std::fs::OpenOptions;
use std::io;
use std::io::Write;
use std::rc::Rc;

impl Machine {
    pub(super) fn permission_error(
        &mut self,
        operation: Constant,
        ty: Constant,
        term: Cell,
        pi: Pi,
    ) -> Cell {
        let Pi(atom, arity) = pi;
        // error(permission_error(Operation, Type, Term),A/N))
        let c1 = Cell::Con(Constant::Atom(atom));
        let num = Num::from(Number::from(arity));
        let c2 = Cell::Con(Constant::Number(num));
        let fn0 = Cell::Fn(Pi(Atom::from("permission_error"), 3));
        let fn1 = Cell::Fn(Pi(Atom::from("/"), 2));
        let fn2 = Cell::Fn(Pi(Atom::from("error"), 2));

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
        let pi = Pi(Atom::from("$stream_mode"), 2);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
            Cell::Ref(_) => None,
            Cell::Con(Constant::Atom(atom)) => Some(atom),
            _ => unreachable!(),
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
            Cell::Ref(_) => None,
            Cell::Con(Constant::Atom(atom)) => Some(atom),
            _ => unreachable!(),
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
            Cell::Ref(_) => None,
            Cell::Con(Constant::Atom(atom)) => Some(atom),
            _ => unreachable!(),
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
            Cell::Ref(_) => None,
            Cell::Con(Constant::Atom(atom)) => Some(atom.clone()),
            _ => unreachable!(),
        };
        let mut file = OpenOptions::new();
        match mode {
            Mode::Read => file.read(true),
            Mode::Write(true) => file.append(true),
            Mode::Write(false) => file.write(true),
        };
        let pi = Pi(Atom::from("$open_file_stream"), 7);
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
                /*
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
                // */
                /*
                let mut file = stream::File::new(file, mode);
                file.name = String::from(path);
                file.ty = ty;
                file.reposition = reposition;
                file.eof_action = eof_action;
                // */
                // let stream = Stream::File(file);
                let mut stream = Stream {
                    inner: RawStream::File(file),
                    name: Some(String::from(&*path)),
                    mode,
                    ty,
                    reposition,
                    eof_action,
                    end_of_stream: EndOfStream::Not,
                };
                stream.update_end_of_stream();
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
                let num = Num::from(Number::from(id));
                let constant = Constant::Number(num);

                let stream_atom = Atom::from("stream");
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(Pi(stream_atom, 1)));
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
        let pi = Pi(Atom::from("get_single_char"), 2);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
        // loop {
        //     match stream {
        //         Stream::BoxedStream(boxed_stream) => {
        //             stream = &mut boxed_stream.stream
        //         }
        //         _ => break,
        //     }
        // }
        let c = match stream.inner {
            RawStream::Stdin => {
                use prolog::stream;

                let stdin = stream::stdin();
                let mut handle = stdin.lock();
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
                                #[cfg(all(
                                    not(target_arch = "wasm32"),
                                    feature = "interrupt"
                                ))]
                                {
                                    return Err(self.interruption_error(pi));
                                }
                                #[cfg(any(
                                    target_arch = "wasm32",
                                    not(feature = "interrupt")
                                ))]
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
                            handle.next_char()
                        }
                    } else {
                        handle.next_char()
                        // drop(handle);
                        // stream.next_char()
                    }
                }
                // FIXME: Alternative?
                #[cfg(any(target_arch = "wasm32", target_os = "android"))]
                {
                    handle.next_char()
                }
            }
            _ => stream.next_char(),
        };
        // */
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
        let pi = Pi(Atom::from("get_char"), 2);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
                        self.heap.push(Cell::Fn(Pi(err_atom, 1)));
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
                        // FIXME: Handle the `Err`or.
                        let _ = stream.reset();
                    }
                },
            }
            match stream.next_char() {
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
        let pi = Pi(Atom::from("get_byte"), 2);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
                    let num = Num::from(Number::from(-1));
                    let constant = Constant::Number(num);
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
                        self.heap.push(Cell::Fn(Pi(err_atom, 1)));
                        self.h += 2;
                        // SetValue
                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        return Err(Cell::Str(h + 1));
                    }
                    EofAction::EofCode => {
                        let num = Num::from(Number::from(-1));
                        let constant = Constant::Number(num);
                        self.registers[2] = Cell::Con(constant);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                        break;
                    }
                    EofAction::Reset => {
                        // FIXME: Handle the `Err`or.
                        let _ = stream.reset();
                    }
                },
            }
            match stream.next_byte() {
                Some(Ok(b)) => {
                    stream.update_end_of_stream();
                    let b: usize = b.try_into().unwrap();
                    let num = Num::from(Number::from(b));
                    let constant = Constant::Number(num);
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
        let pi = Pi(Atom::from("$read_term_from_stream"), 5);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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

        let _term;
        loop {
            match stream.end_of_stream() {
                EndOfStream::Not => {
                    _term =
                        prolog::read_term(stream, &self.ops, self.flags.parser);
                    stream.update_end_of_stream();
                }
                EndOfStream::At => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    let constant = Constant::Atom(Atom::from("end_of_file"));
                    _term = Ok(Term::Atomic(constant))
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let operation = Constant::Atom(Atom::from("input"));
                        let ty =
                            Constant::Atom(Atom::from("past_end_of_stream"));
                        let err =
                            self.permission_error(operation, ty, term, pi);
                        return Err(err);
                    }
                    EofAction::EofCode => {
                        let constant =
                            Constant::Atom(Atom::from("end_of_file"));
                        _term = Ok(Term::Atomic(constant))
                    }
                    EofAction::Reset => {
                        // FIXME: Handle the `Err`or.
                        let _ = stream.reset();
                        continue;
                    }
                },
            }
            break;
        }

        let term = match _term {
            Ok(term) => term,
            Err(prolog::Error::Lexer(lexer::Error::UnexpectedEof)) => {
                // Term::Atomic(Constant::Atom(Atom::from("end_of_file")))
                use std::iter;

                // let iter = iter::repeat("[]")
                //     .take(3)
                //     .chain(iter::once("end_of_file"))
                //     .map(Atom::from)
                //     .map(Constant::Atom)
                //     .map(Cell::Con)
                //     .enumerate();
                let iter = iter::once("end_of_file")
                    .chain(iter::repeat("[]"))
                    .take(4)
                    .map(Atom::from)
                    .map(Constant::Atom)
                    .map(Cell::Con)
                    .enumerate();
                for (i, cell) in iter {
                    self.registers[5] = cell;
                    self.unify(Addr::Reg(i + 1), Addr::Reg(5));
                    if self.fail {
                        break;
                    }
                }
                return Ok(());
            }
            Err(e) => {
                let err_atom = Atom::from("error");
                let constant = Constant::Atom(Atom::from(e.to_string()));
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(Pi(err_atom, 1)));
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
        let pi = Cell::Fn(Pi(Atom::from("="), 2));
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
        // let pi = Cell::Fn(Pi(Atom::from("="), 2));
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
        let pi = Pi(Atom::from("$put_char"), 2);
        let existence_err =
            |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
        let pi = Pi(Atom::from("$flush_stream"), 2);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
        let a1 = self.deref(Addr::Reg(1));
        let cell = self.store(a1).clone();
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
        let pi = Pi(Atom::from("$write_atomic"), 2);
        let existence_err = |m: &mut Machine, cell: Cell, pi: Pi| -> Cell {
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
            // stream.write_all(s.as_bytes()).unwrap();
            Cell::Con(Constant::Number(n)) => write!(stream, "{}", n).unwrap(),
            // cell => panic!("{:?} {:?}", cell, self.heap),
            _ => unreachable!(),
        }
        Ok(())
    }
}
