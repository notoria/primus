use crate::integer::Integer;
use crate::ll;
use crate::ll::traits::*;

use std::fmt::{self, Debug, Display};
use std::ops::Neg;
use std::ops::{Add, Div, Mul, Sub};
use std::ops::{AddAssign, DivAssign, MulAssign, SubAssign};

#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rational(pub(crate) ll::Rational);

impl Debug for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Rational {
    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn numer(&self) -> &Integer {
        unsafe {
            //mem::transmute(self.0.numer())
            // Source: https://doc.rust-lang.org/nomicon/other-reprs.html
            &*(self.0.numer() as *const _ as *const Integer)
        }
    }

    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn denom(&self) -> &Integer {
        unsafe {
            //mem::transmute(self.0.denom())
            // Source: https://doc.rust-lang.org/nomicon/other-reprs.html
            &*(self.0.denom() as *const _ as *const Integer)
        }
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn recip(&self) -> Rational {
        Rational(self.0.recip())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn recip(&self) -> Rational {
        Rational(self.0.clone().recip())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn floor(&self) -> Rational {
        Rational(self.0.floor())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn floor(&self) -> Rational {
        let mut n = self.0.clone();
        n.floor_mut();
        Rational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn ceil(&self) -> Rational {
        Rational(self.0.ceil())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn ceil(&self) -> Rational {
        let mut n = self.0.clone();
        n.ceil_mut();
        Rational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn round(&self) -> Rational {
        Rational(self.0.round())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn round(&self) -> Rational {
        let mut n = self.0.clone();
        n.round_mut();
        Rational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn trunc(&self) -> Rational {
        Rational(self.0.trunc())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn trunc(&self) -> Rational {
        let mut n = self.0.clone();
        n.trunc_mut();
        Rational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn fract(&self) -> Rational {
        Rational(self.0.fract())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn fract(&self) -> Rational {
        Rational(<(ll::Rational, _)>::from(self.0.fract_trunc_ref()).0)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn pow(self, exponent: i32) -> Rational {
        Rational(self.0.pow(exponent))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn pow(self, exponent: i32) -> Rational {
        Rational(self.0.pow(exponent))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn abs(&self) -> Rational {
        Rational(self.0.abs())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn abs(&self) -> Rational {
        Rational(self.0.clone().abs())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn signum(&self) -> Rational {
        Rational(self.0.signum())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn signum(&self) -> Rational {
        Rational(ll::Rational::from(self.0.signum_ref()))
    }
}

impl From<Rational> for (Integer, Integer) {
    #[cfg(feature = "num_wrapper")]
    fn from(r: Rational) -> (Integer, Integer) {
        let (numer, denom) = r.0.into();
        (Integer(numer), Integer(denom))
    }

    #[cfg(feature = "rug_wrapper")]
    fn from(r: Rational) -> (Integer, Integer) {
        let (numer, denom) = r.0.into_numer_denom();
        (Integer(numer), Integer(denom))
    }
}

impl<T> From<T> for Rational
where
    Integer: From<T>,
{
    fn from(n: T) -> Rational {
        Rational(ll::Rational::from(Integer::from(n).0))
    }
}

impl<T, U> From<(T, U)> for Rational
where
    Integer: From<T>,
    Integer: From<U>,
{
    fn from(n: (T, U)) -> Rational {
        Rational(ll::Rational::from((
            Integer::from(n.0).0,
            Integer::from(n.1).0,
        )))
    }
}

#[cfg(feature = "num_wrapper")]
impl TryFrom<f32> for Rational {
    type Error = ();

    #[inline]
    fn try_from(f: f32) -> Result<Rational, ()> {
        match ll::Rational::from_float(f) {
            Some(r) => Ok(Rational(r)),
            None => Err(()),
        }
    }
}

#[cfg(feature = "num_wrapper")]
impl TryFrom<f64> for Rational {
    type Error = ();

    #[inline]
    fn try_from(f: f64) -> Result<Rational, ()> {
        match ll::Rational::from_float(f) {
            Some(r) => Ok(Rational(r)),
            None => Err(()),
        }
    }
}

#[cfg(feature = "rug_wrapper")]
impl TryFrom<f32> for Rational {
    type Error = ();

    #[inline]
    fn try_from(f: f32) -> Result<Rational, ()> {
        match ll::Rational::try_from(f) {
            Ok(r) => Ok(Rational(r)),
            Err(_) => Err(()),
        }
    }
}

#[cfg(feature = "rug_wrapper")]
impl TryFrom<f64> for Rational {
    type Error = ();

    #[inline]
    fn try_from(f: f64) -> Result<Rational, ()> {
        match ll::Rational::try_from(f) {
            Ok(r) => Ok(Rational(r)),
            Err(_) => Err(()),
        }
    }
}

//impl_to_all!(Rational, to_i8:i8 to_i16:i16 to_i32:i32 to_i64:i64 to_isize:isize);
//impl_to_all!(Rational, to_u8:u8 to_u16:u16 to_u32:u32 to_u64:u64 to_usize:usize);
#[cfg(feature = "num_wrapper")]
impl_to_all!(Rational, to_f32:f32 to_f64:f64);
#[cfg(feature = "rug_wrapper")]
impl Rational {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        Some(self.0.to_f32())
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(self.0.to_f64())
    }
}

impl Neg for Rational {
    type Output = Rational;

    #[inline]
    fn neg(self) -> Rational {
        Rational(-self.0)
    }
}

impl Neg for &Rational {
    type Output = Rational;

    #[inline]
    fn neg(self) -> Rational {
        Rational(-self.0.clone())
    }
}

impl_trait_method_op_out_val_val!(Rational, Add, add, +, Rational, Rational, Rational);
impl_trait_method_op_out_ref_val!(Rational, Add, add, +, Rational, Rational, Rational);
impl_trait_method_op_out_val_ref!(Rational, Add, add, +, Rational, Rational, Rational);
impl_trait_method_op_out_val_val!(Rational, Add, add, +, Rational, Integer, Rational);
impl_trait_method_op_out_ref_val!(Rational, Add, add, +, Rational, Integer, Rational);
//impl_trait_method_op_out_val_ref!(Rational, Add, add, +, Rational, Integer, Rational);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, Rational, Rational);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, Rational, Rational);
impl_trait_method_op_val_val!(AddAssign, add_assign, +=, Integer, Rational);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, Integer, Rational);

impl_trait_method_op_out_val_val!(Rational, Sub, sub, -, Rational, Rational, Rational);
impl_trait_method_op_out_ref_val!(Rational, Sub, sub, -, Rational, Rational, Rational);
impl_trait_method_op_out_val_ref!(Rational, Sub, sub, -, Rational, Rational, Rational);
impl_trait_method_op_out_val_val!(Rational, Sub, sub, -, Rational, Integer, Rational);
impl_trait_method_op_out_ref_val!(Rational, Sub, sub, -, Rational, Integer, Rational);
//impl_trait_method_op_out_val_ref!(Rational, Sub, sub, -, Rational, Integer, Rational);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, Rational, Rational);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, Rational, Rational);
impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, Integer, Rational);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, Integer, Rational);

impl_trait_method_op_out_val_val!(Rational, Mul, mul, *, Rational, Rational, Rational);
impl_trait_method_op_out_ref_val!(Rational, Mul, mul, *, Rational, Rational, Rational);
impl_trait_method_op_out_val_ref!(Rational, Mul, mul, *, Rational, Rational, Rational);
impl_trait_method_op_out_val_val!(Rational, Mul, mul, *, Rational, Integer, Rational);
impl_trait_method_op_out_ref_val!(Rational, Mul, mul, *, Rational, Integer, Rational);
//impl_trait_method_op_out_val_ref!(Rational, Mul, mul, *, Rational, Integer, Rational);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, Rational, Rational);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, Rational, Rational);
impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, Integer, Rational);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, Integer, Rational);

impl_trait_method_op_out_val_val!(Rational, Div, div, /, Rational, Rational, Rational);
impl_trait_method_op_out_ref_val!(Rational, Div, div, /, Rational, Rational, Rational);
impl_trait_method_op_out_val_ref!(Rational, Div, div, /, Rational, Rational, Rational);
impl_trait_method_op_out_val_val!(Rational, Div, div, /, Rational, Integer, Rational);
impl_trait_method_op_out_ref_val!(Rational, Div, div, /, Rational, Integer, Rational);
//impl_trait_method_op_out_val_ref!(Rational, Div, div, /, Rational, Integer, Rational);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, Rational, Rational);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, Rational, Rational);
impl_trait_method_op_val_val!(DivAssign, div_assign, /=, Integer, Rational);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, Integer, Rational);

/*
impl_trait_method_op_out_val_val!(Rational, Rem, rem, %, Rational, Rational, Rational);
impl_trait_method_op_out_ref_val!(Rational, Rem, rem, %, Rational, Rational, Rational);
impl_trait_method_op_out_val_ref!(Rational, Rem, rem, %, Rational, Rational, Rational);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, Rational, Rational);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, Rational, Rational);
// */
