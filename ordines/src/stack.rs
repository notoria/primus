#![allow(dead_code)]
use crate::machine;

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    B, // Tag.
    E, // Tag.
    Num(usize),
    Cell(machine::Cell),
}

impl Cell {
    pub fn cell(&self) -> Option<&machine::Cell> {
        match self {
            Cell::Cell(cell) => Some(cell),
            _ => None,
        }
    }

    pub fn cell_mut(&mut self) -> Option<&mut machine::Cell> {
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
