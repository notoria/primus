use prolog_parser::ops;
use prolog_parser::Constant;
use prolog_parser::LexerFlags;
use prolog_parser::{Fixity, Ops, Specifier};
use prolog_parser::{Interner, Sym};

use crate::clause;
use crate::instructions::Instr;
use crate::stack;
use crate::stream::Stream;

use std::cell::UnsafeCell;
use std::collections::HashMap;
use std::fmt;
use std::mem;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::AtomicBool;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Read,
    Write,
}

// Page 117 of wambook.
// The default `Ord` and `Hash` implementation is correct.
// Link: https://doc.rust-lang.org/std/cmp/trait.Ord.html#derivable
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Addr {
    Reg(usize),
    Heap(usize),
    Stack(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Cell<'sym> {
    Con(Constant<'sym>),
    Lis(usize), // Always pointing to the heap.
    Ref(Addr),
    Str(usize), // Always pointing to the heap.
    Fn(clause::Pi<'sym>),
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
pub type Stack<'a> = Vec<stack::Cell<'a>>;
pub type Trail = Vec<Addr>;

#[derive(Debug, Clone, Default)]
pub struct Flags {
    pub lexer: LexerFlags,
}

pub struct Machine<'sym> {
    // TODO: Verify the correctness of this.
    pub boxed_interner: UnsafeCell<Box<Interner<'sym>>>,
    pub interner: &'sym Interner<'sym>,
    pub flags: Flags,
    pub ops: Ops<'sym>,
    pub codes: Vec<Instr<'sym>>,
    pub pi_code: HashMap<clause::Pi<'sym>, usize>,

    pub h: usize, // Page 13 of wambook.
    /// A global register that contains at all times the heap address of the
    /// next subterm to be matched.
    pub s: usize, // Page 16 of wambook.
    /// A global register that contains the address of the next instruction
    /// to execute (an instruction counter) when there is one.
    // A better alternative is to initialize the machine with address of
    // `loader` (?) and `toplevel`.
    pub p: usize, // Page 21 of wambook.
    pub cp: usize, // Page 26 of wambook.
    pub e: usize, // Page 28 of wambook.
    pub b: usize, // Page 34 of wambook.
    pub tr: usize, // Page 36 of wambook.
    pub hb: usize, // Page 36 of wambook.
    pub b0: usize, // Page 83 of wambook.
    pub fail: bool, // Page 18 of wambook.
    pub noa: usize,
    pub block: usize,
    pub ball: Vec<Cell<'sym>>,

    pub streams: HashMap<usize, Stream>,
    pub alias_stream: HashMap<Sym<'sym>, usize>,
    pub user_input: usize,
    pub user_output: usize,
    pub user_error: usize,

    pub heap: Heap<'sym>,
    pub mode: Mode, // Page 15 to 18 of wambook.
    pub registers: Registers<'sym>,
    pub stack: Stack<'sym>, // Page 28 of wambook.
    pub trail: Trail,       // Page 36 of wambook.

    #[cfg(not(target_arch = "wasm32"))]
    pub interrupt: Arc<AtomicBool>,
}

impl<'sym> fmt::Debug for Machine<'sym> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut ds = f.debug_struct("Machine");
        ds // .field("boxed_interner", &self.boxed_interner)
            .field("interner", &self.interner)
            .field("flags", &self.flags)
            .field("ops", &self.ops)
            .field("codes", &self.codes)
            .field("pi_code", &self.pi_code)
            .field("h", &self.h)
            .field("s", &self.s)
            .field("p", &self.p)
            .field("cp", &self.cp)
            .field("e", &self.e)
            .field("b", &self.b)
            .field("tr", &self.tr)
            .field("hb", &self.hb)
            .field("b0", &self.b0)
            .field("fail", &self.fail)
            .field("noa", &self.noa)
            .field("block", &self.block)
            .field("ball", &self.ball)
            .field("streams", &self.streams)
            .field("alias_stream", &self.alias_stream)
            .field("user_input", &self.user_input)
            .field("user_output", &self.user_output)
            .field("user_error", &self.user_error)
            .field("heap", &self.heap)
            .field("mode", &self.mode)
            .field("registers", &self.registers)
            .field("stack", &self.stack)
            .field("trail", &self.trail);
        // #[cfg(not(target_arch = "wasm32"))]
        // .field("interrupt", &self.interrupt)
        // .finish()
        #[cfg(not(target_arch = "wasm32"))]
        {
            ds.field("interrupt", &self.interrupt).finish()
        }
        #[cfg(target_arch = "wasm32")]
        ds.finish()
    }
}

impl<'sym> Machine<'sym> {
    pub fn new() -> Machine<'sym> {
        let boxed_interner = UnsafeCell::new(Box::new(Interner::new()));
        let interner = unsafe { &*boxed_interner.get() };
        let mut ops = ops::default_ops(interner);
        let sym = interner.intern_str("?-");
        ops.insert((sym, Fixity::Pre), (1200, Specifier::FX));

        let registers =
            (0..).take(32).map(|i| Cell::Ref(Addr::Reg(i))).collect();
        // let mut stack = Stack::with_capacity(32);
        // // One dummy element since zero is used to represent no element.
        // stack.push(stack::Cell::Num(0));

        let mut streams = HashMap::new();
        streams.insert(0, Stream::stdin());
        streams.insert(1, Stream::Stdout);
        streams.insert(2, Stream::Stderr);
        let mut alias_stream = HashMap::new();
        alias_stream.insert("user_input", 0);
        alias_stream.insert("user_output", 1);
        alias_stream.insert("user_error", 2);
        Machine {
            boxed_interner,
            interner,
            flags: Flags::default(),
            ops,
            codes: Vec::new(),
            pi_code: HashMap::new(),

            h: 0,
            s: 0,
            p: 0,
            cp: 0,
            e: 0,
            b: 0,
            tr: 0,
            hb: 0,
            b0: 0,
            fail: false,
            noa: 0,
            block: 0,
            ball: Vec::new(),

            streams,
            alias_stream,
            user_input: 0,
            user_output: 1,
            user_error: 2,

            heap: Heap::with_capacity(32),
            mode: Mode::Write,
            registers,
            stack: Stack::with_capacity(32),
            trail: Trail::with_capacity(32),

            #[cfg(not(target_arch = "wasm32"))]
            interrupt: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn reset(&mut self) {
        self.h = 0;
        self.s = 0;
        self.p = self.codes.len();
        self.cp = self.codes.len();
        self.e = 0;
        self.b = 0;
        self.b0 = 0;
        self.fail = false;
        self.noa = 0;
        self.block = 0;
        self.ball.clear();
        self.heap.clear();
        self.mode = Mode::Write;
        self.registers
            .iter_mut()
            .enumerate()
            .for_each(|(i, r)| *r = Cell::Ref(Addr::Reg(i)));
        // self.stack.truncate(1); // Keep the first element.
        self.stack.clear();
    }

    // Page 17 of wambook.
    // This is supposed to be used in `bind`.
    pub(crate) fn is_unbound(&self, a0: Addr) -> bool {
        let cell = match a0 {
            Addr::Heap(h) => &self.heap[h],
            Addr::Reg(i) => &self.registers[i],
            Addr::Stack(i) => self.stack[i].cell().unwrap(),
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
        debug_assert!(self.is_unbound(a0));
        match a0 {
            Addr::Heap(h) => self.heap[h] = c1.clone(),
            Addr::Reg(i) => self.registers[i] = c1.clone(),
            Addr::Stack(i) => *self.stack[i].cell_mut().unwrap() = c1.clone(),
        }
        self.trail(a0);
    }

    // Page 16 of the wambook.
    pub(crate) fn store(&self, a0: Addr) -> &Cell<'sym> {
        match a0 {
            Addr::Heap(h) => &self.heap[h],
            Addr::Reg(i) => &self.registers[i],
            Addr::Stack(i) => self.stack[i].cell().unwrap(),
        }
    }

    // Page 16 of the wambook.
    pub(crate) fn store_mut(&mut self, a0: Addr) -> &mut Cell<'sym> {
        match a0 {
            Addr::Heap(h) => &mut self.heap[h],
            Addr::Reg(i) => &mut self.registers[i],
            Addr::Stack(i) => self.stack[i].cell_mut().unwrap(),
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

    // Page 20 and 116 of the wambook.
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
                (Cell::Con(c0), Cell::Con(c1)) => self.fail = c0 != c1,
                (Cell::Lis(h0), Cell::Lis(h1)) => {
                    for i in 0..2 {
                        pdl.push(Addr::Heap(h0 + i));
                        pdl.push(Addr::Heap(h1 + i));
                    }
                }
                (Cell::Str(h0), Cell::Str(h1)) => {
                    let pi0 = match self.store(Addr::Heap(*h0)) {
                        Cell::Fn(pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = match self.store(Addr::Heap(*h1)) {
                        Cell::Fn(pi) => pi,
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
                _ => {
                    self.fail = true;
                    break;
                }
            }
        }
    }

    // Page 21 of the wambook.
    pub(crate) fn code(&self, pi: &clause::Pi<'sym>) -> Option<usize> {
        self.pi_code.get(pi).cloned()
    }

    // Page 114 of the wambook.
    pub(crate) fn trail(&mut self, a: Addr) {
        let hb = self.hb;
        let h = self.h;
        let b = self.b;
        if a < Addr::Heap(hb) || (Addr::Heap(h) < a && a < Addr::Stack(b)) {
            self.trail.push(a);
            self.tr += 1;
        }
    }

    // Page 114 of the wambook.
    pub(crate) fn unwind_trail(&mut self, tr0: usize, tr1: usize) {
        for &tr in self.trail[tr0..tr1].iter() {
            match tr {
                Addr::Heap(h) => self.heap[h] = Cell::Ref(tr),
                Addr::Reg(i) => self.registers[i] = Cell::Ref(tr),
                Addr::Stack(i) => {
                    *self.stack[i].cell_mut().unwrap() = Cell::Ref(tr);
                }
            }
        }
    }

    // Page 115 of wambook.
    pub(crate) fn tidy_trail(&mut self) {
        // If at the bottom of the stack then there is nothing to do.
        if self.b == 0 {
            return;
        }
        let b = self.b;
        let n = self.stack[b].num().unwrap();
        let mut i = self.stack[b + n + 5].num().unwrap();
        let h = Addr::Heap(self.h);
        let hb = Addr::Heap(self.hb);
        let b = Addr::Stack(b);
        while i < self.tr {
            if self.trail[i] < hb || (h < self.trail[i] && self.trail[i] < b) {
                i += 1;
            } else {
                self.trail.swap_remove(i);
                self.tr -= 1;
            }
        }
    }

    // Page 39 (and 112) of wambook.
    pub(crate) fn backtrack(&mut self) {
        if self.b == 0 {
            // No choice point remains.
            self.fail = true;
        } else {
            self.fail = false;
            let b = self.b;
            let n = self.stack[b].num().unwrap();
            self.b0 = self.stack[b + n + 7].num().unwrap();
            self.p = self.stack[b + n + 4].num().unwrap();
        }
    }
}

/*
use prolog_parser::ast::ParsingStream;
use prolog_parser::Parser;
use std::io::Read;
pub fn parser<'read, 'sym: 'read, R: Read>(
    m: &'read Machine<'sym>,
    stream: &'read mut ParsingStream<R>,
) -> Parser<'read, 'sym, R> {
    Parser::new(&m.interner, stream, m.flags.lexer, &m.ops)
}
// */
