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

mod ll;
#[macro_use]
mod macros;
pub mod integer;
pub mod number;
pub mod rational;

pub use integer::Integer;
pub use number::{Error, Number};
pub use ordered_float::OrderedFloat;
pub use rational::Rational;
