use std::convert::TryFrom;
use std::fmt;
use std::fmt::{Debug, Display};
use std::ops::Neg;
use std::ops::{Add, Div, Mul, Sub};
use std::ops::{AddAssign, DivAssign, MulAssign, SubAssign};

use crate::pinteger::PInteger;

#[cfg(feature = "num_wrapper")]
use num_rational::BigRational as Rational;
#[cfg(feature = "num_wrapper")]
use num_traits::ToPrimitive;

#[cfg(feature = "rug_wrapper")]
use rug::Rational;

#[repr(transparent)]
#[derive(Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct PRational(Rational);

impl Debug for PRational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for PRational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl PRational {
    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn numer(&self) -> &PInteger {
        unsafe {
            //mem::transmute(self.0.numer())
            // Source: https://doc.rust-lang.org/nomicon/other-reprs.html
            &*(self.0.numer() as *const _ as *const PInteger)
        }
    }

    #[cfg(any(feature = "num_wrapper", feature = "rug_wrapper"))]
    #[inline]
    pub fn denom(&self) -> &PInteger {
        unsafe {
            //mem::transmute(self.0.denom())
            // Source: https://doc.rust-lang.org/nomicon/other-reprs.html
            &*(self.0.denom() as *const _ as *const PInteger)
        }
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn recip(&self) -> PRational {
        PRational(self.0.recip())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn recip(&self) -> PRational {
        PRational(self.0.clone().recip())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn floor(&self) -> PRational {
        PRational(self.0.floor())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn floor(&self) -> PRational {
        let mut n = self.0.clone();
        n.floor_mut();
        PRational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn ceil(&self) -> PRational {
        PRational(self.0.ceil())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn ceil(&self) -> PRational {
        let mut n = self.0.clone();
        n.ceil_mut();
        PRational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn round(&self) -> PRational {
        PRational(self.0.round())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn round(&self) -> PRational {
        let mut n = self.0.clone();
        n.round_mut();
        PRational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn trunc(&self) -> PRational {
        PRational(self.0.trunc())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn trunc(&self) -> PRational {
        let mut n = self.0.clone();
        n.trunc_mut();
        PRational(n)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn fract(&self) -> PRational {
        PRational(self.0.fract())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn fract(&self) -> PRational {
        PRational(<(Rational, _)>::from(self.0.fract_trunc_ref()).0)
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn pow(self, exponent: i32) -> PRational {
        PRational(self.0.pow(exponent))
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn pow(self, exponent: i32) -> PRational {
        use rug::ops::Pow;

        PRational(self.0.pow(exponent))
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn abs(&self) -> PRational {
        use num_traits::sign::Signed;

        PRational(self.0.abs())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn abs(&self) -> PRational {
        PRational(self.0.clone().abs())
    }

    #[cfg(feature = "num_wrapper")]
    #[inline]
    pub fn signum(&self) -> PRational {
        use num_traits::sign::Signed;

        PRational(self.0.signum())
    }

    #[cfg(feature = "rug_wrapper")]
    #[inline]
    pub fn signum(&self) -> PRational {
        PRational(Rational::from(self.0.signum_ref()))
    }
}

impl From<PRational> for (PInteger, PInteger) {
    #[cfg(feature = "num_wrapper")]
    fn from(r: PRational) -> (PInteger, PInteger) {
        let (numer, denom) = r.0.into();
        (PInteger(numer), PInteger(denom))
    }

    #[cfg(feature = "rug_wrapper")]
    fn from(r: PRational) -> (PInteger, PInteger) {
        let (numer, denom) = r.0.into_numer_denom();
        (PInteger(numer), PInteger(denom))
    }
}

impl<T> From<T> for PRational
where
    PInteger: From<T>,
{
    fn from(n: T) -> PRational {
        PRational(Rational::from(PInteger::from(n).0))
    }
}

impl<T, U> From<(T, U)> for PRational
where
    PInteger: From<T>,
    PInteger: From<U>,
{
    fn from(n: (T, U)) -> PRational {
        PRational(Rational::from((
            PInteger::from(n.0).0,
            PInteger::from(n.1).0,
        )))
    }
}

#[cfg(feature = "num_wrapper")]
impl TryFrom<f32> for PRational {
    type Error = ();

    #[inline]
    fn try_from(f: f32) -> Result<PRational, ()> {
        match Rational::from_float(f) {
            Some(r) => Ok(PRational(r)),
            None => Err(()),
        }
    }
}

#[cfg(feature = "num_wrapper")]
impl TryFrom<f64> for PRational {
    type Error = ();

    #[inline]
    fn try_from(f: f64) -> Result<PRational, ()> {
        match Rational::from_float(f) {
            Some(r) => Ok(PRational(r)),
            None => Err(()),
        }
    }
}

#[cfg(feature = "rug_wrapper")]
impl TryFrom<f32> for PRational {
    type Error = ();

    #[inline]
    fn try_from(f: f32) -> Result<PRational, ()> {
        match Rational::try_from(f) {
            Ok(r) => Ok(PRational(r)),
            Err(_) => Err(()),
        }
    }
}

#[cfg(feature = "rug_wrapper")]
impl TryFrom<f64> for PRational {
    type Error = ();

    #[inline]
    fn try_from(f: f64) -> Result<PRational, ()> {
        match Rational::try_from(f) {
            Ok(r) => Ok(PRational(r)),
            Err(_) => Err(()),
        }
    }
}

//impl_to_all!(PRational, to_i8:i8 to_i16:i16 to_i32:i32 to_i64:i64 to_isize:isize);
//impl_to_all!(PRational, to_u8:u8 to_u16:u16 to_u32:u32 to_u64:u64 to_usize:usize);
#[cfg(feature = "num_wrapper")]
impl_to_all!(PRational, to_f32:f32 to_f64:f64);
#[cfg(feature = "rug_wrapper")]
impl PRational {
    #[inline]
    pub fn to_f32(&self) -> Option<f32> {
        Some(self.0.to_f32())
    }

    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(self.0.to_f64())
    }
}

impl Neg for PRational {
    type Output = PRational;

    #[inline]
    fn neg(self) -> PRational {
        PRational(-self.0)
    }
}

impl Neg for &PRational {
    type Output = PRational;

    #[inline]
    fn neg(self) -> PRational {
        PRational(-self.0.clone())
    }
}

impl_trait_method_op_out_val_val!(PRational, Add, add, +, PRational, PRational, PRational);
impl_trait_method_op_out_ref_val!(PRational, Add, add, +, PRational, PRational, PRational);
impl_trait_method_op_out_val_ref!(PRational, Add, add, +, PRational, PRational, PRational);
impl_trait_method_op_out_val_val!(PRational, Add, add, +, PRational, PInteger, PRational);
impl_trait_method_op_out_ref_val!(PRational, Add, add, +, PRational, PInteger, PRational);
//impl_trait_method_op_out_val_ref!(PRational, Add, add, +, PRational, PInteger, PRational);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, PRational, PRational);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, PRational, PRational);
impl_trait_method_op_val_val!(AddAssign, add_assign, +=, PInteger, PRational);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, PInteger, PRational);

impl_trait_method_op_out_val_val!(PRational, Sub, sub, -, PRational, PRational, PRational);
impl_trait_method_op_out_ref_val!(PRational, Sub, sub, -, PRational, PRational, PRational);
impl_trait_method_op_out_val_ref!(PRational, Sub, sub, -, PRational, PRational, PRational);
impl_trait_method_op_out_val_val!(PRational, Sub, sub, -, PRational, PInteger, PRational);
impl_trait_method_op_out_ref_val!(PRational, Sub, sub, -, PRational, PInteger, PRational);
//impl_trait_method_op_out_val_ref!(PRational, Sub, sub, -, PRational, PInteger, PRational);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, PRational, PRational);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, PRational, PRational);
impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, PInteger, PRational);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, PInteger, PRational);

impl_trait_method_op_out_val_val!(PRational, Mul, mul, *, PRational, PRational, PRational);
impl_trait_method_op_out_ref_val!(PRational, Mul, mul, *, PRational, PRational, PRational);
impl_trait_method_op_out_val_ref!(PRational, Mul, mul, *, PRational, PRational, PRational);
impl_trait_method_op_out_val_val!(PRational, Mul, mul, *, PRational, PInteger, PRational);
impl_trait_method_op_out_ref_val!(PRational, Mul, mul, *, PRational, PInteger, PRational);
//impl_trait_method_op_out_val_ref!(PRational, Mul, mul, *, PRational, PInteger, PRational);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, PRational, PRational);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, PRational, PRational);
impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, PInteger, PRational);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, PInteger, PRational);

impl_trait_method_op_out_val_val!(PRational, Div, div, /, PRational, PRational, PRational);
impl_trait_method_op_out_ref_val!(PRational, Div, div, /, PRational, PRational, PRational);
impl_trait_method_op_out_val_ref!(PRational, Div, div, /, PRational, PRational, PRational);
impl_trait_method_op_out_val_val!(PRational, Div, div, /, PRational, PInteger, PRational);
impl_trait_method_op_out_ref_val!(PRational, Div, div, /, PRational, PInteger, PRational);
//impl_trait_method_op_out_val_ref!(PRational, Div, div, /, PRational, PInteger, PRational);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, PRational, PRational);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, PRational, PRational);
impl_trait_method_op_val_val!(DivAssign, div_assign, /=, PInteger, PRational);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, PInteger, PRational);

/*
impl_trait_method_op_out_val_val!(PRational, Rem, rem, %, PRational, PRational, PRational);
impl_trait_method_op_out_ref_val!(PRational, Rem, rem, %, PRational, PRational, PRational);
impl_trait_method_op_out_val_ref!(PRational, Rem, rem, %, PRational, PRational, PRational);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, PRational, PRational);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, PRational, PRational);
// */
