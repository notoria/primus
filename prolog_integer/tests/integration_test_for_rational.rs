extern crate prolog_integer;

use prolog_integer::{PInteger, PRational};

#[test]
fn numer_denom() {
    let rational = PRational::from((2, 3));
    assert_eq!(*rational.numer(), PInteger::from(2));
    assert_eq!(*rational.denom(), PInteger::from(3))
}

#[test]
fn recip() {
    let r1 = PRational::from((2, 3));
    let r2 = PRational::from((3, 2));
    assert_eq!(r1.recip(), r2);
    assert_eq!(r2.recip(), r1)
}

#[test]
fn floor() {
    let r1 = PRational::from((2, 3)).floor();
    let r2 = PRational::from((0, 2));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-2, 3)).floor();
    let r2 = PRational::from((-1, 1));
    assert_eq!(r1, r2);
}

#[test]
fn ceil() {
    let r1 = PRational::from((2, 3)).ceil();
    let r2 = PRational::from((1, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-2, 3)).ceil();
    let r2 = PRational::from((-0, 1));
    assert_eq!(r1, r2);
}

#[test]
fn round() {
    let r1 = PRational::from((1, 4)).round();
    let r2 = PRational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((2, 4)).round();
    let r2 = PRational::from((1, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((3, 4)).round();
    let r2 = PRational::from((1, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-1, 4)).round();
    let r2 = PRational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-2, 4)).round();
    let r2 = PRational::from((-1, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-3, 4)).round();
    let r2 = PRational::from((-1, 1));
    assert_eq!(r1, r2);
}

#[test]
fn trunc() {
    let r1 = PRational::from((1, 4)).trunc();
    let r2 = PRational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((2, 4)).trunc();
    let r2 = PRational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((3, 4)).trunc();
    let r2 = PRational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-1, 4)).trunc();
    let r2 = PRational::from((0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-2, 4)).trunc();
    let r2 = PRational::from((-0, 1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-3, 4)).trunc();
    let r2 = PRational::from((-0, 1));
    assert_eq!(r1, r2);
}

#[test]
fn fract() {
    let r1 = PRational::from((5, 4)).fract();
    let r2 = PRational::from((1, 4));
    assert_eq!(r1, r2);
    let r1 = PRational::from((6, 4)).fract();
    let r2 = PRational::from((1, 2));
    assert_eq!(r1, r2);
    let r1 = PRational::from((7, 4)).fract();
    let r2 = PRational::from((3, 4));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-5, 4)).fract();
    let r2 = PRational::from((-1, 4));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-6, 4)).fract();
    let r2 = PRational::from((-1, 2));
    assert_eq!(r1, r2);
    let r1 = PRational::from((-7, 4)).fract();
    let r2 = PRational::from((-3, 4));
    assert_eq!(r1, r2);
}

#[test]
fn pow() {
    let r1 = PRational::from((-2, 3)).pow(-3);
    let r2 = PRational::from((-27, 8));
    assert_eq!(r1, r2);
}

#[test]
fn abs() {
    let r1 = PRational::from((-2, 3)).abs();
    let r2 = PRational::from((2, 3));
    assert_eq!(r1, r2);
}

#[test]
fn signum() {
    let r1 = PRational::from((-2, 3)).signum();
    let r2 = PRational::from((1, -1));
    assert_eq!(r1, r2);
    let r1 = PRational::from((2, 3)).signum();
    let r2 = PRational::from((1, 1));
    assert_eq!(r1, r2);
}

/*
#[test]
fn sqrt() {
    let integer = PRational::from(16);
    assert_eq!(integer.sqrt(), PRational::from(4));
}

#[test]
fn from_str() {
    let integer = "12".parse::<PRational>();
    assert_eq!(integer, Ok(PRational::from(12)))
}
// */

//* TODO: Improve the test.

#[test]
fn add() {
    let a = PRational::from(2);
    let b = PRational::from(3);
    assert_eq!(a + b, PRational::from(5));
    let a = PRational::from(-2);
    let b = PRational::from(-3);
    assert_eq!(a + b, PRational::from(-5));
}

#[test]
fn sub() {
    let a = PRational::from(2);
    let b = PRational::from(3);
    assert_eq!(a - b, PRational::from(-1));
    let a = PRational::from(2);
    let b = PRational::from(3);
    assert_eq!(b - a, PRational::from(1));
}

#[test]
fn mul() {
    let a = PRational::from(2);
    let b = PRational::from(3);
    assert_eq!(a * b, PRational::from(6));
    let a = PRational::from(-2);
    let b = PRational::from(-3);
    assert_eq!(a * b, PRational::from(6));
}

#[test]
fn div() {
    let a = PRational::from(2);
    let b = PRational::from(3);
    assert_eq!(a / b, PRational::from((2, 3)));
    let a = PRational::from(2);
    let b = PRational::from(3);
    assert_eq!(b / a, PRational::from((3, 2)));
    let a = PRational::from(-2);
    let b = PRational::from(3);
    assert_eq!(a / b, PRational::from((-2, 3)));
    let a = PRational::from(-2);
    let b = PRational::from(3);
    assert_eq!(b / a, PRational::from((3, -2)));
}
// */
