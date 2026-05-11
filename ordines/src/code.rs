#![allow(dead_code)]
use crate::instructions::Instr;
use crate::machine::Machine;

use std::fmt::{self, Debug};

#[derive(Clone, Copy)]
pub enum Addr {
    At(usize),
    // Fn(fn(&mut Machine)),
    Fn(for<'a> fn(&'a mut Machine)),
}

impl Debug for Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Addr::At(p) => f.debug_tuple("At").field(p).finish(),
            Addr::Fn(g) => {
                let ptr = (*g) as *const ();
                f.debug_tuple("Fn").field(&ptr).finish()
            }
        }
    }
}

pub type Code = Vec<Instr>;
