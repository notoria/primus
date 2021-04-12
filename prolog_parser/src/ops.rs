use crate::ast::{Atom, Fixity, Priority, Specifier};
use crate::interner::{Interner, Sym};

use std::collections::HashMap;

pub type Ops<'sym> = HashMap<(Sym<'sym>, Fixity), (Priority, Specifier)>;

pub fn default_ops<'sym>(interner: &'sym Interner<'sym>) -> Ops<'sym> {
    let mut ops = Ops::new();

    ops.insert(
        (interner.intern(Atom::from(":-")), Fixity::In),
        (1200, Specifier::XFX),
    );
    ops.insert(
        (interner.intern(Atom::from(":-")), Fixity::Pre),
        (1200, Specifier::FX),
    );
    ops.insert(
        (interner.intern(Atom::from("?-")), Fixity::Pre),
        (1200, Specifier::FX),
    );
    ops.insert(
        (interner.intern(Atom::from(",")), Fixity::In),
        (1000, Specifier::XFY),
    );

    ops
}
