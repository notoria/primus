#![allow(dead_code)]
use crate::machine;

// Page 28 of wambook.
// This is the `environment frame`.
#[derive(Debug, Clone)]
pub struct AndFrame<'sym> {
    pub ce: usize,
    pub cp: usize,
    pub n: usize,
    pub variables: Vec<machine::Cell<'sym>>,
}

// Page 37 of wambook.
// This is the `choice point frame`.
#[derive(Debug, Clone)]
pub struct OrFrame<'sym> {
    pub n: usize,
    pub args: Vec<machine::Cell<'sym>>, // Argument registers.
    pub ce: usize,
    pub cp: usize,
    pub b: usize,
    pub bp: usize, // Next clause.
    pub tr: usize,
    pub h: usize,
}

#[derive(Debug, Clone)]
pub enum Frame<'sym> {
    And(AndFrame<'sym>),
    Or(OrFrame<'sym>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cell<'sym> {
    B, // Tag.
    E, // Tag.
    Num(usize),
    Cell(machine::Cell<'sym>),
}

impl<'sym> Cell<'sym> {
    pub fn cell(&self) -> Option<&machine::Cell<'sym>> {
        match self {
            Cell::Cell(cell) => Some(cell),
            _ => None,
        }
    }

    pub fn cell_mut(&mut self) -> Option<&mut machine::Cell<'sym>> {
        match self {
            Cell::Cell(cell) => Some(cell),
            _ => None,
        }
    }

    pub fn num(&self) -> Option<usize> {
        match self {
            Cell::Num(num) => Some(*num),
            _ => None,
        }
    }

    pub fn num_mut(&mut self) -> Option<&mut usize> {
        match self {
            Cell::Num(num) => Some(num),
            _ => None,
        }
    }
}
