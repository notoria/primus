use crate::ast::{Atom, Priority, Specifier};

use std::collections::HashMap;

pub type Ops = HashMap<Atom, Vec<(Priority, Specifier)>>;

pub fn default_ops() -> Ops {
    let mut ops = Ops::new();

    let entry = ops.entry(Atom::from(":-")).or_insert(Vec::new());
    entry.push((1200, Specifier::XFX));
    entry.push((1200, Specifier::FX));
    ops.entry(Atom::from("?-"))
        .or_insert(Vec::new())
        .push((1200, Specifier::FX));
    ops.entry(Atom::from(","))
        .or_insert(Vec::new())
        .push((1000, Specifier::XFY));

    ops
}
