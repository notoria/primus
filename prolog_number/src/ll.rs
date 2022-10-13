/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Traits.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub(crate) mod traits {
    #[cfg(feature = "num_wrapper")]
    pub(crate) use num_integer::Integer as _;
    #[cfg(feature = "num_wrapper")]
    pub(crate) use num_traits::{FromPrimitive, Num, Signed, ToPrimitive};

    #[cfg(feature = "rug_wrapper")]
    pub(crate) use rug::ops::Pow;
}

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
