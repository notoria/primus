use prolog_parser::ast::ParsingStream;
use prolog_parser::ops;
use prolog_parser::LexerFlags;
use prolog_parser::Parser;
use prolog_parser::{Fixity, Ops, Specifier};
use prolog_parser::{Interner, Sym};

use crate::clause;
use crate::instructions::Instr;

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::Read;
use std::mem;
use std::rc::Rc;

#[derive(Debug, Clone, Copy)]
pub enum Mode {
    Read,
    Write,
}

#[derive(Debug, Clone, Copy, Eq)]
pub enum Addr {
    Heap(usize),
    Reg(usize),
    // Stack(usize),
}

impl Ord for Addr {
    fn cmp(&self, other: &Addr) -> Ordering {
        match (*self, *other) {
            (Addr::Heap(h0), Addr::Heap(h1))
            | (Addr::Heap(h0), Addr::Reg(h1))
            | (Addr::Reg(h0), Addr::Heap(h1))
            | (Addr::Reg(h0), Addr::Reg(h1)) => h0.cmp(&h1),
        }
    }
}

impl PartialOrd for Addr {
    fn partial_cmp(&self, other: &Addr) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Addr {
    fn eq(&self, other: &Addr) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cell<'sym> {
    // Atom(Sym),
    Ref(Addr),
    Str(usize), // Always stored on the heap.
    StrFunc(clause::Pi<'sym>),
}

impl<'sym> Cell<'sym> {
    pub fn is_ref(&self) -> bool {
        if let Cell::Ref(_) = *self {
            true
        } else {
            false
        }
    }
}

pub type Heap<'a> = Vec<Cell<'a>>;
pub type Registers<'a> = Vec<Cell<'a>>;
pub type Code<'a> = Vec<Instr<'a>>;

#[derive(Debug, Clone, Default)]
pub struct Flags {
    pub lexer: LexerFlags,
}

#[derive(Debug, Clone)]
pub struct Machine<'sym> {
    interner: &'sym Interner<'sym>,
    // pub interner: Rc<Interner<'sym>>, // Not clone.
    pub flags: Flags,
    pub ops: Ops<'sym>,
    pub codes: Vec<Instr<'sym>>,
    pub pi_code: HashMap<clause::Pi<'sym>, usize>,

    pub h: usize,
    /// A global register that contains at all times the heap address of the
    /// next subterm to be matched.
    pub s: usize,
    /// A global register that contains the address of the next instruction
    /// to execute (an instruction counter) when there is one.
    // A better alternative is to initialize the machine with address of
    // `loader` (?) and `toplevel`.
    pub p: Option<usize>,
    pub fail: bool,
    pub heap: Heap<'sym>,
    pub mode: Mode,
    pub registers: Registers<'sym>,
}

impl<'sym> Machine<'sym> {
    pub fn new(interner: &'sym Interner<'sym>) -> Machine<'sym> {
        // let mut interner = Interner::new();
        let mut ops = ops::default_ops(interner);
        let sym = interner.intern_str("?-");
        ops.insert((sym, Fixity::Pre), (1200, Specifier::FX));

        let registers =
            (0..).take(32).map(|i| Cell::Ref(Addr::Reg(i))).collect();

        Machine {
            interner,
            flags: Flags::default(),
            ops,
            codes: Vec::new(),
            pi_code: HashMap::new(),

            h: 0,
            s: 0,
            p: None,
            fail: false,
            heap: Heap::with_capacity(32),
            mode: Mode::Write,
            registers,
        }
    }

    pub fn reset(&mut self) {
        self.h = 0;
        self.s = 0;
        self.fail = false;
        self.heap.clear();
        self.mode = Mode::Write;
        self.registers
            .iter_mut()
            .enumerate()
            .for_each(|(i, r)| *r = Cell::Ref(Addr::Reg(i)));
    }

    pub(crate) fn is_unbound(&self, a0: Addr) -> bool {
        let cell = match a0 {
            Addr::Heap(h) => &self.heap[h],
            Addr::Reg(i) => &self.registers[i],
        };
        if let Cell::Ref(a) = *cell {
            a == a0
        } else {
            false
        }
    }

    // Page 113 of the wambook.
    pub(crate) fn bind(&mut self, mut a0: Addr, mut a1: Addr) {
        let mut c0 = self.store(a0);
        let mut c1 = self.store(a1);
        if !(c0.is_ref() && (!c1.is_ref() || a1 < a0)) {
            mem::swap(&mut a0, &mut a1);
            mem::swap(&mut c0, &mut c1);
        }
        match a0 {
            Addr::Heap(h) => self.heap[h] = c1.clone(),
            Addr::Reg(i) => self.registers[i] = c1.clone(),
        }
        // self.trail(a1);
    }

    // Page 16 of the wambook.
    pub(crate) fn store(&self, a0: Addr) -> &Cell<'sym> {
        match a0 {
            Addr::Heap(h) => &self.heap[h],
            Addr::Reg(i) => &self.registers[i],
        }
    }

    // Page 25 or 113 of the wambook.
    pub(crate) fn deref(&self, mut a: Addr) -> Addr {
        loop {
            let cell = self.store(a);
            if let Cell::Ref(a0) = *cell {
                if a != a0 {
                    a = a0;
                    continue;
                }
            }
            break;
        }
        a
    }

    // Page 20 of the wambook.
    pub(crate) fn unify(&mut self, a0: Addr, a1: Addr) {
        let mut pdl = vec![a0, a1];
        self.fail = false;
        while !(pdl.is_empty() || self.fail) {
            let d0 = self.deref(pdl.pop().unwrap());
            let d1 = self.deref(pdl.pop().unwrap());
            if d0 == d1 {
                continue;
            }
            let cell0 = self.store(d0);
            let cell1 = self.store(d1);
            match (cell0, cell1) {
                (Cell::Ref(_), _) | (_, Cell::Ref(_)) => self.bind(d0, d1),
                (Cell::Str(h0), Cell::Str(h1)) => {
                    let pi0 = match self.store(Addr::Heap(*h0)) {
                        Cell::StrFunc(pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = match self.store(Addr::Heap(*h1)) {
                        Cell::StrFunc(pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        self.fail = true;
                        break;
                    }
                    let n = pi0.arity();
                    for i in 1..n + 1 {
                        pdl.push(Addr::Heap(h0 + i));
                        pdl.push(Addr::Heap(h1 + i));
                    }
                }
                (cell0, cell1) => {
                    eprintln!("Unify error");
                    eprintln!("cells: {:?} {:?}", cell0, cell1);
                    eprintln!("addrs: {:?} {:?}", d0, d1);
                    self.fail = true;
                }
            }
        }
    }

    // Page 21 of the wambook.
    pub(crate) fn code(&self, pi: &clause::Pi) -> Option<usize> {
        self.pi_code.get(pi).cloned()
    }
}

/*
    pub fn parser<'read, 'sym: 'read, R: Read>(
        &'read mut self,
        stream: &'read mut ParsingStream<R>,
    ) -> Parser<'read, 'sym, R> {
        Parser::new(&self.interner, stream, self.flags.lexer, &self.ops)
    }
// */
