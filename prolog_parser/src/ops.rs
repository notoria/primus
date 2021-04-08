use crate::ast::{Atom, Fixity, Priority, Specifier};
use crate::interner::{Interner, Sym};

use std::collections::HashMap;

pub type Ops = HashMap<(Sym, Fixity), (Priority, Specifier)>;

pub fn default_ops(interner: &mut Interner) -> Ops {
    let mut ops = Ops::new();

    ops.insert(
        (interner.get_or_intern(Atom::from(":-")), Fixity::In),
        (1200, Specifier::XFX),
    );
    ops.insert(
        (interner.get_or_intern(Atom::from(":-")), Fixity::Pre),
        (1200, Specifier::FX),
    );
    ops.insert(
        (interner.get_or_intern(Atom::from("?-")), Fixity::Pre),
        (1200, Specifier::FX),
    );
    ops.insert(
        (interner.get_or_intern(Atom::from(",")), Fixity::In),
        (1000, Specifier::XFY),
    );

    ops
}
