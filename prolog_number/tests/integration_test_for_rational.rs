extern crate prolog_number;

use prolog_number::{Integer, Rational};

#[test]
fn numer_denom() {
    let rational = Rational::from((2, 3));
    assert_eq!(*rational.numer(), Integer::from(2));
    assert_eq!(*rational.denom(), Integer::from(3))
}

#[test]
fn recip() {
    let r1 = Rational::from((2, 3));
    let r2 = Rational::from((3, 2));
    assert_eq!(r1.recip(), r2);
    assert_eq!(r2.recip(), r1)
}

#[test]
fn floor() {
    let r1 = Rational::from((2, 3)).floor();
    let r2 = Rational::from((0, 2));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-2, 3)).floor();
    let r2 = Rational::from((-1, 1));
    assert_eq!(r1, r2);
}

#[test]
fn ceil() {
    let r1 = Rational::from((2, 3)).ceil();
    let r2 = Rational::from((1, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-2, 3)).ceil();
    let r2 = Rational::from((-0, 1));
    assert_eq!(r1, r2);
}

#[test]
fn round() {
    let r1 = Rational::from((1, 4)).round();
    let r2 = Rational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((2, 4)).round();
    let r2 = Rational::from((1, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((3, 4)).round();
    let r2 = Rational::from((1, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-1, 4)).round();
    let r2 = Rational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-2, 4)).round();
    let r2 = Rational::from((-1, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-3, 4)).round();
    let r2 = Rational::from((-1, 1));
    assert_eq!(r1, r2);
}

#[test]
fn trunc() {
    let r1 = Rational::from((1, 4)).trunc();
    let r2 = Rational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((2, 4)).trunc();
    let r2 = Rational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((3, 4)).trunc();
    let r2 = Rational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-1, 4)).trunc();
    let r2 = Rational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-2, 4)).trunc();
    let r2 = Rational::from((-0, 1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-3, 4)).trunc();
    let r2 = Rational::from((-0, 1));
    assert_eq!(r1, r2);
}

#[test]
fn fract() {
    let r1 = Rational::from((5, 4)).fract();
    let r2 = Rational::from((1, 4));
    assert_eq!(r1, r2);
    let r1 = Rational::from((6, 4)).fract();
    let r2 = Rational::from((1, 2));
    assert_eq!(r1, r2);
    let r1 = Rational::from((7, 4)).fract();
    let r2 = Rational::from((3, 4));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-5, 4)).fract();
    let r2 = Rational::from((-1, 4));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-6, 4)).fract();
    let r2 = Rational::from((-1, 2));
    assert_eq!(r1, r2);
    let r1 = Rational::from((-7, 4)).fract();
    let r2 = Rational::from((-3, 4));
    assert_eq!(r1, r2);
}

#[test]
fn pow() {
    let r1 = Rational::from((-2, 3)).pow(-3);
    let r2 = Rational::from((-27, 8));
    assert_eq!(r1, r2);
}

#[test]
fn abs() {
    let r1 = Rational::from((-2, 3)).abs();
    let r2 = Rational::from((2, 3));
    assert_eq!(r1, r2);
}

#[test]
fn signum() {
    let r1 = Rational::from((-2, 3)).signum();
    let r2 = Rational::from((1, -1));
    assert_eq!(r1, r2);
    let r1 = Rational::from((2, 3)).signum();
    let r2 = Rational::from((1, 1));
    assert_eq!(r1, r2);
}

/*
#[test]
fn sqrt() {
    let integer = Rational::from(16);
    assert_eq!(integer.sqrt(), Rational::from(4));
}

#[test]
fn from_str() {
    let integer = "12".parse::<Rational>();
    assert_eq!(integer, Ok(Rational::from(12)))
}
// */

//* TODO: Improve the test.

#[test]
fn add() {
    let a = Rational::from(2);
    let b = Rational::from(3);
    assert_eq!(a + b, Rational::from(5));
    let a = Rational::from(-2);
    let b = Rational::from(-3);
    assert_eq!(a + b, Rational::from(-5));
}

#[test]
fn sub() {
    let a = Rational::from(2);
    let b = Rational::from(3);
    assert_eq!(a - b, Rational::from(-1));
    let a = Rational::from(2);
    let b = Rational::from(3);
    assert_eq!(b - a, Rational::from(1));
}

#[test]
fn mul() {
    let a = Rational::from(2);
    let b = Rational::from(3);
    assert_eq!(a * b, Rational::from(6));
    let a = Rational::from(-2);
    let b = Rational::from(-3);
    assert_eq!(a * b, Rational::from(6));
}

#[test]
fn div() {
    let a = Rational::from(2);
    let b = Rational::from(3);
    assert_eq!(a / b, Rational::from((2, 3)));
    let a = Rational::from(2);
    let b = Rational::from(3);
    assert_eq!(b / a, Rational::from((3, 2)));
    let a = Rational::from(-2);
    let b = Rational::from(3);
    assert_eq!(a / b, Rational::from((-2, 3)));
    let a = Rational::from(-2);
    let b = Rational::from(3);
    assert_eq!(b / a, Rational::from((3, -2)));
}
// */
