use ordered_float::OrderedFloat;

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Traits.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub(crate) mod traits {
    #[cfg(feature = "num_wrapper")]
    pub(crate) use num_integer::Integer as _;
    #[cfg(feature = "num_wrapper")]
    pub(crate) use num_traits::{
        FromPrimitive, Num, One, Signed, ToPrimitive, Zero,
    };

    #[cfg(feature = "rug_wrapper")]
    pub(crate) use rug::ops::Pow;
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Float.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub(crate) type Float = OrderedFloat<f64>;

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Integer.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#[cfg(feature = "num_wrapper")]
pub(crate) use num_bigint::BigInt as Integer;

#[cfg(feature = "rug_wrapper")]
pub(crate) use rug::Integer;

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Rational.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#[cfg(feature = "num_wrapper")]
pub(crate) use num_rational::BigRational as Rational;

#[cfg(feature = "rug_wrapper")]
pub(crate) use rug::Rational;
