use std::iter::Peek;
// use std::iter::Iterator;

#[derive(Debug, Clone)]
pub struct Peekable<I: Iterator> {
    iter: I,
    peeked: Vec<I::Item>,
}

impl<I: Iterator> Peekable<I> {
    fn peek(&mut self, i: usize) -> Option<&I::Item> {
        if i < self.peeked.len() {
            self.peeked.iter().rev().nth(i)
        } else {
            while self.peeked.len() < i {
                match self.iter.next() {
                    Some(v) => self.peeked.push(v),
                    None => return None,
                }
            }
            self.peeked.last()
        }
    }
}

impl<I: Iterator> Iterator for Peekable<I> {
    type Item = I::Item;

    #[inline]
    fn next(&mut self) -> {
        if self.peeked.is_empty() {
            self.iter.next()
        } else {
            self.peeked.pop()
        }
    }

    #[inline]
    fn count(mut self) -> usize {
        self.peeked.len() + self.iter.count()
    }

    /*
    #[inline]
    fn nth(&mut self, n: usize) -> Option<I::Item> {
        if n < self.peeked.len() {
            self.peeked.into_iter().rev().nth(n)
        } else {
            let len = self.peeked.len();
            self.peeked.clear();
            self.iter.nth(n - len)
        }
    }
    // */
}
