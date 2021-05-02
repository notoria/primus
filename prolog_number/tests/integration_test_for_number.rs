extern crate prolog_number;

use prolog_number::{Number, PInteger, PRational};

use std::rc::Rc;


#[test]
fn cmp() {
    let n0 = Number::from(1f64);
    let n1 = Number::Ratio(Rc::new(PRational::from(1)));
    let n2 = Number::from(1);
    let n3 = Number::Int(Rc::new(PInteger::from(1)));
    let n4 = Number::Int(Rc::new(PInteger::from(2)));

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
