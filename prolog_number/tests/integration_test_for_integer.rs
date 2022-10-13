extern crate prolog_number;

use prolog_number::Integer;

#[test]
fn from_str_radix() {
    let integer = Integer::from_str_radix("a", 16);
    assert_eq!(integer, Ok(Integer::from(10)))
}

#[test]
fn to_string_radix() {
    let integer = Integer::from(10);
    assert_eq!(integer.to_string_radix(16), "a".to_owned())
}

#[test]
fn bits() {
    let integer = Integer::from(16);
    assert_eq!(integer.bits(), 5)
}

#[test]
fn signum() {
    let integer = Integer::from(-1);
    assert_eq!(integer.signum(), integer);
    let integer = Integer::from(0);
    assert_eq!(integer.signum(), integer);
    let integer = Integer::from(1);
    assert_eq!(integer.signum(), integer);
}

#[test]
fn abs() {
    let integer = Integer::from(-1);
    assert_eq!(integer.abs(), Integer::from(1));
}

#[test]
fn sqrt() {
    let integer = Integer::from(16);
    assert_eq!(integer.sqrt(), Integer::from(4));
}

#[test]
fn gcd() {
    let integer = Integer::from(15);
    assert_eq!(integer.gcd(&Integer::from(21)), Integer::from(3));
}

#[test]
fn lcm() {
    let integer = Integer::from(15);
    assert_eq!(integer.lcm(&Integer::from(21)), Integer::from(105));
}

#[test]
fn is_even() {
    let integer = Integer::from(0);
    assert!(integer.is_even());
    let integer = Integer::from(1);
    assert!(!integer.is_even());
}

#[test]
fn is_odd() {
    let integer = Integer::from(1);
    assert!(integer.is_odd());
    let integer = Integer::from(0);
    assert!(!integer.is_odd());
}

#[test]
fn div_rem() {
    let a = Integer::from(12);
    let b = Integer::from(5);
    assert_eq!(a.div_rem(&b), (Integer::from(2), Integer::from(2)));
    let a = Integer::from(-12);
    let b = Integer::from(5);
    assert_eq!(a.div_rem(&b), (Integer::from(-2), Integer::from(-2)));
    let a = Integer::from(12);
    let b = Integer::from(-5);
    assert_eq!(a.div_rem(&b), (Integer::from(-2), Integer::from(2)));
    let a = Integer::from(-12);
    let b = Integer::from(-5);
    assert_eq!(a.div_rem(&b), (Integer::from(2), Integer::from(-2)));
}

#[test]
fn div_rem_floor() {
    let a = Integer::from(12);
    let b = Integer::from(5);
    assert_eq!(a.div_rem_floor(&b), (Integer::from(2), Integer::from(2)));
    let a = Integer::from(-12);
    let b = Integer::from(5);
    assert_eq!(a.div_rem_floor(&b), (Integer::from(-3), Integer::from(3)));
    let a = Integer::from(12);
    let b = Integer::from(-5);
    assert_eq!(a.div_rem_floor(&b), (Integer::from(-3), Integer::from(-3)));
    let a = Integer::from(-12);
    let b = Integer::from(-5);
    assert_eq!(a.div_rem_floor(&b), (Integer::from(2), Integer::from(-2)));
}

#[test]
fn pow() {
    let integer = Integer::from(2);
    let integer = integer.pow(31);
    assert_eq!(integer, Integer::from((1 << 31) as u32));
    let integer = Integer::from(-2);
    let integer = integer.pow(29);
    assert_eq!(integer, Integer::from(-(1 << 29) as i32));
}

#[test]
fn from_str() {
    let integer = "12".parse::<Integer>();
    assert_eq!(integer, Ok(Integer::from(12)))
}

#[test]
fn add() {
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(a + b, Integer::from(5));
    let a = Integer::from(-2);
    let b = Integer::from(-3);
    assert_eq!(a + b, Integer::from(-5));
}

#[test]
fn sub() {
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(a - b, Integer::from(-1));
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(b - a, Integer::from(1));
}

#[test]
fn mul() {
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(a * b, Integer::from(6));
    let a = Integer::from(-2);
    let b = Integer::from(-3);
    assert_eq!(a * b, Integer::from(6));
}

#[test]
fn div() {
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(a / b, Integer::from(0));
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(b / a, Integer::from(1));
    let a = Integer::from(-2);
    let b = Integer::from(3);
    assert_eq!(a / b, Integer::from(0));
    let a = Integer::from(-2);
    let b = Integer::from(3);
    assert_eq!(b / a, Integer::from(-1));
}

#[test]
fn rem() {
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(a % b, Integer::from(2));
    let a = Integer::from(2);
    let b = Integer::from(3);
    assert_eq!(b % a, Integer::from(1));
    let a = Integer::from(-2);
    let b = Integer::from(3);
    assert_eq!(a % b, Integer::from(-2));
    let a = Integer::from(-2);
    let b = Integer::from(3);
    assert_eq!(b % a, Integer::from(1));
    let a = Integer::from(2);
    let b = Integer::from(-3);
    assert_eq!(a % b, Integer::from(2));
    let a = Integer::from(2);
    let b = Integer::from(-3);
    assert_eq!(b % a, Integer::from(-1));
}
