extern crate prolog_integer;

use prolog_integer::PInteger;

#[test]
fn from_str_radix() {
    let integer = PInteger::from_str_radix("a", 16);
    assert_eq!(integer, Ok(PInteger::from(10)))
}

#[test]
fn to_string_radix() {
    let integer = PInteger::from(10);
    assert_eq!(integer.to_string_radix(16), "a".to_owned())
}

#[test]
fn bits() {
    let integer = PInteger::from(16);
    assert_eq!(integer.bits(), 5)
}

#[test]
fn signum() {
    let integer = PInteger::from(-1);
    assert_eq!(integer.signum(), integer);
    let integer = PInteger::from(0);
    assert_eq!(integer.signum(), integer);
    let integer = PInteger::from(1);
    assert_eq!(integer.signum(), integer);
}

#[test]
fn abs() {
    let integer = PInteger::from(-1);
    assert_eq!(integer.abs(), PInteger::from(1));
}

#[test]
fn sqrt() {
    let integer = PInteger::from(16);
    assert_eq!(integer.sqrt(), PInteger::from(4));
}

#[test]
fn gcd() {
    let integer = PInteger::from(15);
    assert_eq!(integer.gcd(&PInteger::from(21)), PInteger::from(3));
}

#[test]
fn lcm() {
    let integer = PInteger::from(15);
    assert_eq!(integer.lcm(&PInteger::from(21)), PInteger::from(105));
}

#[test]
fn is_even() {
    let integer = PInteger::from(0);
    assert!(integer.is_even());
    let integer = PInteger::from(1);
    assert!(!integer.is_even());
}

#[test]
fn is_odd() {
    let integer = PInteger::from(1);
    assert!(integer.is_odd());
    let integer = PInteger::from(0);
    assert!(!integer.is_odd());
}

#[test]
fn div_rem() {
    let a = PInteger::from(12);
    let b = PInteger::from(5);
    assert_eq!(a.div_rem(&b), (PInteger::from(2), PInteger::from(2)));
    let a = PInteger::from(-12);
    let b = PInteger::from(5);
    assert_eq!(a.div_rem(&b), (PInteger::from(-2), PInteger::from(-2)));
    let a = PInteger::from(12);
    let b = PInteger::from(-5);
    assert_eq!(a.div_rem(&b), (PInteger::from(-2), PInteger::from(2)));
    let a = PInteger::from(-12);
    let b = PInteger::from(-5);
    assert_eq!(a.div_rem(&b), (PInteger::from(2), PInteger::from(-2)));
}

#[test]
fn div_rem_floor() {
    let a = PInteger::from(12);
    let b = PInteger::from(5);
    assert_eq!(a.div_rem_floor(&b), (PInteger::from(2), PInteger::from(2)));
    let a = PInteger::from(-12);
    let b = PInteger::from(5);
    assert_eq!(a.div_rem_floor(&b), (PInteger::from(-3), PInteger::from(3)));
    let a = PInteger::from(12);
    let b = PInteger::from(-5);
    assert_eq!(
        a.div_rem_floor(&b),
        (PInteger::from(-3), PInteger::from(-3))
    );
    let a = PInteger::from(-12);
    let b = PInteger::from(-5);
    assert_eq!(a.div_rem_floor(&b), (PInteger::from(2), PInteger::from(-2)));
}

#[test]
fn pow() {
    let integer = PInteger::from(2);
    let integer = integer.pow(31);
    assert_eq!(integer, PInteger::from((1 << 31) as u32));
    let integer = PInteger::from(-2);
    let integer = integer.pow(29);
    assert_eq!(integer, PInteger::from(-(1 << 29) as i32));
}

#[test]
fn from_str() {
    let integer = "12".parse::<PInteger>();
    assert_eq!(integer, Ok(PInteger::from(12)))
}

#[test]
fn add() {
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(a + b, PInteger::from(5));
    let a = PInteger::from(-2);
    let b = PInteger::from(-3);
    assert_eq!(a + b, PInteger::from(-5));
}

#[test]
fn sub() {
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(a - b, PInteger::from(-1));
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(b - a, PInteger::from(1));
}

#[test]
fn mul() {
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(a * b, PInteger::from(6));
    let a = PInteger::from(-2);
    let b = PInteger::from(-3);
    assert_eq!(a * b, PInteger::from(6));
}

#[test]
fn div() {
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(a / b, PInteger::from(0));
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(b / a, PInteger::from(1));
    let a = PInteger::from(-2);
    let b = PInteger::from(3);
    assert_eq!(a / b, PInteger::from(0));
    let a = PInteger::from(-2);
    let b = PInteger::from(3);
    assert_eq!(b / a, PInteger::from(-1));
}

#[test]
fn rem() {
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(a % b, PInteger::from(2));
    let a = PInteger::from(2);
    let b = PInteger::from(3);
    assert_eq!(b % a, PInteger::from(1));
    let a = PInteger::from(-2);
    let b = PInteger::from(3);
    assert_eq!(a % b, PInteger::from(-2));
    let a = PInteger::from(-2);
    let b = PInteger::from(3);
    assert_eq!(b % a, PInteger::from(1));
    let a = PInteger::from(2);
    let b = PInteger::from(-3);
    assert_eq!(a % b, PInteger::from(2));
    let a = PInteger::from(2);
    let b = PInteger::from(-3);
    assert_eq!(b % a, PInteger::from(-1));
}
