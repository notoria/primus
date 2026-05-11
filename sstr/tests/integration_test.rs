extern crate sstr;

use sstr::SStr;

#[test]
fn eq() {
    let s = "str";
    let ss = SStr::from(s);
    assert!(ss == *s);
    assert!(*s == ss);
    assert!(ss == s);
    assert!(s == ss);
}

use std::collections::HashSet;

#[test]
fn set() {
    let mut set = HashSet::new();
    set.insert(SStr::from("a"));
    set.insert(SStr::from(String::from("b")));
    assert!(set.len() == 2)
}

#[test]
fn len() {
    let short = "aaaaaaaaaaaaaaa";
    let s0 = SStr::from(short);
    println!("short: {} {:?}", s0, s0);
    assert!(s0.len() == short.len());
    let long = "aaaaaaaaaaaaaaaa";
    let s1 = SStr::from(long);
    println!("long: {} {:?}", s1, s1);
    assert!(s1.len() == long.len());
}

#[test]
fn range() {
    let world = String::from("world!");
    let s0 = SStr::from("hello world!");
    let s1 = SStr::from(&s0.as_str()[6..]);
    println!("s0: {} {:?}", s0, s0);
    println!("s1: {} {:?}", s1, s1);
    assert!(s1 == world.as_str());
}
