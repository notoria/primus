use crate::machine;

// Page 28 of wambook.
// This is the `environment`.
#[derive(Debug, Clone)]
pub struct Frame<'sym> {
    pub ce: usize,
    pub cp: usize,
    pub n: usize,
    pub variables: Vec<machine::Cell<'sym>>,
}
