use prolog::ops::{self, Ops};
use prolog::{Atom, Constant, DoubleQuotes, Stream};

use crate::instructions::Instr;
use crate::stack;

use std::collections::HashMap;
use std::fmt::{self, Debug};
use std::mem;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use std::sync::atomic::AtomicBool;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use std::sync::Arc;

/// Predicate Indicator.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pi(pub Atom, pub usize);

impl Debug for Pi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}/{:?}", self.0, self.1)
    }
}

impl From<(Atom, usize)> for Pi {
    fn from((atom, arity): (Atom, usize)) -> Pi {
        Pi(atom, arity)
    }
}

impl From<(&Atom, usize)> for Pi {
    fn from((atom, arity): (&Atom, usize)) -> Pi {
        Pi(Atom::clone(atom), arity)
    }
}

impl From<Pi> for (Atom, usize) {
    fn from(pi: Pi) -> Self {
        (pi.0, pi.1)
    }
}

impl<'a> From<&'a Pi> for (&'a Atom, usize) {
    fn from(pi: &'a Pi) -> (&'a Atom, usize) {
        (&pi.0, pi.1)
    }
}

impl Pi {
    pub fn name(&self) -> &Atom {
        &self.0
    }

    pub fn arity(&self) -> usize {
        self.1
    }
}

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
pub enum Cell {
    Ref(Addr),
    Con(Constant),
    Lis(usize), // Always pointing to the heap.
    Str(usize), // Always pointing to the heap.
    Fn(Pi),
}

impl Cell {
    pub fn is_ref(&self) -> bool {
        if let Cell::Ref(_) = *self {
            true
        } else {
            false
        }
    }
}

pub type Cells = Vec<Cell>;
pub type Code = Vec<Instr>;
pub type Stack = Vec<stack::Cell>;
pub type Trail = Vec<Addr>;

#[derive(Debug, Clone, Default)]
pub struct Flags {
    pub double_quotes: DoubleQuotes,
}

#[derive(Debug, Clone)]
pub struct Machine {
    pub flags: Flags,
    pub ops: Ops,
    pub code: Code,
    pub pi_code: HashMap<Pi, usize>,

    pub fail: bool, // Page 18 of wambook.
    pub mode: Mode, // Page 15 to 18 of wambook.
    pub h: usize, // Page 13 of wambook.
    /// A global register that contains at all times the heap address of the
    /// next subterm to be matched.
    pub s: usize, // Page 16 of wambook.
    /// A global register that contains the address of the next instruction
    /// to execute (an instruction counter) when there is one.
    pub p: usize, // Page 21 of wambook.
    pub cp: usize, // Page 26 of wambook.
    pub e: usize, // Page 28 of wambook.
    pub b: usize, // Page 34 of wambook.
    pub tr: usize, // Page 36 of wambook.
    pub hb: usize, // Page 36 of wambook.
    pub b0: usize, // Page 83 of wambook.
    pub noa: usize,

    pub block: usize,
    pub ball: Vec<Cell>,

    pub streams: HashMap<usize, Stream>,
    pub alias_stream: HashMap<String, usize>,

    pub registers: Cells,
    pub heap: Cells,
    pub stack: Stack, // Page 28 of wambook.
    pub trail: Trail, // Page 36 of wambook.

    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    pub interrupt: Arc<AtomicBool>,
}

impl Machine {
    pub fn new() -> Machine {
        let ops = ops::default();
        Machine {
            flags: Flags::default(),
            ops,
            code: Code::new(),
            pi_code: HashMap::new(),

            fail: false,
            mode: Mode::Write,
            h: 0,
            s: 0,
            p: 0,
            cp: 0,
            e: 0,
            b: 0,
            tr: 0,
            hb: 0,
            b0: 0,
            noa: 0,

            block: 0,
            ball: Vec::new(),

            streams: HashMap::new(),
            alias_stream: HashMap::new(),

            registers: Cells::new(),
            heap: Cells::new(),
            stack: Stack::new(),
            trail: Trail::new(),

            #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
            interrupt: {
                let interrupt = Arc::new(AtomicBool::new(false));
                signal_hook::flag::register(
                    signal_hook::consts::SIGTERM,
                    interrupt.clone(),
                )
                .unwrap();
                signal_hook::flag::register(
                    signal_hook::consts::SIGINT,
                    interrupt.clone(),
                )
                .unwrap();
                interrupt
            },
        }
    }

    pub fn options() -> MachineOptions {
        MachineOptions::new()
    }

    pub fn reset(&mut self) {
        self.fail = false;
        self.mode = Mode::Write;
        self.h = 0;
        self.s = 0;
        self.p = usize::MAX;
        self.cp = usize::MAX;
        self.e = 0;
        self.b = 0;
        self.tr = 0;
        self.hb = 0;
        self.b0 = 0;
        self.noa = 0;
        self.block = 0;
        self.ball.clear();
        self.registers
            .iter_mut()
            .enumerate()
            .for_each(|(i, r)| *r = Cell::Ref(Addr::Reg(i)));
        self.heap.clear();
        self.stack.clear();
        self.trail.clear();
    }

