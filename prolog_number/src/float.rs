use crate::ll;

use std::fmt::{self, Debug, Display};
use std::ops::Neg;
// use std::ops::{Add, Div, Mul, Rem, Sub};
// use std::ops::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};

#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Float(pub(crate) ll::Float);

impl Debug for Float {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for Float {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<T: Into<ll::Float>> From<T> for Float {
    fn from(t: T) -> Float {
        Float(t.into())
    }
}

impl Float {
    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(*self.0)
    }
}

impl Neg for Float {
    type Output = Float;

    fn neg(self) -> Self::Output {
        Float(ll::Float::from(-self.0))
    }
}

impl Neg for &Float {
    type Output = Float;

    fn neg(self) -> Self::Output {
        Float(ll::Float::from(-self.0))
    }
}

/*
impl_trait_method_op_out_val_val!(Float, Add, add, +, Float, Float, Float);
impl_trait_method_op_out_ref_val!(Float, Add, add, +, Float, Float, Float);
impl_trait_method_op_out_val_ref!(Float, Add, add, +, Float, Float, Float);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, Float, Float);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, Float, Float);

impl_trait_method_op_out_val_val!(Float, Sub, sub, -, Float, Float, Float);
impl_trait_method_op_out_ref_val!(Float, Sub, sub, -, Float, Float, Float);
impl_trait_method_op_out_val_ref!(Float, Sub, sub, -, Float, Float, Float);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, Float, Float);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, Float, Float);

impl_trait_method_op_out_val_val!(Float, Mul, mul, *, Float, Float, Float);
impl_trait_method_op_out_ref_val!(Float, Mul, mul, *, Float, Float, Float);
impl_trait_method_op_out_val_ref!(Float, Mul, mul, *, Float, Float, Float);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, Float, Float);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, Float, Float);

impl_trait_method_op_out_val_val!(Float, Div, div, /, Float, Float, Float);
impl_trait_method_op_out_ref_val!(Float, Div, div, /, Float, Float, Float);
impl_trait_method_op_out_val_ref!(Float, Div, div, /, Float, Float, Float);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, Float, Float);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, Float, Float);

impl_trait_method_op_out_val_val!(Float, Rem, rem, %, Float, Float, Float);
impl_trait_method_op_out_ref_val!(Float, Rem, rem, %, Float, Float, Float);
impl_trait_method_op_out_val_ref!(Float, Rem, rem, %, Float, Float, Float);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, Float, Float);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, Float, Float);
// */
