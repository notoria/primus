#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use crossterm::terminal;
use prolog::ops::{Priority, Specifier};
use prolog::stream::{self, EndOfStream, EofAction};
use prolog::{self, Atom, Constant, Num, Number, Stream, Term};

use crate::machine::{Addr, Cell, Machine, Pi};

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{self, Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Mode {
    Read,
    Write,
}

impl Machine {
    pub(super) fn stream_get(
        &mut self,
        a: Addr,
        mode: Option<Mode>,
        ty: Option<stream::Type>,
        alias: bool,
        pi: Pi,
    ) -> Result<(Stream, usize), Cell> {
        // Order of check:
        // Instantiation error.
        // Domain error.
        // Existence error.
        // Permission error.
        let domain_err = |m: &mut Machine, culprit, pi| -> Cell {
            let domain = if alias {
                Constant::Atom(Atom::from("stream_or_alias"))
            } else {
                Constant::Atom(Atom::from("stream"))
            };
            m.domain_error(domain, culprit, pi)
        };
        let (term, stream_id) = match *self.store(a) {
            Cell::Ref(_) => return Err(self.instantiation_error(pi)),
            ref cell @ Cell::Con(Constant::Atom(ref atom)) if alias => {
                let stream_id = self.alias_stream.get(&**atom).cloned();
                (cell.clone(), stream_id)
            }
            ref cell @ Cell::Con(_) => {
                let cell = cell.clone();
                return Err(domain_err(self, cell, pi));
            }
            Cell::Lis(a) => return Err(domain_err(self, Cell::Lis(a), pi)),
            Cell::Str(a) => {
                match &self.heap[a] {
                    Cell::Fn(pi)
                        if (&**pi.name(), pi.arity()) == ("stream", 1) => {}
                    Cell::Fn(_) => {
                        return Err(domain_err(self, Cell::Str(a), pi))
                    }
                    _ => unreachable!(),
                }
                let addr = self.deref(Addr::Heap(a + 1));
                match self.store(addr) {
                    Cell::Con(Constant::Number(n)) => match &**n {
                        Number::Int(n) => match n.to_usize() {
                            Some(n) => (Cell::Str(a), Some(n)),
                            None => {
                                return Err(domain_err(self, Cell::Str(a), pi))
                            }
                        },
                        _ => return Err(domain_err(self, Cell::Str(a), pi)),
                    },
                    _ => return Err(domain_err(self, Cell::Str(a), pi)),
                }
            }
            Cell::Fn(_) => unreachable!(),
        };
        let existence_err = |m: &mut Machine, culprit, pi| -> Cell {
            let category = Constant::Atom(Atom::from("stream"));
            m.existence_error(category, culprit, pi)
        };
        let (stream, id) = match stream_id {
            Some(id) => match self.streams.get_mut(&id) {
                Some(stream) => (stream.clone(), id),
                None => return Err(existence_err(self, term, pi)),
            },
            None => return Err(existence_err(self, term, pi)),
        };
        if let Some(mode) = mode {
            let permission_err =
                |m: &mut Machine, operation, culprit, pi| -> Cell {
                    let ty = Constant::Atom(Atom::from("stream"));
                    m.permission_error(operation, ty, culprit, pi)
                };
            match mode {
                Mode::Read if !stream.is_read() => {
                    let operation = Constant::Atom(Atom::from("input"));
                    return Err(permission_err(self, operation, term, pi));
                }
                Mode::Write if !stream.is_write() => {
                    let operation = Constant::Atom(Atom::from("output"));
                    return Err(permission_err(self, operation, term, pi));
                }
                _ => (),
            }
        }
        // This shouldn't loop.
        while let Some(ty) = ty {
            let operation = match mode {
                Some(Mode::Read) => Constant::Atom(Atom::from("input")),
                Some(Mode::Write) => Constant::Atom(Atom::from("output")),
                None => break,
            };
            let permission_err = |m: &mut Machine, ty, culprit, pi| -> Cell {
                m.permission_error(operation, ty, culprit, pi)
            };
            match ty {
                stream::Type::Binary if stream.ty() != ty => {
                    let ty = Constant::Atom(Atom::from("text_stream"));
                    return Err(permission_err(self, ty, term, pi));
                }
                stream::Type::Text if stream.ty() != ty => {
                    let ty = Constant::Atom(Atom::from("binary_stream"));
                    return Err(permission_err(self, ty, term, pi));
                }
                _ => (),
            }
            break;
        }

        Ok((stream, id))
    }

    pub(super) fn stream_file_name(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (stream, _) = {
            let mode = None;
            let ty = None;
            let alias = false;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        match stream.name() {
            Some(name) => {
                let mut list = Cell::Con(Constant::Atom(Atom::from("[]")));
                for c in name.chars().rev() {
                    let h = self.h;
                    let cell =
                        Cell::Con(Constant::Atom(Atom::from(String::from(c))));
                    self.heap.push(cell);
                    self.heap.push(list);
                    self.h += 2;
                    list = Cell::Lis(h);
                }
                self.registers[2] = list;
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
            None => self.fail = true,
        }

        Ok(())
    }

    pub(super) fn stream_modes(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (stream, _) = {
            let mode = None;
            let ty = None;
            let alias = false;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let test_modes: &[(for<'r> fn(&'r _) -> _, _)] = &[
            (Stream::is_read, "read"),
            (Stream::is_truncate, "write"),
            (Stream::is_append, "append"),
        ];
        let emptylist = Constant::Atom(Atom::from("[]"));
        let mut list = Cell::Con(emptylist);
        for (test, mode) in test_modes.iter().rev() {
            if test(&stream) {
                let h = self.h;
                self.heap.push(Cell::Con(Constant::Atom(Atom::from(*mode))));
                self.heap.push(list);
                self.h += 2;
                list = Cell::Lis(h);
            }
        }

        self.registers[2] = list;
        self.unify(Addr::Reg(1), Addr::Reg(2));

        Ok(())
    }

    pub(super) fn stream_alias(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        match self.store(a1) {
            Cell::Ref(_) => {
                let (_, id) = {
                    let mode = None;
                    let ty = None;
                    let alias = false;
                    self.stream_get(a0, mode, ty, alias, pi)?
                };
                match self.alias_stream.iter().find(|(_, _id)| **_id == id) {
                    Some((alias, _)) => {
                        let constant =
                            Constant::Atom(Atom::from(alias.as_str()));
                        self.registers[2] = Cell::Con(constant);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                    }
                    None => self.fail = true,
                }
            }
            Cell::Con(Constant::Atom(s)) => {
                match self.alias_stream.get(&**s).cloned() {
                    Some(id) => {
                        let num = Num::from(Number::from(id));
                        let constant = Constant::Number(num);

                        let stream_atom = Atom::from("stream");
                        let h = self.h;
                        let cell = Cell::Str(h + 1);
                        self.heap.push(cell.clone());
                        self.heap.push(Cell::Fn(Pi::from((stream_atom, 1))));
                        self.h += 2;

                        self.heap.push(Cell::Con(constant));
                        self.h += 1;

                        self.registers[2] = cell;
                        self.unify(Addr::Reg(0), Addr::Reg(2));
                    }
                    None => self.fail = true,
                }
            }
            _ => unreachable!(),
        }

        Ok(())
    }

    pub(super) fn stream_eos(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let (mut stream, _) = {
            let mode = None;
            let ty = None;
            let alias = false;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let update = match self.store(a1) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        match (stream.kind(), stream.end_of_stream()) {
            (_, EndOfStream::At | EndOfStream::Past) => (),
            (stream::Kind::Stdin, EndOfStream::Not) => {
                if update {
                    let eof = match stream.ty() {
                        stream::Type::Binary => stream.peek_byte().is_none(),
                        stream::Type::Text => stream.peek_char().is_none(),
                    };
                    if eof {
                        stream.set_end_of_stream(EndOfStream::At);
                    }
                } else {
                    stream.update_end_of_stream()
                }
            }
            (_, EndOfStream::Not) => stream.update_end_of_stream(),
        }
        let s = match stream.end_of_stream() {
            EndOfStream::Not => "not",
            EndOfStream::At => "at",
            EndOfStream::Past => "past",
        };
        self.registers[3] = Cell::Con(Constant::Atom(Atom::from(s)));
        self.unify(Addr::Reg(2), Addr::Reg(3));

        Ok(())
    }

    pub(super) fn stream_eof_action(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (stream, _) = {
            let mode = None;
            let ty = None;
            let alias = false;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let s = match stream.eof_action() {
            EofAction::Error => "error",
            EofAction::EofCode => "eof_code",
            EofAction::Reset => "reset",
        };
        self.registers[2] = Cell::Con(Constant::Atom(Atom::from(s)));
        self.unify(Addr::Reg(1), Addr::Reg(2));

        Ok(())
    }

    pub(super) fn stream_reposition(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (stream, _) = {
            let mode = None;
            let ty = None;
            let alias = false;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let s = if stream.reposition() { "true" } else { "false" };
        self.registers[2] = Cell::Con(Constant::Atom(Atom::from(s)));
        self.unify(Addr::Reg(1), Addr::Reg(2));

        Ok(())
    }

    pub(super) fn stream_type(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("stream_property"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (stream, _) = {
            let mode = None;
            let ty = None;
            let alias = false;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let s = match stream.ty() {
            stream::Type::Binary => "binary",
            stream::Type::Text => "text",
        };
        self.registers[2] = Cell::Con(Constant::Atom(Atom::from(s)));
        self.unify(Addr::Reg(1), Addr::Reg(2));

        Ok(())
    }

    pub(super) fn open_stream_from_chars(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("open_stream_from_chars"), 4));
        let a0 = self.deref(Addr::Reg(0)); // Chars.
        let a1 = self.deref(Addr::Reg(1)); // Mode.
        let a2 = self.deref(Addr::Reg(2)); // Type.
        let a3 = self.deref(Addr::Reg(3)); // Reposition.
        let a4 = self.deref(Addr::Reg(4)); // EOF Action.
        let a5 = self.deref(Addr::Reg(5)); // Alias.
        let chars = {
            let mut chars = String::new();
            let mut a = a0;
            loop {
                match *self.store(a) {
                    Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                    Cell::Lis(v) => {
                        let addr = self.deref(Addr::Heap(v));
                        match self.store(addr) {
                            Cell::Con(Constant::Atom(s))
                                if s.chars().count() == 1 =>
                            {
                                chars.push_str(s)
                            }
                            _ => unreachable!(),
                        }
                        a = self.deref(Addr::Heap(v + 1))
                    }
                    _ => unreachable!(),
                }
            }
            chars
        };
        let (mut read, mut truncate, mut append) = (false, false, false);
        {
            let mut a = a1;
            loop {
                match *self.store(a) {
                    Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                    Cell::Lis(v) => {
                        let addr = self.deref(Addr::Heap(v));
                        match self.store(addr) {
                            Cell::Con(Constant::Atom(s)) => match &**s {
                                "read" => read = true,
                                "truncate" => truncate = true,
                                "append" => append = true,
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        }
                        a = self.deref(Addr::Heap(v + 1))
                    }
                    _ => unreachable!(),
                }
            }
        }
        assert!(
            read || truncate || append,
            "Attempt to create a stream without a mode"
        );
        let ty = match self.store(a2) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "text" => stream::Type::Text,
                "binary" => stream::Type::Binary,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let reposition = match self.store(a3) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let eof_action = match self.store(a4) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "error" => EofAction::Error,
                "eof_code" => EofAction::EofCode,
                "reset" => EofAction::Reset,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let alias = match self.store(a5) {
            Cell::Ref(_) => None,
            Cell::Con(Constant::Atom(s)) => Some(Atom::clone(s)),
            _ => unreachable!(),
        };
        let permission_err = |m: &mut Machine, culprit| -> Cell {
            let operation = Constant::Atom(Atom::from("open"));
            let ty = Constant::Atom(Atom::from("source_sink"));
            let pi = pi.clone();
            m.permission_error(operation, ty, culprit, pi)
        };
        match alias {
            Some(alias) if self.alias_stream.contains_key(&*alias) => {
                let h = self.h;
                let cell = Cell::Str(h + 1);
                self.heap.push(cell.clone());
                self.heap.push(Cell::Fn(Pi::from((Atom::from("alias"), 1))));
                self.h += 2;
                let alias = self.store(a5).clone();
                self.heap.push(alias);
                self.h += 1;
                return Err(permission_err(self, cell));
            }
            _ => (),
        }
        let stream = Stream::options()
            .read(read)
            .truncate(truncate)
            .append(append)
            .ty(ty)
            .reposition(reposition)
            .eof_action(eof_action)
            .open_with_bytes(chars);
        let mut id = 0;
        while id < usize::MAX {
            if self.streams.get(&id).is_none() {
                self.streams.insert(id, stream);
                break;
            }
            id += 1;
        }
        assert!(id < usize::MAX);
        if let Some(alias) = alias {
            self.alias_stream.insert(String::from(&*alias), id);
        }
        let num = Num::from(Number::from(id));
        let constant = Constant::Number(num);

        let stream_atom = Atom::from("stream");
        let h = self.h;
        self.heap.push(Cell::Str(h + 1));
        self.heap.push(Cell::Fn(Pi::from((stream_atom, 1))));
        self.h += 2;

        self.heap.push(Cell::Con(constant));
        self.h += 1;

        self.registers[7] = Cell::Str(h + 1);
        self.unify(Addr::Reg(6), Addr::Reg(7));

        Ok(())
    }

    pub(super) fn open_stream_from_file(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("open_stream_from_file"), 4));
        let a0 = self.deref(Addr::Reg(0)); // Path.
        let a1 = self.deref(Addr::Reg(1)); // Mode.
        let a2 = self.deref(Addr::Reg(2)); // Type.
        let a3 = self.deref(Addr::Reg(3)); // Reposition.
        let a4 = self.deref(Addr::Reg(4)); // EOF Action.
        let a5 = self.deref(Addr::Reg(5)); // Alias.
        let path = {
            let mut s = String::new();
            let mut a = a0;
            loop {
                match *self.store(a) {
                    Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                    Cell::Lis(v) => {
                        let addr = self.deref(Addr::Heap(v));
                        match self.store(addr) {
                            Cell::Con(Constant::Atom(s0))
                                if s0.chars().count() == 1 =>
                            {
                                s.push_str(s0)
                            }
                            _ => unreachable!(),
                        }
                        a = self.deref(Addr::Heap(v + 1))
                    }
                    _ => unreachable!(),
                }
            }
            s
        };
        let (mut read, mut truncate, mut append) = (false, false, false);
        {
            let mut a = a1;
            loop {
                match *self.store(a) {
                    Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                    Cell::Lis(v) => {
                        let addr = self.deref(Addr::Heap(v));
                        match self.store(addr) {
                            Cell::Con(Constant::Atom(s)) => match &**s {
                                "read" => read = true,
                                "truncate" => truncate = true,
                                "append" => append = true,
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        }
                        a = self.deref(Addr::Heap(v + 1))
                    }
                    _ => unreachable!(),
                }
            }
        }
        assert!(
            read || truncate || append,
            "Attempt to create a stream without a mode"
        );
        let ty = match self.store(a2) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "text" => stream::Type::Text,
                "binary" => stream::Type::Binary,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let reposition = match self.store(a3) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let eof_action = match self.store(a4) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "error" => EofAction::Error,
                "eof_code" => EofAction::EofCode,
                "reset" => EofAction::Reset,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let alias = match self.store(a5) {
            Cell::Ref(_) => None,
            Cell::Con(Constant::Atom(s)) => Some(Atom::clone(s)),
            _ => unreachable!(),
        };
        let permission_err = |m: &mut Machine, culprit| -> Cell {
            let operation = Constant::Atom(Atom::from("open"));
            let ty = Constant::Atom(Atom::from("source_sink"));
            let pi = pi.clone();
            m.permission_error(operation, ty, culprit, pi)
        };
        match alias {
            Some(alias) if self.alias_stream.contains_key(&*alias) => {
                let h = self.h;
                let cell = Cell::Str(h + 1);
                self.heap.push(cell.clone());
                self.heap.push(Cell::Fn(Pi::from((Atom::from("alias"), 1))));
                self.h += 2;
                let alias = self.store(a5).clone();
                self.heap.push(alias);
                self.h += 1;
                return Err(permission_err(self, cell));
            }
            _ => (),
        }
        match Stream::options()
            .read(read)
            .truncate(truncate)
            .append(append)
            .ty(ty)
            .reposition(reposition)
            .eof_action(eof_action)
            .open_file(&*path)
        {
            Ok(stream) => {
                let mut id = 0;
                while id < usize::MAX {
                    if self.streams.get(&id).is_none() {
                        self.streams.insert(id, stream);
                        break;
                    }
                    id += 1;
                }
                assert!(id < usize::MAX);
                if let Some(alias) = alias {
                    self.alias_stream.insert(String::from(&*alias), id);
                }
                let num = Num::from(Number::from(id));
                let constant = Constant::Number(num);

                let stream_atom = Atom::from("stream");
                let h = self.h;
                self.heap.push(Cell::Str(h + 1));
                self.heap.push(Cell::Fn(Pi::from((stream_atom, 1))));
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
                let path = self.store(a0).clone();
                Err(permission_err(self, path))
            }
            Err(e) if e.kind() == io::ErrorKind::Other => {
                panic!("Other: {:?}", e)
            }
            Err(e) => panic!("Unknown error: {:?}, {:?}", e, e.to_string()),
        }
    }

    pub(super) fn close_stream(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("close_stream"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let (mut stream, stream_id) = {
            let mode = None;
            let ty = None;
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        let force = match self.store(a1) {
            Cell::Con(Constant::Atom(s)) => match &**s {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        match stream.close() {
            Err(e) if !force => {
                eprintln!("{:?} error: {:?}", pi, e);
                // TODO: Finish this by emitting an error.
                Ok(())
            }
            _ => {
                // stdin, stdout, stderr cannot be removed.
                if stream_id > 2 {
                    let _ = self.streams.remove(&stream_id);
                }
                for (alias, id) in
                    [("user_input", 0), ("user_output", 1), ("user_error", 2)]
                {
                    match self.alias_stream.get_mut(alias) {
                        Some(_id) if *_id == stream_id => *_id = id,
                        _ => (),
                    }
                }
                let aliases: Vec<_> = self
                    .alias_stream
                    .iter()
                    .filter(|&(_, &id)| id == stream_id)
                    .map(|(alias, _)| alias.clone())
                    .collect();
                for alias in aliases {
                    let _ = self.alias_stream.remove(&alias);
                }

                Ok(())
            }
        }
    }

    pub(super) fn peek_byte(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("peek_byte"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Binary);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        let eos = stream.end_of_stream();
        let pos = stream.position();
        match eos {
            EndOfStream::Not => (),
            EndOfStream::At => {
                let num = Num::from(Number::from(-1));
                let constant = Constant::Number(num);
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return Ok(());
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let operation = Constant::Atom(Atom::from("input"));
                    let ty = Constant::Atom(Atom::from("past_end_of_stream"));
                    let term = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, term, pi));
                }
                EofAction::EofCode => {
                    let num = Num::from(Number::from(-1));
                    let constant = Constant::Number(num);
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    return Ok(());
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.set_position(0);
                }
            },
        }
        match stream.peek_byte() {
            Some(Ok(b)) => {
                let b: usize = b.try_into().unwrap();
                let num = Num::from(Number::from(b));
                let constant = Constant::Number(num);
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
            Some(Err(e)) => panic!("peek_byte: {:?}", e),
            None => {
                // match (eos, stream.kind()) {
                //     (EndOfStream::Not, stream::Kind::Stdin) => {
                //         stream.set_end_of_stream(EndOfStream::At);
                //     }
                //     _ => (),
                // }
                let num = Num::from(Number::from(-1));
                let constant = Constant::Number(num);
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
        }
        match (eos, pos) {
            (EndOfStream::Past, Some(pos)) => {
                // FIXME: Handle the `Err`or.
                let _ = stream.set_position(pos);
            }
            _ => (),
        }

        Ok(())
    }

    pub(super) fn peek_char(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("peek_char"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        let eos = stream.end_of_stream();
        let pos = stream.position();
        match eos {
            EndOfStream::Not => (),
            EndOfStream::At => {
                let constant = Constant::Atom(Atom::from("end_of_file"));
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return Ok(());
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let operation = Constant::Atom(Atom::from("input"));
                    let ty = Constant::Atom(Atom::from("past_end_of_stream"));
                    let term = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, term, pi));
                }
                EofAction::EofCode => {
                    let constant = Constant::Atom(Atom::from("end_of_file"));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    return Ok(());
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.set_position(0);
                }
            },
        }
        match stream.peek_char() {
            Some(Ok(c)) => {
                let constant = Constant::Atom(Atom::from(String::from(c)));
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
            Some(Err(e)) => panic!("peek_char: {:?}", e),
            None => {
                // match (eos, stream.kind()) {
                //     (EndOfStream::Not, stream::Kind::Stdin) => {
                //         stream.set_end_of_stream(EndOfStream::At);
                //     }
                //     _ => (),
                // }
                let constant = Constant::Atom(Atom::from("end_of_file"));
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
        }
        match (eos, pos) {
            (EndOfStream::Past, Some(pos)) => {
                // FIXME: Handle the `Err`or.
                let _ = stream.set_position(pos);
            }
            _ => (),
        }

        Ok(())
    }

    pub(super) fn get_byte(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("get_byte"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Binary);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        match stream.end_of_stream() {
            EndOfStream::Not => (),
            EndOfStream::At => {
                let _ = stream.next_byte();
                stream.set_end_of_stream(EndOfStream::Past);
                let num = Num::from(Number::from(-1));
                let constant = Constant::Number(num);
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
                return Ok(());
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let operation = Constant::Atom(Atom::from("input"));
                    let ty = Constant::Atom(Atom::from("past_end_of_stream"));
                    let term = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, term, pi));
                }
                EofAction::EofCode => {
                    let num = Num::from(Number::from(-1));
                    let constant = Constant::Number(num);
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    return Ok(());
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.reset();
                }
            },
        }
        let b = stream.next_byte();
        match b {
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
                let num = Num::from(Number::from(-1));
                let constant = Constant::Number(num);
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
        }

        Ok(())
    }

    pub(super) fn get_bytes(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("$get_bytes"), 4));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let a2 = self.deref(Addr::Reg(2)); // Cs0
        let a3 = self.deref(Addr::Reg(3)); // Cs
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Binary);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        let max = match self.store(a1) {
            Cell::Ref(_) => None,
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => {
                    let _ = n.signum().to_usize().unwrap();
                    n.to_usize()
                }
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        if let Some(0) = max {
            self.unify(a2, a3);
            return Ok(());
        }
        match stream.end_of_stream() {
            EndOfStream::Not => (),
            EndOfStream::At => {
                let _ = stream.next_byte();
                stream.set_end_of_stream(EndOfStream::Past);
                self.unify(a2, a3);
                return Ok(());
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let operation = Constant::Atom(Atom::from("input"));
                    let ty = Constant::Atom(Atom::from("past_end_of_stream"));
                    let term = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, term, pi));
                }
                EofAction::EofCode => {
                    self.unify(a2, a3);
                    return Ok(());
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.reset();
                }
            },
        }
        let mut bytes = Vec::new();
        if let Some(max) = max {
            let mut len = 0;
            while len < max {
                match stream.next_byte() {
                    Some(Ok(b)) => bytes.push(b),
                    Some(Err(e)) => panic!("get_bytes: {:?}", e),
                    None => {
                        stream.set_end_of_stream(EndOfStream::Past);
                        break;
                    }
                }
                len += 1;
            }
            // let len = (&mut stream).take(max as _).read_to_end(&mut bytes).unwrap();
            if len >= max {
                stream.update_end_of_stream();
            }
            // else {
            //     stream.set_end_of_stream(EndOfStream::Past);
            // }
        } else {
            stream.read_to_end(&mut bytes).unwrap();
            stream.set_end_of_stream(EndOfStream::Past);
            /*
            loop {
                match stream.next_byte() {
                    Some(Ok(b)) => bytes.push(b),
                    Some(Err(e)) => panic!("get_bytes: {:?}", e),
                    None => {
                        stream.set_end_of_stream(EndOfStream::Past);
                        break;
                    }
                }
            }
            // */
        }
        let mut list = match self.store(a3) {
            Cell::Ref(Addr::Stack(_)) if !bytes.is_empty() => {
                let h = self.h;
                let a = Addr::Heap(h);
                let cell = Cell::Ref(a);
                self.heap.push(cell.clone());
                self.h += 1;
                self.bind(a3, a);
                cell
            }
            Cell::Fn(_) => unreachable!(),
            cell => cell.clone(),
        };
        for b in bytes.into_iter().rev() {
            let h = self.h;
            let num = Num::from(Number::from(b));
            let constant = Constant::Number(num);
            self.heap.push(Cell::Con(constant));
            self.heap.push(list);
            self.h += 2;

            list = Cell::Lis(h);
        }

        self.registers[4] = list;
        self.unify(a2, Addr::Reg(4));

        Ok(())
    }

    pub(super) fn get_char(&mut self) -> Result<(), Cell> {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        use std::io::IsTerminal;

        let pi = Pi::from((Atom::from("get_char"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        // Loop because of `Stdin` and TTY.
        loop {
            match stream.end_of_stream() {
                EndOfStream::Not => break,
                EndOfStream::At => {
                    let _ = stream.next_char();
                    stream.set_end_of_stream(EndOfStream::Past);
                    let constant = Constant::Atom(Atom::from("end_of_file"));
                    self.registers[2] = Cell::Con(constant);
                    self.unify(Addr::Reg(1), Addr::Reg(2));
                    return Ok(());
                }
                EndOfStream::Past => match stream.eof_action() {
                    EofAction::Error => {
                        let operation = Constant::Atom(Atom::from("input"));
                        let ty =
                            Constant::Atom(Atom::from("past_end_of_stream"));
                        let term = self.store(a0).clone();
                        return Err(
                            self.permission_error(operation, ty, term, pi)
                        );
                    }
                    EofAction::EofCode => {
                        let constant =
                            Constant::Atom(Atom::from("end_of_file"));
                        self.registers[2] = Cell::Con(constant);
                        self.unify(Addr::Reg(1), Addr::Reg(2));
                        return Ok(());
                    }
                    EofAction::Reset => {
                        // FIXME: Handle the `Err`or.
                        let _ = stream.reset();
                    }
                },
            }
        }
        let c = match stream.kind() {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            stream::Kind::Stdin => {
                let raw = &mut *stream.borrow_raw_mut();
                let inner = match raw {
                    stream::raw::Stream::Stdin { inner, .. } => inner,
                    _ => unreachable!(),
                };
                if inner.buffer().is_empty() && inner.get_ref().is_terminal() {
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
                        match key {
                            KeyEvent {
                                code: KeyCode::Char('c'),
                                modifiers: KeyModifiers::CONTROL,
                                ..
                            } => {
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
                                Some(Ok('c')) // Ignore.
                            }
                            KeyEvent {
                                code: KeyCode::Char('d'),
                                modifiers: KeyModifiers::CONTROL,
                                ..
                            } => None,
                            KeyEvent { code, .. } => match code {
                                KeyCode::Enter => Some(Ok('\n')),
                                KeyCode::Tab => Some(Ok('\t')),
                                KeyCode::Char(c) => Some(Ok(c)),
                                _ => unreachable!(),
                            },
                        }
                    } else {
                        eprintln!("failed to enable raw mode");
                        inner.next_char()
                    }
                } else {
                    inner.next_char()
                }
            }
            _ => stream.next_char(),
        };
        match c {
            Some(Ok(c)) => {
                stream.update_end_of_stream();
                let constant = Constant::Atom(Atom::from(String::from(c)));
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
            // TODO: Handle the error.
            Some(Err(e)) => panic!("{:?}", e),
            None => {
                stream.set_end_of_stream(EndOfStream::Past);
                let constant = Constant::Atom(Atom::from("end_of_file"));
                self.registers[2] = Cell::Con(constant);
                self.unify(Addr::Reg(1), Addr::Reg(2));
            }
        }

        Ok(())
    }

    pub(super) fn get_chars(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("$get_chars"), 4));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let a2 = self.deref(Addr::Reg(2)); // Cs0
        let a3 = self.deref(Addr::Reg(3)); // Cs
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        let max = match self.store(a1) {
            Cell::Ref(_) => None,
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => {
                    let _ = n.signum().to_usize().unwrap();
                    n.to_usize()
                }
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        if let Some(0) = max {
            self.unify(a2, a3);
            return Ok(());
        }
        match stream.end_of_stream() {
            EndOfStream::Not => (),
            EndOfStream::At => {
                let _ = stream.next_char();
                stream.set_end_of_stream(EndOfStream::Past);
                self.unify(a2, a3);
                return Ok(());
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let operation = Constant::Atom(Atom::from("input"));
                    let ty = Constant::Atom(Atom::from("past_end_of_stream"));
                    let term = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, term, pi));
                }
                EofAction::EofCode => {
                    self.unify(a2, a3);
                    return Ok(());
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.reset();
                }
            },
        }
        let mut string = String::new();
        if let Some(max) = max {
            let mut len = 0;
            while len < max {
                match stream.next_char() {
                    Some(Ok(c)) => string.push(c),
                    Some(Err(e)) => panic!("get_chars: {:?}", e),
                    None => {
                        stream.set_end_of_stream(EndOfStream::Past);
                        break;
                    }
                }
                len += 1;
            }
            if len >= max {
                stream.update_end_of_stream();
            }
        } else {
            stream.read_to_string(&mut string).unwrap();
            stream.set_end_of_stream(EndOfStream::Past);
            /*
            loop {
                match stream.next_char() {
                    Some(Ok(c)) => s.push(c),
                    Some(Err(e)) => panic!("get_chars: {:?}", e),
                    None => {
                        stream.set_end_of_stream(EndOfStream::Past);
                        break;
                    }
                }
            }
            // */
        }
        let mut list = match self.store(a3) {
            Cell::Ref(Addr::Stack(_)) if !string.is_empty() => {
                let h = self.h;
                let a = Addr::Heap(h);
                let cell = Cell::Ref(a);
                self.heap.push(cell.clone());
                self.h += 1;
                self.bind(a3, a);
                cell
            }
            Cell::Fn(_) => unreachable!(),
            cell => cell.clone(),
        };
        for c in string.chars().rev() {
            let h = self.h;
            let constant = Constant::Atom(Atom::from(String::from(c)));
            self.heap.push(Cell::Con(constant));
            self.heap.push(list);
            self.h += 2;

            list = Cell::Lis(h);
        }

        self.registers[4] = list;
        self.unify(a2, Addr::Reg(4));

        Ok(())
    }

    pub(super) fn read_from_stream(&mut self) -> Result<(), Cell> {
        use prolog::lexer;

        let pi = Pi::from((Atom::from("$read_from_stream"), 5));
        let a0 = self.deref(Addr::Reg(0));
        let (mut stream, _) = {
            let mode = Some(Mode::Read);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi.clone())?
        };
        let term_eos = match stream.end_of_stream() {
            EndOfStream::Not => None,
            EndOfStream::At => {
                let _ = stream.next_char();
                let constant = Constant::Atom(Atom::from("end_of_file"));
                Some((Term::Atomic(constant), EndOfStream::Past))
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let operation = Constant::Atom(Atom::from("input"));
                    let ty = Constant::Atom(Atom::from("past_end_of_stream"));
                    let term = self.store(a0).clone();
                    return Err(self.permission_error(operation, ty, term, pi));
                }
                EofAction::EofCode => {
                    let constant = Constant::Atom(Atom::from("end_of_file"));
                    Some((Term::Atomic(constant), EndOfStream::Past))
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.reset();
                    None
                }
            },
        };
        let term_eos = match term_eos {
            Some((term, eos)) => (Ok(term), Some(eos)),
            None => {
                let term = prolog::read_term(
                    &mut stream,
                    &self.ops,
                    self.flags.double_quotes,
                );
                (term, None)
            }
        };
        let term = match term_eos {
            (Ok(term), Some(eos)) => {
                stream.set_end_of_stream(eos);
                term
            }
            (Ok(term), None) => {
                stream.update_end_of_stream();
                term
            }
            (Err(prolog::Error::Lexer(lexer::Error::UnexpectedEof)), _) => {
                stream.set_end_of_stream(EndOfStream::Past);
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
            (Err(e), _) => {
                let constant = Constant::Atom(Atom::from(e.to_string()));
                return Err(self.syntax_error(constant, pi));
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

        let mut cells = Vec::with_capacity(vns.len());
        let pi = Cell::Fn(Pi::from((Atom::from("="), 2)));
        for v in vs.iter().rev() {
            let (atom, v) = match vns.iter().find(|(_, v0)| *v0 == v) {
                Some((name, v)) => (Atom::from(&**name), v),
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

            cells.push(cell);
        }

        let mut list = Cell::Con(emptylist.clone());
        for cell in cells {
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

        let mut cells = Vec::with_capacity(singletons.len());
        // let pi = Cell::Fn(Pi::from((Atom::from("="), 2)));
        for v in vs.iter().rev() {
            let (atom, v) = match singletons.iter().find(|(_, v0)| *v0 == v) {
                Some((name, v)) => (Atom::from(&***name), (*v).clone()),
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

            cells.push(cell);
        }

        let mut list = Cell::Con(emptylist);
        for cell in cells {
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

    pub(super) fn put_byte(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("put_byte"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let byte = match self.store(a1) {
            Cell::Con(Constant::Number(n)) => match &**n {
                Number::Int(n) => n.to_u8().unwrap(),
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = Some(stream::Type::Binary);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        // TODO: Handle error.
        let _ = stream.write_all(&[byte]);
        if stream.end_of_stream() != EndOfStream::At {
            stream.update_end_of_stream();
        }

        Ok(())
    }

    pub(super) fn put_bytes(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("$put_bytes"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = Some(stream::Type::Binary);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let bytes = {
            let mut bytes = Vec::new();
            let mut a = a1;
            loop {
                match *self.store(a) {
                    Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                    Cell::Lis(v) => {
                        let addr = self.deref(Addr::Heap(v));
                        match self.store(addr) {
                            Cell::Con(Constant::Number(n)) => match &**n {
                                Number::Int(n) => {
                                    bytes.push(n.to_u8().unwrap())
                                }
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        }
                        a = self.deref(Addr::Heap(v + 1))
                    }
                    _ => unreachable!(),
                }
            }
            bytes
        };
        // TODO: Handle error.
        let _ = stream.write_all(&bytes[..]);
        if stream.end_of_stream() != EndOfStream::At {
            stream.update_end_of_stream();
        }

        Ok(())
    }

    pub(super) fn put_char(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("put_char"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let atom = match self.store(a1) {
            Cell::Con(Constant::Atom(atom)) => {
                assert!(atom.chars().count() == 1);
                Atom::clone(atom)
            }
            _ => unreachable!(),
        };
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        // TODO: Handle error.
        let _ = stream.write_all(atom.as_bytes());
        if stream.end_of_stream() != EndOfStream::At {
            stream.update_end_of_stream();
        }

        Ok(())
    }

    pub(super) fn put_chars(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("$put_chars"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let s = {
            let mut s = String::new();
            let mut a = a1;
            loop {
                match *self.store(a) {
                    Cell::Con(Constant::Atom(ref s)) if &**s == "[]" => break,
                    Cell::Lis(v) => {
                        let addr = self.deref(Addr::Heap(v));
                        match self.store(addr) {
                            Cell::Con(Constant::Atom(s0))
                                if s0.chars().count() == 1 =>
                            {
                                s.push_str(s0)
                            }
                            _ => unreachable!(),
                        }
                        a = self.deref(Addr::Heap(v + 1))
                    }
                    _ => unreachable!(),
                }
            }
            s
        };
        // TODO: Handle error.
        let _ = stream.write_all(s.as_bytes());
        if stream.end_of_stream() != EndOfStream::At {
            stream.update_end_of_stream();
        }

        Ok(())
    }

    pub(super) fn flush_stream(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("$flush_stream"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = None;
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        let _ = stream.flush();

        Ok(())
    }

    pub(super) fn write_atomic(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("$write_atomic"), 2));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1));
        let cell = self.store(a1).clone();
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = None;
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        match cell {
            Cell::Con(Constant::Atom(s)) => {
                let _ = write!(stream, "{}", s);
            }
            Cell::Con(Constant::Number(n)) => {
                let _ = write!(stream, "{}", n);
            }
            // cell => panic!("{:?} {:?}", cell, self.heap),
            _ => unreachable!(),
        }
        if stream.end_of_stream() != EndOfStream::At {
            stream.update_end_of_stream();
        }

        Ok(())
    }

    //*
    pub(super) fn write_to_stream(&mut self) -> Result<(), Cell> {
        let pi = Pi::from((Atom::from("write_to_stream"), 3));
        let a0 = self.deref(Addr::Reg(0));
        let a1 = self.deref(Addr::Reg(1)); // variable_names
        let a2 = self.deref(Addr::Reg(2)); // quoted
        let a3 = self.deref(Addr::Reg(3)); // ops
        let a4 = self.deref(Addr::Reg(4)); // term
        let (mut stream, _) = {
            let mode = Some(Mode::Write);
            let ty = Some(stream::Type::Text);
            let alias = true;
            self.stream_get(a0, mode, ty, alias, pi)?
        };
        // The order in `refs` is important.
        let mut refs = Vec::new();
        match *self.store(a1) {
            Cell::Con(Constant::Atom(ref atom)) if &**atom == "[]" => (),
            Cell::Lis(mut a) => loop {
                let addr = self.deref(Addr::Heap(a));
                match *self.store(addr) {
                    Cell::Str(a) => {
                        match &self.heap[a] {
                            Cell::Fn(pi)
                                if (&**pi.name(), pi.arity()) == ("=", 2) => {}
                            _ => unreachable!(),
                        };
                        let a0 = self.deref(Addr::Heap(a + 2));
                        let addr = self.deref(Addr::Heap(a + 1));
                        match self.store(addr) {
                            Cell::Con(Constant::Atom(atom)) => {
                                refs.push((a0, Atom::clone(atom)));
                            }
                            _ => unreachable!(),
                        }
                    }
                    _ => unreachable!(),
                }
                let addr = self.deref(Addr::Heap(a + 1));
                a = match *self.store(addr) {
                    Cell::Lis(a) => a,
                    Cell::Con(Constant::Atom(ref atom)) if &**atom == "[]" => {
                        break
                    }
                    _ => unreachable!(),
                };
            },
            _ => unreachable!(),
        }
        let quoted = match self.store(a2) {
            Cell::Ref(_) => true,
            Cell::Con(Constant::Atom(atom)) => match &**atom {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let ops = match self.store(a3) {
            Cell::Ref(_) => false,
            Cell::Con(Constant::Atom(atom)) => match &**atom {
                "true" => true,
                "false" => false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        if !ops {
            self.write_canonically(&mut stream, &refs, quoted, a4);
        } else {
            self.write_operationally(
                &mut stream,
                &refs,
                quoted,
                Priority::try_from(1200).unwrap(),
                a4,
            );
        }
        if stream.end_of_stream() != EndOfStream::At {
            stream.update_end_of_stream();
        }

        Ok(())
    }

    fn write_canonically(
        &self,
        stream: &mut Stream,
        refs: &[(Addr, Atom)],
        quote: bool,
        a: Addr,
    ) {
        let acyclic = self.term_acyclic(a);
        let mut visited = HashMap::new();
        let mut stack = Vec::new();
        let mut pdl = vec![a];
        let eq = |a0, a1| self.term_cmp(a0, a1) == Ordering::Equal;
        /* It cannot be in front thus the minus 1.
        match stack.last_mut() {
            Some((arity, _)) => {
                if *arity == 0 {
                    let _ = write!(stream, ")");
                    let (_, a) = stack.pop().unwrap();
                    let _ = visited.remove(&a);
                    continue;
                } else {
                    *arity -= 1;
                    let _ = write!(stream, ",");
                }
            }
            None => (),
        }
        let a = match pdl.pop() {
            Some(a) => self.deref(a),
            None => break,
        };
        // */
        while let Some(a) = pdl.pop() {
            let a = self.deref(a);
            match *self.store(a) {
                Cell::Ref(a) => {
                    let (_, s) = refs.iter().find(|&&(a0, _)| a0 == a).unwrap();
                    let _ = write!(stream, "{}", s);
                }
                Cell::Con(ref c) => match c {
                    Constant::Number(n) => {
                        let _ = write!(stream, "{}", n);
                    }
                    Constant::Atom(atom) => {
                        let (atom, quoted) = if quote {
                            quoted(Atom::clone(atom))
                        } else {
                            (Atom::clone(atom), quote)
                        };
                        if quoted {
                            let _ = write!(stream, "'{}'", atom);
                        } else {
                            let _ = write!(stream, "{}", atom);
                        }
                    }
                },
                Cell::Lis(v) => {
                    let choice = if !acyclic
                        && !self.term_acyclic(a)
                        && (visited.contains_key(&a)
                            || visited.keys().any(|&a0| eq(a0, a)))
                    {
                        // TODO: Investigate this leap of faith.
                        refs.iter().find(|&&(a0, _)| eq(a0, a))
                    } else {
                        None
                    };
                    if let Some((_, s)) = choice {
                        let _ = write!(stream, "{}", s);
                    } else {
                        *visited.entry(a).or_insert(0) += 1;
                        if quote {
                            let _ = write!(stream, "'.'(");
                        } else {
                            let _ = write!(stream, ".(");
                        }
                        let arity = 2;
                        stack.push((arity - 1, a));
                        pdl.extend((0..arity).map(|i| Addr::Heap(v + i)).rev());
                        continue;
                    }
                }
                Cell::Str(v) => {
                    let choice = if !acyclic
                        && !self.term_acyclic(a)
                        && (visited.contains_key(&a)
                            || visited.keys().any(|&a0| eq(a0, a)))
                    {
                        // TODO: Investigate this leap of faith.
                        refs.iter().find(|&&(a0, _)| eq(a0, a))
                    } else {
                        None
                    };
                    if let Some((_, s)) = choice {
                        let _ = write!(stream, "{}", s);
                    } else {
                        *visited.entry(a).or_insert(0) += 1;
                        let Cell::Fn(ref pi) = self.heap[v] else {
                            unreachable!()
                        };
                        let (atom, arity) = pi.clone().into();
                        let (atom, quoted) =
                            if quote { quoted(atom) } else { (atom, quote) };
                        if quoted {
                            let _ = write!(stream, "'{}'(", atom);
                        } else {
                            let _ = write!(stream, "{}(", atom);
                        }
                        stack.push((arity - 1, a));
                        pdl.extend(
                            (1..arity + 1).map(|i| Addr::Heap(v + i)).rev(),
                        );
                        continue;
                    }
                }
                Cell::Fn(_) => unreachable!(),
            }
            while let Some((arity, _)) = stack.last_mut() {
                match *arity {
                    0 => {
                        let _ = write!(stream, ")");
                        let (_, a) = stack.pop().unwrap();
                        let n = visited.get_mut(&a).unwrap();
                        *n -= 1;
                        if *n == 0 {
                            visited.remove(&a);
                        }
                    }
                    _ => {
                        *arity -= 1;
                        let _ = write!(stream, ",");
                        break;
                    }
                }
            }
        }
    }

    fn write_operationally(
        &self,
        stream: &mut Stream,
        refs: &[(Addr, Atom)],
        quote: bool,
        priority: Priority,
        a: Addr,
    ) {
        // TODO: Implement an iterative version.
        let _ = self._write_operationally(
            &mut HashMap::new(),
            stream,
            refs,
            quote,
            priority,
            None,
            String::from(" "),
            a,
        );
    }

    //*
    fn _write_operationally(
        &self,
        visited: &mut HashMap<Addr, usize>,
        stream: &mut Stream,
        refs: &[(Addr, Atom)],
        quote: bool,
        priority: Priority,
        operand_of: Option<Specifier>,
        last: String,
        a: Addr,
    ) -> String {
        let sep = |a: &str, b: &str| {
            if a.is_empty() || b.is_empty() {
                ""
            } else {
                let a0 = a.chars().last().unwrap();
                let b0 = b.chars().next().unwrap();
                if (prolog::lexer::alphanumeric_char(a0)
                    && prolog::lexer::alphanumeric_char(b0))
                    || (prolog::lexer::graphic_token_char(a0)
                        && prolog::lexer::graphic_token_char(b0))
                    || (prolog::lexer::single_quote_char(a0)
                        && prolog::lexer::single_quote_char(b0))
                    || (a == "0" && prolog::lexer::single_quote_char(b0))
                    || (prolog::lexer::decimal_digit_char(a0)
                        && (b == "." || b == "e"))
                {
                    " "
                } else {
                    ""
                }
            }
        };
        let acyclic = self.term_acyclic(a);
        let eq = |a0, a1| self.term_cmp(a0, a1) == Ordering::Equal;
        let a = self.deref(a);
        match *self.store(a) {
            Cell::Ref(a) => {
                let (_, s) = refs.iter().find(|&&(a0, _)| a0 == a).unwrap();
                let ss = sep(&last, &**s);
                let _ = write!(stream, "{}{}", ss, s);
                (**s).to_owned()
            }
            Cell::Con(ref c) => match c {
                Constant::Number(n) => {
                    let fmt = format!("{}", n);
                    match operand_of {
                        Some(Specifier::FX | Specifier::FY)
                            if last == "-"
                                && prolog::lexer::decimal_digit_char(
                                    fmt.chars().next().unwrap(),
                                ) =>
                        {
                            let _ = write!(stream, " ({})", fmt);
                            String::from(")")
                        }
                        _ => {
                            let s = sep(&last, &fmt);
                            let _ = write!(stream, "{}{}", s, fmt);
                            fmt
                        }
                    }
                }
                Constant::Atom(atom) => {
                    let is_op =
                        operand_of.is_some() && self.ops.get(atom).is_some();
                    let (atom, quoted) = if quote {
                        quoted(Atom::clone(atom))
                    } else {
                        (Atom::clone(atom), quote)
                    };
                    let last = if is_op {
                        let s = match operand_of {
                            Some(Specifier::FX | Specifier::FY) => " ",
                            _ => "",
                        };
                        let _ = write!(stream, "{}(", s);
                        String::from("(")
                    } else {
                        last
                    };
                    let last = if quoted {
                        let s = sep(&last, "'");
                        let _ = write!(stream, "{}'{}'", s, atom);
                        String::from("'")
                    } else {
                        let s = sep(&last, &*atom);
                        let _ = write!(stream, "{}{}", s, atom);
                        (*atom).to_owned()
                    };
                    if is_op {
                        let _ = write!(stream, ")");
                        String::from(")")
                    } else {
                        last
                    }
                }
            },
            Cell::Lis(v) => {
                let choice = if !acyclic
                    && (visited.contains_key(&a)
                        || visited.keys().any(|&a0| eq(a0, a)))
                {
                    // TODO: Investigate this leap of faith.
                    refs.iter().find(|&&(a0, _)| eq(a0, a))
                } else {
                    None
                };
                if let Some((_, s)) = choice {
                    let ss = sep(&last, &**s);
                    let _ = write!(stream, "{}{}", ss, s);
                    (**s).to_owned()
                } else {
                    let mut addrs = Vec::new();
                    let la;
                    {
                        let mut visited2 = HashSet::new();
                        let mut a = a;
                        loop {
                            if !acyclic
                                && (visited2.contains(&a)
                                    || visited2.iter().any(|&a0| eq(a0, a)))
                            {
                                la = a;
                                break;
                            }
                            let _ = visited2.insert(a);
                            a = match *self.store(a) {
                                Cell::Lis(v) => {
                                    addrs.push((a, self.deref(Addr::Heap(v))));
                                    self.deref(Addr::Heap(v + 1))
                                }
                                Cell::Fn(_) => unreachable!(),
                                _ => {
                                    la = a;
                                    break;
                                }
                            };
                            if !acyclic
                                && (visited.contains_key(&a)
                                    || visited.keys().any(|&a0| eq(a0, a)))
                            {
                                la = a;
                                break;
                            }
                        }
                    }
                    *visited.entry(a).or_insert(0) += 1;
                    let mut ops = match self.ops.get(".") {
                        Some(ops) => ops
                            .as_slice()
                            .iter()
                            .filter(|&(s, _)| s.arity() == 2)
                            .cloned()
                            .collect(),
                        None => Vec::new(),
                    };
                    let can_be_str = self.flags.double_quotes
                        == prolog::parser::DoubleQuotes::Chars
                        && match self.store(la) {
                            Cell::Con(Constant::Atom(s)) => &**s == "[]",
                            _ => false,
                        }
                        && addrs.iter().all(|&(_, a)| match self.store(a) {
                            Cell::Con(Constant::Atom(s)) => {
                                s.chars().count() == 1
                            }
                            _ => false,
                        });
                    let fmt = if can_be_str {
                        if quote {
                            let _ = write!(stream, "\"");
                            for (_, a) in addrs {
                                let s0 = match self.store(a) {
                                    Cell::Con(Constant::Atom(s)) => s,
                                    _ => unreachable!(),
                                };
                                let mut s = String::with_capacity(s0.len());
                                for c in s0.chars() {
                                    match c {
                                        '\x07' => s.push_str("\\a"),
                                        '\x08' => s.push_str("\\b"),
                                        '\x0c' => s.push_str("\\f"),
                                        '\r' => s.push_str("\\r"),
                                        '\t' => s.push_str("\\t"),
                                        '\n' => s.push_str("\\n"),
                                        '\x0b' => s.push_str("\\v"),
                                        c if !prolog::lexer::prolog_char(c) => {
                                            // Error
                                            let _ = write!(
                                                s,
                                                "\\x{:x}\\",
                                                c as u32
                                            );
                                        }
                                        '"' => s.push_str("\"\""),
                                        '\\' => s.push_str("\\\\"),
                                        c => s.push(c),
                                    }
                                }
                                let _ = write!(stream, "{}", s);
                            }
                            let _ = write!(stream, "\"");
                            String::from("\"")
                        } else {
                            let mut s = String::with_capacity(addrs.len());
                            for (_, a) in addrs {
                                match self.store(a) {
                                    Cell::Con(Constant::Atom(s0)) => {
                                        s.push_str(s0)
                                    }
                                    _ => unreachable!(),
                                }
                            }
                            let _ = write!(stream, "{}", s);
                            s
                        }
                    } else if let Some((s, p)) = ops.pop() {
                        let (atom, quoted) = if quote {
                            quoted(Atom::from("."))
                        } else {
                            (Atom::from("."), quote)
                        };
                        let last = if p > priority {
                            let s = match operand_of {
                                Some(Specifier::FX | Specifier::FY) => " ",
                                _ => "",
                            };
                            let _ = write!(stream, "{}(", s);
                            String::from("(")
                        } else {
                            last
                        };
                        let fmt = match s {
                            Specifier::XFX => {
                                let a = Addr::Heap(v);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XFX),
                                    last,
                                    a,
                                );
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 1);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XFX),
                                    last,
                                    a,
                                )
                            }
                            Specifier::YFX => {
                                let a = Addr::Heap(v);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p,
                                    Some(Specifier::YFX),
                                    last,
                                    a,
                                );
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 1);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::YFX),
                                    last,
                                    a,
                                )
                            }
                            Specifier::XFY => {
                                let a = Addr::Heap(v);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XFY),
                                    last,
                                    a,
                                );
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 1);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p,
                                    Some(Specifier::XFY),
                                    last,
                                    a,
                                )
                            }
                            _ => unreachable!(),
                        };
                        if p > priority {
                            let _ = write!(stream, ")");
                            String::from(")")
                        } else {
                            fmt
                        }
                    } else {
                        let _ = write!(stream, "[");
                        let mut first = true;
                        for &(a, a0) in addrs.iter() {
                            *visited.entry(a).or_insert(0) += 1;
                            if !first {
                                let _ = write!(stream, ",");
                            } else {
                                first = false;
                            }
                            let _ = self._write_operationally(
                                visited,
                                stream,
                                refs,
                                quote,
                                Priority::try_from(999).unwrap(),
                                None,
                                String::from(" "),
                                a0,
                            );
                        }
                        match self.store(la) {
                            Cell::Con(Constant::Atom(s)) if &**s == "[]" => (),
                            Cell::Fn(_) => unreachable!(),
                            _ => {
                                let _ = write!(stream, "|");
                                let _ = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    Priority::try_from(999).unwrap(),
                                    None,
                                    String::from(" "),
                                    la,
                                );
                            }
                        }
                        for (a, _) in addrs {
                            let n = visited.get_mut(&a).unwrap();
                            *n -= 1;
                            if *n == 0 {
                                visited.remove(&a);
                            }
                        }
                        let _ = write!(stream, "]");
                        String::from("]")
                    };
                    let n = visited.get_mut(&a).unwrap();
                    *n -= 1;
                    if *n == 0 {
                        visited.remove(&a);
                    }
                    fmt
                }
            }
            Cell::Str(v) => {
                let choice = if !acyclic
                    && (visited.contains_key(&a)
                        || visited.keys().any(|&a0| eq(a0, a)))
                {
                    // TODO: Investigate this leap of faith.
                    refs.iter().find(|&&(a0, _)| eq(a0, a))
                } else {
                    None
                };
                if let Some((_, s)) = choice {
                    let ss = sep(&last, &**s);
                    let _ = write!(stream, "{}{}", ss, s);
                    (**s).to_owned()
                } else {
                    *visited.entry(a).or_insert(0) += 1;
                    let Cell::Fn(ref pi) = self.heap[v] else {
                        unreachable!()
                    };
                    let (atom, arity) = pi.clone().into();
                    let ops = if arity > 0 && arity < 3 {
                        match self.ops.get(&atom) {
                            Some(ops) => ops
                                .as_slice()
                                .iter()
                                .filter(|&(s, _)| s.arity() == arity)
                                .cloned()
                                .collect(),
                            None => Vec::new(),
                        }
                    } else {
                        Vec::new()
                    };
                    let fmt = if let Some(&(s, p)) = ops.first() {
                        let (atom, quoted) = if quote && &*atom != "," {
                            quoted(atom)
                        } else {
                            (atom, false)
                        };
                        let minus = last == "-"
                            && match s {
                                Specifier::FX | Specifier::FY => false,
                                _ => match operand_of {
                                    Some(Specifier::FX | Specifier::FY) => true,
                                    _ => false,
                                },
                            };
                        let last = if p > priority || minus {
                            let s = match operand_of {
                                Some(Specifier::FX | Specifier::FY) => " ",
                                _ => "",
                            };
                            let _ = write!(stream, "{}(", s);
                            String::from("(")
                        } else {
                            last
                        };
                        let fmt = match s {
                            Specifier::XFX => {
                                let a = Addr::Heap(v + 1);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XFX),
                                    last,
                                    a,
                                );
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 2);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XFX),
                                    last,
                                    a,
                                )
                            }
                            Specifier::YFX => {
                                let a = Addr::Heap(v + 1);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p,
                                    Some(Specifier::YFX),
                                    last,
                                    a,
                                );
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 2);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::YFX),
                                    last,
                                    a,
                                )
                            }
                            Specifier::XFY => {
                                let a = Addr::Heap(v + 1);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XFY),
                                    last,
                                    a,
                                );
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 2);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p,
                                    Some(Specifier::XFY),
                                    last,
                                    a,
                                )
                            }
                            Specifier::FX => {
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 1);
                                self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::FX),
                                    last,
                                    a,
                                )
                            }
                            Specifier::FY => {
                                let last = if p == priority
                                    && (operand_of == Some(Specifier::YFX)
                                        || operand_of == Some(Specifier::YF))
                                {
                                    let _ = write!(stream, "(");
                                    String::from("(")
                                } else {
                                    last
                                };
                                let last = if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                };
                                let a = Addr::Heap(v + 1);
                                let fmt = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p,
                                    Some(Specifier::FY),
                                    last,
                                    a,
                                );
                                if p == priority
                                    && (operand_of == Some(Specifier::YFX)
                                        || operand_of == Some(Specifier::YF))
                                {
                                    let _ = write!(stream, ")");
                                    String::from(")")
                                } else {
                                    fmt
                                }
                            }
                            Specifier::YF => {
                                let a = Addr::Heap(v + 1);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p,
                                    Some(Specifier::YF),
                                    last,
                                    a,
                                );
                                if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                }
                            }
                            Specifier::XF => {
                                let a = Addr::Heap(v + 1);
                                let last = self._write_operationally(
                                    visited,
                                    stream,
                                    refs,
                                    quote,
                                    p - 1,
                                    Some(Specifier::XF),
                                    last,
                                    a,
                                );
                                if quoted {
                                    let s = sep(&last, "'");
                                    let _ = write!(stream, "{}'{}'", s, atom);
                                    String::from("'")
                                } else {
                                    let s = sep(&last, &*atom);
                                    let _ = write!(stream, "{}{}", s, atom);
                                    (*atom).to_owned()
                                }
                            }
                        };
                        if p > priority || minus {
                            let _ = write!(stream, ")");
                            String::from(")")
                        } else {
                            fmt
                        }
                    } else if &*atom == "{}" && arity == 1 {
                        let _ = write!(stream, "{{");
                        let _ = self._write_operationally(
                            visited,
                            stream,
                            refs,
                            quote,
                            Priority::try_from(1200).unwrap(),
                            None,
                            String::from("{"),
                            Addr::Heap(v + 1),
                        );
                        let _ = write!(stream, "}}");
                        String::from("}")
                    } else {
                        let (atom, quoted) =
                            if quote { quoted(atom) } else { (atom, quote) };
                        if quoted {
                            let s = sep(&last, "'");
                            let _ = write!(stream, "{}'{}'(", s, atom);
                        } else {
                            let s = sep(&last, &*atom);
                            let _ = write!(stream, "{}{}(", s, atom);
                        }
                        let mut first = true;
                        let p = Priority::try_from(999).unwrap();
                        for a in (1..arity + 1).map(|i| Addr::Heap(v + i)) {
                            if !first {
                                let _ = write!(stream, ",");
                            } else {
                                first = false;
                            }
                            let _ = self._write_operationally(
                                visited,
                                stream,
                                refs,
                                quote,
                                p,
                                None,
                                String::from(" "),
                                a,
                            );
                        }
                        let _ = write!(stream, ")");
                        String::from(")")
                    };
                    let n = visited.get_mut(&a).unwrap();
                    *n -= 1;
                    if *n == 0 {
                        visited.remove(&a);
                    }
                    fmt
                }
            }
            Cell::Fn(_) => unreachable!(),
        }
    }
    // */
}

