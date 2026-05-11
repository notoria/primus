use std::cell::UnsafeCell;
use std::cmp::Ordering;
use std::fmt::{self, Debug};
use std::marker::PhantomData;
use std::mem;
use std::ptr;

#[derive(Debug)]
struct Atom<T: Debug>(T);

#[derive(Debug)]
struct Number<T: Debug>(T);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Pi;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PlRational;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PlInteger;

#[derive(Clone, Copy, Hash)]
pub struct Addr(usize);

impl Addr {
    pub fn reg(a0: usize) -> Addr {
        let a = (a0 << 2) >> 2;
        assert!(a0 == a, "Unaddressable");
        Addr((a << 2) | 0)
    }

    pub fn heap(a0: usize) -> Addr {
        let a = (a0 << 2) >> 2;
        assert!(a0 == a, "Unaddressable");
        Addr((a << 2) | 1)
    }

    pub fn stack(a0: usize) -> Addr {
        let a = (a0 << 2) >> 2;
        assert!(a0 == a, "Unaddressable");
        Addr((a << 2) | 2)
    }

    fn pair(&self) -> (usize, usize) {
        let kind = self.0 & 0x03;
        let addr = self.0 >> 2;
        assert!(kind < 0x03, "Invalid address kind");
        (kind, addr)
    }
}

impl Debug for Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, a) = self.pair();
        match kind {
            0 => f.debug_tuple("Reg").field(&a).finish(),
            1 => f.debug_tuple("Heap").field(&a).finish(),
            2 => f.debug_tuple("Stack").field(&a).finish(),
            _ => unreachable!(),
        }
    }
}

impl PartialOrd for Addr {
    fn partial_cmp(&self, other: &Addr) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Addr {
    fn cmp(&self, other: &Addr) -> Ordering {
        self.pair().cmp(&other.pair())
    }
}

impl PartialEq<Addr> for Addr {
    fn eq(&self, other: &Addr) -> bool {
        self.0 == other.0
    }
}

impl Eq for Addr {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    Small,
    Big,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Num {
    Rational,
    Float,
    Int(Size),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Con {
    Num(Num),
    Atom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ref,
    Con(Con),
    Lis,
    Str,
    Fn,
}

#[derive(Clone, Copy)]
union Data {
    addr: Addr,
    int: isize,
    // float: OrderedFloat<f64>,
    float: f64,
    ptr: *const (),
}

#[derive(Clone, Copy)]
pub(crate) struct Cell {
    kind: Kind,
    mask: u8,
    data: Data,
}

impl Debug for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        unsafe {
            match self.kind {
                Kind::Ref => {
                    f.debug_tuple("Ref").field(&self.data.addr).finish()
                }
                Kind::Con(Con::Num(Num::Rational)) => {
                    let rational = &*(self.data.ptr as *const PlRational);
                    f.debug_tuple("Con").field(&Number(rational)).finish()
                }
                Kind::Con(Con::Num(Num::Float)) => {
                    let _ = ();
                    f.debug_tuple("Con")
                        .field(&Number(&self.data.float))
                        .finish()
                }
                Kind::Con(Con::Num(Num::Int(Size::Small))) => {
                    f.debug_tuple("Con").field(&Number(&self.data.int)).finish()
                }
                Kind::Con(Con::Num(Num::Int(Size::Big))) => {
                    let integer = &*(self.data.ptr as *const PlInteger);
                    f.debug_tuple("Con").field(&Number(integer)).finish()
                }
                Kind::Con(Con::Atom) => {
                    let atom = &*(self.data.ptr as *const &str);
                    f.debug_tuple("Con").field(&Atom(atom)).finish()
                }
                Kind::Lis => {
                    f.debug_tuple("Lis").field(&self.data.int).finish()
                }
                Kind::Str => {
                    f.debug_tuple("Str").field(&self.data.int).finish()
                }
                Kind::Fn => {
                    let pi = &*(self.data.ptr as *const Pi);
                    f.debug_tuple("Fn").field(pi).finish()
                }
            }
        }
    }
}

impl PartialEq<Cell> for Cell {
    fn eq(&self, other: &Cell) -> bool {
        self.kind == other.kind
            && unsafe {
                match self.kind {
                    Kind::Ref => self.data.addr == other.data.addr,
                    Kind::Con(Con::Num(Num::Rational)) => {
                        ptr::eq(self.data.ptr, other.data.ptr)
                    }
                    Kind::Con(Con::Num(Num::Float)) => {
                        self.data.float == other.data.float
                    }
                    Kind::Con(Con::Num(Num::Int(Size::Small))) => {
                        self.data.int == other.data.int
                    }
                    Kind::Con(Con::Num(Num::Int(Size::Big))) => {
                        ptr::eq(self.data.ptr, other.data.ptr)
                    }
                    Kind::Con(Con::Atom) => {
                        ptr::eq(self.data.ptr, other.data.ptr)
                    }
                    Kind::Lis => self.data.int == other.data.int,
                    Kind::Str => self.data.int == other.data.int,
                    Kind::Fn => ptr::eq(self.data.ptr, other.data.ptr),
                }
            }
    }
}

impl Eq for Cell {}

impl Cell {
    fn new(kind: Kind, data: Data) -> Cell {
        let mask = 0;
        Cell { kind, mask, data }
    }
}

#[derive(Clone, Copy)]
pub struct LCell<'a> {
    cell: &'a Cell,
    // phantom: PhantomData<&'a Cell>,
}

impl<'a> LCell<'a> {
    fn new(cell: &'a Cell) -> LCell<'a> {
        // let phantom = PhantomData;
        // LCell { cell, phantom }
        LCell { cell }
    }
}

impl<'a> Debug for LCell<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Cell").field(&self.cell).finish()
        // self.cell.fmt(f)
    }
}

fn main() {
    let mut mem = Vec::new();
    let addr = Addr::reg(usize::MAX >> 2);
    let cell = Cell::new(Kind::Ref, Data { addr });
    println!("{:?}", cell);
    mem.push(UnsafeCell::new("hello".to_owned().into_boxed_str()));
    let ptr = mem[0].get() as *const ();
    let cell = Cell::new(Kind::Con(Con::Atom), Data { ptr });
    println!("{:?}", cell);
    let lcell = LCell::new(&cell);
    println!("{:?}", lcell);
    // drop(cell);
    let cell =
        Cell::new(Kind::Con(Con::Num(Num::Int(Size::Small))), Data { int: 1 });
    println!("{:?}", cell);
    println!("size: {}", mem::size_of::<Kind>());
    println!("cell: {}", mem::size_of::<Cell>());
}
