#![allow(unused_macros)]

// The naming convention isn't great.
// TODO: Find better name.

macro_rules! impl_from {
    ($type0:ident, $type1:ident, $t0:ty, $t1:ty) => {
        impl From<$t0> for $t1 {
            #[inline]
            fn from(n: $t0) -> $t1 {
                $type0($type1::from(n))
            }
        }
    };
}

macro_rules! impl_from_all {
    ($type0:ident, $type1:ident, $t0:ty, $($t1:ty)+) => {
        $(
            impl_from!($type0, $type1, $t1, $t0);
        )+
    }
}

macro_rules! impl_try_from {
    ($type:ident, $t0:ty, $t1:ty) => {
        impl TryFrom<$t0> for $t1 {
            type Error = ();
            #[inline]
            fn try_from(n: $t0) -> Result<$t1, ()> {
                $type::try_from(n.0).map_err(|_| ())
            }
        }

        impl TryFrom<&$t0> for $t1 {
            type Error = ();
            #[inline]
            fn try_from(n: &$t0) -> Result<$t1, ()> {
                $type::try_from(&n.0).map_err(|_| ())
            }
        }
    };
}

macro_rules! impl_try_from_all {
    ($t0:ty, $($type:ident: $t1:ty)+) => {
        $(
            impl_try_from!($type, $t0, $t1);
        )+
    }
}

macro_rules! impl_to_all {
    ($type:ident, $($method:ident: $out:ty)+) => {
impl $type {
    $(
    pub fn $method(&self) -> Option<$out> {
        self.0.$method()
    }
    )+
}
    }
}

/* Not available for num crate
macro_rules! impl_partial_eq {
    ($t0:ty, $t1:ty) => {
impl PartialEq<$t0> for $t1 {
    #[inline]
    fn eq(&self, other: &$t0) -> bool {
        *self == other.0
    }
}
    }
}

macro_rules! pri_impl_partial_eq {
    ($t0:ty, $t1:ty) => {
impl PartialEq<$t0> for $t1 {
    #[inline]
    fn eq(&self, other: &$t0) -> bool {
        self.0 == *other
    }
}
    }
}
// */

macro_rules! impl_trait_method_op_out_val_val {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<$t0> for $t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: $t0) -> $out {
        $type(self.0 $op rhs.0)
    }
}
    }
}

macro_rules! impl_trait_method_op_out_ref_val {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<&$t0> for $t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: &$t0) -> $out {
        $type(self.0 $op &rhs.0)
    }
}
    }
}

macro_rules! impl_trait_method_op_out_val_ref {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<$t0> for &$t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: $t0) -> $out {
        $type(&self.0 $op rhs.0)
    }
}
    }
}

macro_rules! impl_trait_method_op_val_val {
    ($trait:ident, $method:ident, $op:tt, $t0:ty, $t1:ty) => {
impl $trait<$t0> for $t1 {
    #[inline]
    fn $method(&mut self, rhs: $t0) {
        self.0 $op rhs.0;
    }
}
    }
}

macro_rules! impl_trait_method_op_ref_val {
    ($trait:ident, $method:ident, $op:tt, $t0:ty, $t1:ty) => {
impl $trait<&$t0> for $t1 {
    #[inline]
    fn $method(&mut self, rhs: &$t0) {
        self.0 $op &rhs.0;
    }
}
    }
}

macro_rules! pri_impl_trait_method_op_out_val_val {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<$t0> for $t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: $t0) -> $out {
        $type(self.0 $op rhs)
    }
}
    }
}

macro_rules! pri_impl_trait_method_op_out_ref_val {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<&$t0> for $t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: &$t0) -> $out {
        $type(self.0 $op rhs)
    }
}
    }
}

macro_rules! pri_impl_trait_method_op_out_val_ref {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<$t0> for &$t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: $t0) -> $out {
        $type(&self.0 $op rhs)
    }
}
    }
}

macro_rules! pri_impl_trait_method_op_val_val {
    ($trait:ident, $method:ident, $op:tt, $t0:ty, $t1:ty) => {
impl $trait<$t0> for $t1 {
    #[inline]
    fn $method(&mut self, rhs: $t0) {
        self.0 $op rhs;
    }
}
    }
}

macro_rules! pri_impl_trait_method_op_ref_val {
    ($trait:ident, $method:ident, $op:tt, $t0:ty, $t1:ty) => {
impl $trait<&$t0> for $t1 {
    #[inline]
    fn $method(&mut self, rhs: &$t0) {
        self.0 $op rhs;
    }
}
    }
}

macro_rules! pri2_impl_trait_method_op_out_val_val {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<$t0> for $t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: $t0) -> $out {
        $type(self $op rhs.0)
    }
}
    }
}

macro_rules! pri2_impl_trait_method_op_out_val_ref {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $t1:ty) => {
impl $trait<$t0> for &$t1 {
    type Output = $out;
    #[inline]
    fn $method(self, rhs: $t0) -> $out {
        $type(self $op rhs.0)
    }
}
    }
}

macro_rules! pri_impl_trait_method_op_out_all {
    ($type:ident, $trait:ident, $method:ident, $op:tt, $out:ty, $t0:ty, $($t1:ty)+) => {
        $(
    pri_impl_trait_method_op_out_val_val!($type, $trait, $method, $op, $out, $t1, $t0);
    pri2_impl_trait_method_op_out_val_val!($type, $trait, $method, $op, $out, $t0, $t1);
    pri2_impl_trait_method_op_out_val_ref!($type, $trait, $method, $op, $out, $t0, $t1);
        )+
    }
}

macro_rules! pri_impl_trait_method_op_out_assign_all {
    ($trait:ident, $method:ident, $op:tt, $t0:ty, $($t1:ty)+) => {
        $(
    pri_impl_trait_method_op_val_val!($trait, $method, $op, $t1, $t0);
    //pri_impl_trait_method_op_ref_val!($trait, $method, $op, $t1, $t0);
        )+
    }
}
