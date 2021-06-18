#[cfg(feature = "rug_wrapper")]
use std::convert::TryInto;
use std::convert::TryFrom;
use std::fmt;
use std::fmt::{Debug, Display};
use std::ops::{Add, Div, Mul, Rem, Sub};
use std::ops::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};
use std::ops::{BitAnd, BitOr, BitXor};
use std::ops::{BitAndAssign, BitOrAssign, BitXorAssign};
use std::ops::{Neg, Not};
use std::ops::{Shl, Shr};
use std::ops::{ShlAssign, ShrAssign};
use std::str::FromStr;

#[cfg(feature = "num_wrapper")]
use num_bigint::BigInt as Int;
#[cfg(feature = "num_wrapper")]
use num_integer::Integer;
#[cfg(feature = "num_wrapper")]
use num_traits::{FromPrimitive, Num, ToPrimitive};

#[cfg(feature = "rug_wrapper")]
use rug::Integer as Int;

#[repr(transparent)]
#[derive(Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct PInteger(pub(crate) Int);

impl Debug for PInteger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for PInteger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PInteger {
    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn try_from_f32(f: f32) -> Result<PInteger, f32> {
        match Int::from_f32(f) {
            Some(int) => Ok(PInteger(int)),
            None => Err(f),
        }
    }

    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn try_from_f64(f: f64) -> Result<PInteger, f64> {
        match Int::from_f64(f) {
            Some(int) => Ok(PInteger(int)),
            None => Err(f),
        }
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn from_str_radix(string: &str, radix: u32) -> Result<PInteger, ()> {
        match Int::from_str_radix(string, radix) {
            Ok(result) => Ok(PInteger(result)),
            Err(_) => Err(()),
        }
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn from_str_radix(string: &str, radix: u32) -> Result<PInteger, ()> {
        match Int::from_str_radix(string, radix.try_into().unwrap()) {
            Ok(result) => Ok(PInteger(result)),
            Err(_) => Err(()),
        }
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn to_string_radix(&self, radix: u32) -> String {
        self.0.to_str_radix(radix)
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn to_string_radix(&self, radix: u32) -> String {
        self.0.to_string_radix(radix.try_into().unwrap())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn bits(&self) -> u64 {
        self.0.bits()
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn bits(&self) -> u64 {
        self.0.significant_bits() as u64
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn bit(&self, bit: u64) -> bool {
        self.0.bit(bit)
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn bit(&self, bit: u64) -> bool {
        self.0.get_bit(bit.try_into().unwrap())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        self.0.set_bit(bit, value)
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        let _ = self.0.set_bit(bit.try_into().unwrap(), value);
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn signum(&self) -> PInteger {
        use num_traits::Signed;

        PInteger(self.0.signum())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn signum(&self) -> PInteger {
        PInteger(self.0.clone().signum())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn abs(&self) -> PInteger {
        use num_traits::Signed;

        PInteger(self.0.abs())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn abs(&self) -> PInteger {
        PInteger(self.0.clone().abs())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn sqrt(&self) -> PInteger {
        PInteger(self.0.sqrt())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn sqrt(&self) -> PInteger {
        PInteger(Int::from(self.0.sqrt_ref()))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn gcd(&self, other: &PInteger) -> PInteger {
        PInteger(self.0.gcd(&other.0))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn gcd(&self, other: &PInteger) -> PInteger {
        PInteger(Int::from(self.0.gcd_ref(&other.0)))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn lcm(&self, other: &PInteger) -> PInteger {
        PInteger(self.0.lcm(&other.0))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn lcm(&self, other: &PInteger) -> PInteger {
        PInteger(Int::from(self.0.lcm_ref(&other.0)))
    }

    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn is_even(&self) -> bool {
        self.0.is_even()
    }

    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn is_odd(&self) -> bool {
        self.0.is_odd()
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn div_rem(&self, other: &PInteger) -> (PInteger, PInteger) {
        let (q, r) = num_integer::div_rem(self.0.clone(), other.0.clone());
        (PInteger(q), PInteger(r))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn div_rem(&self, other: &PInteger) -> (PInteger, PInteger) {
        let (q, r) = <(Int, Int)>::from(self.0.div_rem_ref(&other.0));
        (PInteger(q), PInteger(r))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn div_rem_floor(&self, other: &PInteger) -> (PInteger, PInteger) {
        let (q, r) =
            num_integer::div_mod_floor(self.0.clone(), other.0.clone());
        (PInteger(q), PInteger(r))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn div_rem_floor(&self, other: &PInteger) -> (PInteger, PInteger) {
        let (q, r) = <(Int, Int)>::from(self.0.div_rem_floor_ref(&other.0));
        (PInteger(q), PInteger(r))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn pow(self, exponent: u32) -> PInteger {
        PInteger(self.0.pow(exponent))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn pow(self, exponent: u32) -> PInteger {
        use rug::ops::Pow;

        PInteger(self.0.pow(exponent))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn count_ones(&self) -> Option<u64> {
        Some(self.0.magnitude().count_ones())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn count_ones(&self) -> Option<u64> {
        match self.0.count_ones() {
            Some(count) => Some(count as u64),
            None => None,
        }
    }
}

impl FromStr for PInteger {
    type Err = ();

    #[inline]
    fn from_str(s: &str) -> Result<PInteger, ()> {
        match s.parse::<Int>() {
            Ok(n) => Ok(PInteger(n)),
            Err(_) => Err(()),
        }
    }
}

impl_from_all!(PInteger, Int, PInteger, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
impl_try_from_all!(PInteger, i8:i8 i16:i16 i32:i32 i64:i64 isize:isize);
impl_try_from_all!(PInteger, u8:u8 u16:u16 u32:u32 u64:u64 usize:usize);

impl_to_all!(PInteger, to_i8:i8 to_i16:i16 to_i32:i32 to_i64:i64 to_isize:isize);
impl_to_all!(PInteger, to_u8:u8 to_u16:u16 to_u32:u32 to_u64:u64 to_usize:usize);
//#[cfg(feature = "num_wrapper")]
//impl_to_all!(PInteger, to_f32:f32 to_f64:f64);
#[cfg(feature = "num_wrapper")]
impl PInteger {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        self.0.to_f32()
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        self.0.to_f64()
    }
}

#[cfg(feature = "rug_wrapper")]
impl PInteger {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        Some(self.0.to_f32())
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(self.0.to_f64())
    }
}

// impl_partial_eq!(PInteger, u8);
// pri_impl_partial_eq!(u8, PInteger);

impl Neg for PInteger {
    type Output = PInteger;

    #[inline]
    fn neg(self) -> PInteger {
        PInteger(-self.0)
    }
}

impl Neg for &PInteger {
    type Output = PInteger;

    #[inline]
    fn neg(self) -> PInteger {
        PInteger(-self.0.clone())
    }
}

impl Not for PInteger {
    type Output = PInteger;

    #[inline]
    fn not(self) -> PInteger {
        PInteger(!self.0)
    }
}

impl Not for &PInteger {
    type Output = PInteger;

    #[inline]
    fn not(self) -> PInteger {
        PInteger(!self.0.clone())
    }
}

/* Interesting, less macros, but less control.
impl<T> Add<T> for PInteger
where
    T: Add<Int, Output = Int>,
{
    type Output = PInteger;

    fn add(self, rhs: T) -> PInteger {
        PInteger(self.0 + rhs)
    }
}
// */

/* This is possible anyway.
impl<T> Add<PInteger> for T
where
    Int: Add<T, Output = Int>,
{
    type Output = PInteger;

    fn add(self, rhs: PInteger) -> PInteger {
        PInteger(self + rhs.0)
    }
}
// */

impl_trait_method_op_out_val_val!(PInteger, Add, add, +, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Add, add, +, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Add, add, +, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, PInteger, PInteger);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, Sub, sub, -, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Sub, sub, -, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Sub, sub, -, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, PInteger, PInteger);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, Mul, mul, *, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Mul, mul, *, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Mul, mul, *, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, PInteger, PInteger);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, Div, div, /, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Div, div, /, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Div, div, /, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, PInteger, PInteger);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, Rem, rem, %, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Rem, rem, %, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Rem, rem, %, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, PInteger, PInteger);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, BitAnd, bitand, &, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, BitAnd, bitand, &, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, BitAnd, bitand, &, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(BitAndAssign, bitand_assign, &=, PInteger, PInteger);
impl_trait_method_op_ref_val!(BitAndAssign, bitand_assign, &=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, BitOr, bitor, |, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, BitOr, bitor, |, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, BitOr, bitor, |, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(BitOrAssign, bitor_assign, |=, PInteger, PInteger);
impl_trait_method_op_ref_val!(BitOrAssign, bitor_assign, |=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, BitXor, bitxor, ^, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, BitXor, bitxor, ^, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, BitXor, bitxor, ^, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(BitXorAssign, bitxor_assign, ^=, PInteger, PInteger);
impl_trait_method_op_ref_val!(BitXorAssign, bitxor_assign, ^=, PInteger, PInteger);

/*
impl_trait_method_op_out_val_val!(PInteger, Shl, shl, <<, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Shl, shl, <<, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Shl, shl, <<, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(ShlAssign, shl_assign, <<=, PInteger, PInteger);
impl_trait_method_op_ref_val!(ShlAssign, shl_assign, <<=, PInteger, PInteger);

impl_trait_method_op_out_val_val!(PInteger, Shr, shr, >>, PInteger, PInteger, PInteger);
impl_trait_method_op_out_ref_val!(PInteger, Shr, shr, >>, PInteger, PInteger, PInteger);
impl_trait_method_op_out_val_ref!(PInteger, Shr, shr, >>, PInteger, PInteger, PInteger);

impl_trait_method_op_val_val!(ShrAssign, shr_assign, >>=, PInteger, PInteger);
impl_trait_method_op_ref_val!(ShrAssign, shr_assign, >>=, PInteger, PInteger);
// */

pri_impl_trait_method_op_out_val_val!(PInteger, Shl, shl, <<, PInteger, u32, PInteger);
pri_impl_trait_method_op_out_ref_val!(PInteger, Shl, shl, <<, PInteger, u32, PInteger);
//pri_impl_trait_method_op_out_val_ref!(PInteger, Shl, shl, <<, PInteger, u32, PInteger);

pri_impl_trait_method_op_val_val!(ShlAssign, shl_assign, <<=, u32, PInteger);
pri_impl_trait_method_op_ref_val!(ShlAssign, shl_assign, <<=, u32, PInteger);

pri_impl_trait_method_op_out_val_val!(PInteger, Shr, shr, >>, PInteger, u32, PInteger);
pri_impl_trait_method_op_out_ref_val!(PInteger, Shr, shr, >>, PInteger, u32, PInteger);
//pri_impl_trait_method_op_out_val_ref!(PInteger, Shr, shr, >>, PInteger, u32, PInteger);

pri_impl_trait_method_op_val_val!(ShrAssign, shr_assign, >>=, u32, PInteger);
pri_impl_trait_method_op_ref_val!(ShrAssign, shr_assign, >>=, u32, PInteger);

// Rust Primitives

pri_impl_trait_method_op_out_all!(PInteger, Add, add, +, PInteger, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);
pri_impl_trait_method_op_out_assign_all!(AddAssign, add_assign, +=, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);

pri_impl_trait_method_op_out_all!(PInteger, Sub, sub, -, PInteger, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);
pri_impl_trait_method_op_out_assign_all!(SubAssign, sub_assign, -=, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);

pri_impl_trait_method_op_out_all!(PInteger, Mul, mul, *, PInteger, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);
pri_impl_trait_method_op_out_assign_all!(MulAssign, mul_assign, *=, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);

pri_impl_trait_method_op_out_all!(PInteger, Div, div, /, PInteger, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);
pri_impl_trait_method_op_out_assign_all!(DivAssign, div_assign, /=, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);

pri_impl_trait_method_op_out_all!(PInteger, Rem, rem, %, PInteger, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);
pri_impl_trait_method_op_out_assign_all!(RemAssign, rem_assign, %=, PInteger, i8 i16 i32 i64 u8 u16 u32 u64);
