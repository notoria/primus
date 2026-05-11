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


pub(crate) type Mask = u8;
// #[repr(transparent)]
// pub(crate) struct Mask(u8);

pub type Atom = Box<str>;

// Raw Cell.
#[derive(Clone, Copy)]
pub(crate) enum Cell {
    Ref(Mask, Addr),
    Frac(Mask, *const pl::Rational),
    Real(Mask, OrderedFloat<f64>), // Not real.
    Tiny(Mask, isize), // SmallInt.
    Huge(Mask, *const pl::Integer), // LargeInt.
    Atom(Mask, *const Atom),
    Lis(Mask, usize),
    Str(Mask, usize),
    Fn(Mask, *const Pi),
}