    // Page 17 of wambook.
    // This is supposed to be used in `bind`.
    pub(crate) fn is_unbound(&self, a0: Addr) -> bool {
        let cell = match a0 {
            Addr::Reg(i) => &self.registers[i],
            Addr::Heap(h) => &self.heap[h],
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
            Addr::Reg(i) => self.registers[i] = c1.clone(),
            Addr::Heap(h) => self.heap[h] = c1.clone(),
            Addr::Stack(i) => *self.stack[i].cell_mut().unwrap() = c1.clone(),
        }
        self.trail(a0);
    }

    // Page 16 of the wambook.
    pub(crate) fn store(&self, a0: Addr) -> &Cell {
        match a0 {
            Addr::Reg(i) => &self.registers[i],
            Addr::Heap(h) => &self.heap[h],
            Addr::Stack(i) => self.stack[i].cell().unwrap(),
        }
    }

    // Page 16 of the wambook.
    pub(crate) fn store_mut(&mut self, a0: Addr) -> &mut Cell {
        match a0 {
            Addr::Reg(i) => &mut self.registers[i],
            Addr::Heap(h) => &mut self.heap[h],
            Addr::Stack(i) => self.stack[i].cell_mut().unwrap(),
        }
    }

    // Page 25 or 113 of the wambook.
    pub(crate) fn deref(&self, mut a0: Addr) -> Addr {
        loop {
            match *self.store(a0) {
                Cell::Ref(a) if a != a0 => a0 = a,
                _ => break,
            }
        }
        a0
    }

    // Page 20 and 116 of the wambook.
    pub(crate) fn unify(&mut self, a0: Addr, a1: Addr) {
        use std::collections::HashSet;

        let mut visited = HashSet::new();
        let mut pdl = vec![(a0, a1)];
        self.fail = false;
        while !self.fail {
            let (d0, d1) = match pdl.pop() {
                Some((a0, a1)) => (self.deref(a0), self.deref(a1)),
                None => break,
            };
            if d0 == d1 {
                continue;
            }
            let cell0 = self.store(d0);
            let cell1 = self.store(d1);
            match (cell0, cell1) {
                (Cell::Ref(_), _) | (_, Cell::Ref(_)) => self.bind(d0, d1),
                (Cell::Con(c0), Cell::Con(c1)) => self.fail = c0 != c1,
                (&Cell::Lis(v0), &Cell::Lis(v1)) => {
                    if v0 == v1 || !visited.insert((v0, v1)) {
                        continue;
                    }
                    pdl.extend(
                        (0..2)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i))),
                    );
                }
                (&Cell::Str(v0), &Cell::Str(v1)) => {
                    if v0 == v1 || !visited.insert((v0, v1)) {
                        continue;
                    }
                    let pi0 = match self.heap[v0] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    let pi1 = match self.heap[v1] {
                        Cell::Fn(ref pi) => pi,
                        _ => unreachable!(),
                    };
                    if pi0 != pi1 {
                        self.fail = true;
                        break;
                    }
                    let n = pi0.arity();
                    pdl.extend(
                        (1..n + 1)
                            .map(|i| (Addr::Heap(v0 + i), Addr::Heap(v1 + i))),
                    );
                }
                _ => {
                    self.fail = true;
                    break;
                }
            }
        }
    }

    // Page 21 of the wambook.
    pub(crate) fn predicate_address(&self, pi: &Pi) -> Option<usize> {
        self.pi_code.get(pi).cloned()
    }

    // Page 114 of the wambook.
    pub(crate) fn trail(&mut self, a: Addr) {
        let hb = Addr::Heap(self.hb);
        let h = Addr::Heap(self.h);
        let b = Addr::Stack(self.b);
        if a < hb || (h < a && a < b) {
            self.trail.push(a);
            self.tr += 1;
        }
    }

    // Page 114 of the wambook.
    pub(crate) fn unwind_trail(&mut self, tr0: usize, tr1: usize) {
        for &a in self.trail[tr0..tr1].iter() {
            match a {
                Addr::Reg(i) => self.registers[i] = Cell::Ref(a),
                Addr::Heap(h) => self.heap[h] = Cell::Ref(a),
                Addr::Stack(i) => {
                    *self.stack[i].cell_mut().unwrap() = Cell::Ref(a);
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
            let a = self.trail[i];
            if a < hb || (h < a && a < b) {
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

#[derive(Debug, Clone)]
pub struct MachineOptions {
    registers: usize,
    streams: HashMap<usize, Stream>,
    alias_stream: HashMap<String, usize>,
}

impl MachineOptions {
    pub fn new() -> MachineOptions {
        MachineOptions {
            registers: 0,
            streams: HashMap::new(),
            alias_stream: HashMap::new(),
        }
    }

    pub fn registers(mut self, number: usize) -> Self {
        self.registers = number;
        self
    }

    pub fn stream_alias<T>(mut self, stream: Stream, alias: T) -> Self
    where
        T: Into<String>,
    {
        let id = self.streams.len();
        self.streams.insert(id, stream);
        self.alias_stream.insert(alias.into(), id);
        self
    }

    pub fn build(self) -> Machine {
        let mut m = Machine::new();
        m.registers = (0..)
            .take(self.registers)
            .map(Addr::Reg)
            .map(Cell::Ref)
            .collect();
        m.streams = self.streams;
        m.alias_stream = self.alias_stream;
        m
    }
}