// TODO: Better name.
fn quoted(atom: Atom) -> (Atom, bool) {
    if atom.chars().any(|c| {
        !prolog::lexer::prolog_char(c)
            || prolog::lexer::layout_char(c)
            || c == '\''
    }) {
        let mut s = String::new();
        for c in atom.chars() {
            match c {
                '\x07' => s.push_str("\\a"),
                '\x08' => s.push_str("\\b"),
                '\x0c' => s.push_str("\\f"),
                '\r' => s.push_str("\\r"),
                '\t' => s.push_str("\\t"),
                '\n' => s.push_str("\\n"),
                '\x0b' => s.push_str("\\v"),
                c if !prolog::lexer::prolog_char(c) => {
                    let _ = write!(s, "\\x{:x}\\", c as u32);
                }
                '\'' => s.push_str("''"),
                '\\' => s.push_str("\\\\"),
                c => s.push(c),
            }
        }
        (Atom::from(s), true)
    } else if atom.chars().any(|c| c == '\\')
        && atom.chars().any(|c| !prolog::lexer::graphic_token_char(c))
    {
        let mut s = String::new();
        for c in atom.chars() {
            match c {
                '\\' => s.push_str("\\\\"),
                c => s.push(c),
            }
        }
        (Atom::from(s), true)
    } else if &*atom == "[]" || &*atom == "{}" || &*atom == "!" || &*atom == ";"
    {
        (atom, false)
    } else {
        (
            Atom::clone(&atom),
            &*atom == "."
                || atom.is_empty()
                || atom.chars().any(prolog::lexer::solo_char)
                // || atom.chars().any(prolog::lexer::layout_char)
                || atom.chars().next().unwrap().is_uppercase()
                || atom.chars().next().unwrap().is_numeric()
                || atom.starts_with('_')
                || atom.starts_with("/*")
                || atom.chars().any(|c| ",\"%`".contains(c))
                || (atom.chars().any(prolog::lexer::alphanumeric_char)
                    && atom.chars().any(prolog::lexer::graphic_token_char)),
        )
    }
}
