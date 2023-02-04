use crate::ll;
use crate::ll::traits::*;

use std::fmt::{self, Debug, Display};
use std::ops::{Add, Div, Mul, Rem, Sub};
use std::ops::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};
use std::ops::{BitAnd, BitOr, BitXor};
use std::ops::{BitAndAssign, BitOrAssign, BitXorAssign};
use std::ops::{Neg, Not};
use std::ops::{Shl, Shr};
use std::ops::{ShlAssign, ShrAssign};
use std::str::FromStr;

#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Integer(pub(crate) ll::Integer);

impl Debug for Integer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for Integer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Integer {
    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn try_from_f32(f: f32) -> Result<Integer, f32> {
        match ll::Integer::from_f32(f) {
            Some(int) => Ok(Integer(int)),
            None => Err(f),
        }
    }

    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn try_from_f64(f: f64) -> Result<Integer, f64> {
        match ll::Integer::from_f64(f) {
            Some(int) => Ok(Integer(int)),
            None => Err(f),
        }
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn from_str_radix(string: &str, radix: u32) -> Result<Integer, &str> {
        match ll::Integer::from_str_radix(string, radix) {
            Ok(result) => Ok(Integer(result)),
            Err(_) => Err(string),
        }
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn from_str_radix(string: &str, radix: u32) -> Result<Integer, &str> {
        match ll::Integer::from_str_radix(string, radix.try_into().unwrap()) {
            Ok(result) => Ok(Integer(result)),
            Err(_) => Err(string),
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
    pub fn signum(&self) -> Integer {
        Integer(self.0.signum())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn signum(&self) -> Integer {
        Integer(self.0.clone().signum())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn abs(&self) -> Integer {
        Integer(self.0.abs())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn abs(&self) -> Integer {
        Integer(self.0.clone().abs())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn sqrt(&self) -> Integer {
        Integer(self.0.sqrt())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn sqrt(&self) -> Integer {
        Integer(ll::Integer::from(self.0.sqrt_ref()))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn gcd(&self, other: &Integer) -> Integer {
        Integer(self.0.gcd(&other.0))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn gcd(&self, other: &Integer) -> Integer {
        Integer(ll::Integer::from(self.0.gcd_ref(&other.0)))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn lcm(&self, other: &Integer) -> Integer {
        Integer(self.0.lcm(&other.0))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn lcm(&self, other: &Integer) -> Integer {
        Integer(ll::Integer::from(self.0.lcm_ref(&other.0)))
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
    pub fn div_rem(&self, other: &Integer) -> (Integer, Integer) {
        let (q, r) = num_integer::div_rem(self.0.clone(), other.0.clone());
        (Integer(q), Integer(r))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn div_rem(&self, other: &Integer) -> (Integer, Integer) {
        let (q, r) =
            <(ll::Integer, ll::Integer)>::from(self.0.div_rem_ref(&other.0));
        (Integer(q), Integer(r))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn div_rem_ceil(&self, other: &Integer) -> (Integer, Integer) {
        let (mut q, mut r) =
            num_integer::div_mod_floor(self.0.clone(), other.0.clone());
        if !r.is_zero() {
            q += ll::Integer::one();
            r -= &other.0;
        }
        (Integer(q), Integer(r))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn div_rem_ceil(&self, other: &Integer) -> (Integer, Integer) {
        let (q, r) = <(ll::Integer, ll::Integer)>::from(
            self.0.div_rem_ceil_ref(&other.0),
        );
        (Integer(q), Integer(r))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn div_rem_floor(&self, other: &Integer) -> (Integer, Integer) {
        let (q, r) =
            num_integer::div_mod_floor(self.0.clone(), other.0.clone());
        (Integer(q), Integer(r))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn div_rem_floor(&self, other: &Integer) -> (Integer, Integer) {
        let (q, r) = <(ll::Integer, ll::Integer)>::from(
            self.0.div_rem_floor_ref(&other.0),
        );
        (Integer(q), Integer(r))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn pow(self, exponent: u32) -> Integer {
        Integer(self.0.pow(exponent))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn pow(self, exponent: u32) -> Integer {
        Integer(self.0.pow(exponent))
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

impl FromStr for Integer {
    type Err = ();

    #[inline]
    fn from_str(s: &str) -> Result<Integer, ()> {
        match s.parse::<ll::Integer>() {
            Ok(n) => Ok(Integer(n)),
            Err(_) => Err(()),
        }
    }
}

impl_from_all!(Integer, ll::Integer, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
impl_try_from_all!(Integer, i8:i8 i16:i16 i32:i32 i64:i64 isize:isize);
impl_try_from_all!(Integer, u8:u8 u16:u16 u32:u32 u64:u64 usize:usize);

impl_to_all!(Integer, to_i8:i8 to_i16:i16 to_i32:i32 to_i64:i64 to_isize:isize);
impl_to_all!(Integer, to_u8:u8 to_u16:u16 to_u32:u32 to_u64:u64 to_usize:usize);
//#[cfg(feature = "num_wrapper")]
//impl_to_all!(Integer, to_f32:f32 to_f64:f64);
#[cfg(feature = "num_wrapper")]
impl Integer {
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
impl Integer {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        Some(self.0.to_f32())
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(self.0.to_f64())
    }
}

// impl_partial_eq!(Integer, u8);
// pri_impl_partial_eq!(u8, Integer);

impl Neg for Integer {
    type Output = Integer;

    #[inline]
    fn neg(self) -> Integer {
        Integer(-self.0)
    }
}

impl Neg for &Integer {
    type Output = Integer;

    #[inline]
    fn neg(self) -> Integer {
        Integer(-self.0.clone())
    }
}

impl Not for Integer {
    type Output = Integer;

    #[inline]
    fn not(self) -> Integer {
        Integer(!self.0)
    }
}

impl Not for &Integer {
    type Output = Integer;

    #[inline]
    fn not(self) -> Integer {
        Integer(!self.0.clone())
    }
}

/* Interesting, less macros, but less control.
impl<T> Add<T> for Integer
where
    T: Add<Int, Output = Int>,
{
    type Output = Integer;

    fn add(self, rhs: T) -> Integer {
        Integer(self.0 + rhs)
    }
}
// */

/* This is possible anyway.
impl<T> Add<Integer> for T
where
    Int: Add<T, Output = Int>,
{
    type Output = Integer;

    fn add(self, rhs: Integer) -> Integer {
        Integer(self + rhs.0)
    }
}
// */

impl_trait_method_op_out_val_val!(Integer, Add, add, +, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Add, add, +, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Add, add, +, Integer, Integer, Integer);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, Integer, Integer);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, Sub, sub, -, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Sub, sub, -, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Sub, sub, -, Integer, Integer, Integer);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, Integer, Integer);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, Mul, mul, *, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Mul, mul, *, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Mul, mul, *, Integer, Integer, Integer);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, Integer, Integer);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, Div, div, /, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Div, div, /, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Div, div, /, Integer, Integer, Integer);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, Integer, Integer);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, Rem, rem, %, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Rem, rem, %, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Rem, rem, %, Integer, Integer, Integer);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, Integer, Integer);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, BitAnd, bitand, &, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, BitAnd, bitand, &, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, BitAnd, bitand, &, Integer, Integer, Integer);

impl_trait_method_op_val_val!(BitAndAssign, bitand_assign, &=, Integer, Integer);
impl_trait_method_op_ref_val!(BitAndAssign, bitand_assign, &=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, BitOr, bitor, |, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, BitOr, bitor, |, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, BitOr, bitor, |, Integer, Integer, Integer);

impl_trait_method_op_val_val!(BitOrAssign, bitor_assign, |=, Integer, Integer);
impl_trait_method_op_ref_val!(BitOrAssign, bitor_assign, |=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, BitXor, bitxor, ^, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, BitXor, bitxor, ^, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, BitXor, bitxor, ^, Integer, Integer, Integer);

impl_trait_method_op_val_val!(BitXorAssign, bitxor_assign, ^=, Integer, Integer);
impl_trait_method_op_ref_val!(BitXorAssign, bitxor_assign, ^=, Integer, Integer);

/*
impl_trait_method_op_out_val_val!(Integer, Shl, shl, <<, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Shl, shl, <<, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Shl, shl, <<, Integer, Integer, Integer);

impl_trait_method_op_val_val!(ShlAssign, shl_assign, <<=, Integer, Integer);
impl_trait_method_op_ref_val!(ShlAssign, shl_assign, <<=, Integer, Integer);

impl_trait_method_op_out_val_val!(Integer, Shr, shr, >>, Integer, Integer, Integer);
impl_trait_method_op_out_ref_val!(Integer, Shr, shr, >>, Integer, Integer, Integer);
impl_trait_method_op_out_val_ref!(Integer, Shr, shr, >>, Integer, Integer, Integer);

impl_trait_method_op_val_val!(ShrAssign, shr_assign, >>=, Integer, Integer);
impl_trait_method_op_ref_val!(ShrAssign, shr_assign, >>=, Integer, Integer);
// */

pri_impl_trait_method_op_out_val_val!(Integer, Shl, shl, <<, Integer, usize, Integer);
pri_impl_trait_method_op_out_ref_val!(Integer, Shl, shl, <<, Integer, usize, Integer);
//pri_impl_trait_method_op_out_val_ref!(Integer, Shl, shl, <<, Integer, usize, Integer);

pri_impl_trait_method_op_val_val!(ShlAssign, shl_assign, <<=, usize, Integer);
pri_impl_trait_method_op_ref_val!(ShlAssign, shl_assign, <<=, usize, Integer);

pri_impl_trait_method_op_out_val_val!(Integer, Shr, shr, >>, Integer, usize, Integer);
pri_impl_trait_method_op_out_ref_val!(Integer, Shr, shr, >>, Integer, usize, Integer);
//pri_impl_trait_method_op_out_val_ref!(Integer, Shr, shr, >>, Integer, usize, Integer);

pri_impl_trait_method_op_val_val!(ShrAssign, shr_assign, >>=, usize, Integer);
pri_impl_trait_method_op_ref_val!(ShrAssign, shr_assign, >>=, usize, Integer);

// Rust Primitives

pri_impl_trait_method_op_out_all!(Integer, Add, add, +, Integer, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(AddAssign, add_assign, +=, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Integer, Sub, sub, -, Integer, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(SubAssign, sub_assign, -=, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Integer, Mul, mul, *, Integer, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(MulAssign, mul_assign, *=, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Integer, Div, div, /, Integer, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(DivAssign, div_assign, /=, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

pri_impl_trait_method_op_out_all!(Integer, Rem, rem, %, Integer, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
pri_impl_trait_method_op_out_assign_all!(RemAssign, rem_assign, %=, Integer, i8 i16 i32 i64 isize u8 u16 u32 u64 usize);
