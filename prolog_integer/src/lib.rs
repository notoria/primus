#[cfg(feature = "num_wrapper")]
extern crate num_bigint;
#[cfg(feature = "num_wrapper")]
extern crate num_integer;
#[cfg(feature = "num_wrapper")]
extern crate num_rational;
#[cfg(feature = "num_wrapper")]
extern crate num_traits;
#[cfg(feature = "rug_wrapper")]
extern crate rug;

#[macro_use]
mod macros;
pub mod pinteger;
pub mod prational;

pub use pinteger::PInteger;
pub use prational::PRational;
