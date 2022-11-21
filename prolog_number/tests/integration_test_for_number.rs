extern crate prolog_number;

use prolog_number::{Error, Integer, Number, Rational};

#[test]
fn cmp() {
    let n0 = Number::Ratio(Rational::from(1));
    let n1 = Number::try_from(1f64).unwrap();
    let n2 = Number::from(1);
    let n3 = Number::Int(Integer::from(1));
    let n4 = Number::Int(Integer::from(2));

    assert!(n0 < n1);
    assert!(n0 < n2);
    assert!(n0 < n3);

    assert!(n1 < n2);
    assert!(n1 < n3);

    assert!(n2 == n3);
    assert!(n2 < n4);

    // Reverse
    assert!(!(n0 >= n1));
    assert!(!(n0 >= n2));
    assert!(!(n0 >= n3));

    assert!(!(n1 >= n2));
    assert!(!(n1 >= n3));

    assert!(!(n2 != n3));
    assert!(!(n2 >= n4));
}

// TODO: Implement more tests.
#[test]
fn ops() {
    let r = Number::Ratio(Rational::from((1, 2)));
    let f = Number::try_from(1f64).unwrap();
    let n = Number::from(1);

    let r2 = Number::Ratio(Rational::from((3, 2)));
    let f2 = Number::try_from(2f64).unwrap();
    let n2 = Number::from(2);

    assert!((r.clone() + &n).unwrap() == r2);
    // assert!((r.clone() + &r).unwrap() == r2);
    assert!((f.clone() + &f).unwrap() == f2);
    assert!((n.clone() + &n).unwrap() == n2);

    let big = n2.power(Number::from(Integer::from(2048))).unwrap();
    assert_eq!((big.clone() / &f), Err(Error::FloatOverflow));
    // assert!((big.clone() / &f) == Err(Error::FloatOverflow));
}
