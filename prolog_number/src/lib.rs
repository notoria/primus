#[cfg(feature = "num_wrapper")]
extern crate num_bigint;
#[cfg(feature = "num_wrapper")]
extern crate num_integer;
#[cfg(feature = "num_wrapper")]
extern crate num_rational;
#[cfg(feature = "num_wrapper")]
extern crate num_traits;
extern crate ordered_float;
#[cfg(feature = "rug_wrapper")]
extern crate rug;
extern crate ryu;

#[macro_use]
mod macros;
pub mod number;
pub mod pinteger;
pub mod prational;

pub use number::{Error, Number};
pub use ordered_float::OrderedFloat;
pub use pinteger::PInteger;
pub use prational::PRational;
