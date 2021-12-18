extern crate prolog;

use prolog::{Atom, Lexer, Num, Number, Stream, Token, Var};

use std::iter;

#[test]
fn lexer() {
    let input = [
        // "a",
        // "A",
        // "_",
        // "2",
        // "0.1",
        // "\"hello\"",
        // "\"\"",
        " (", "(", ")", "[", "]", "{", "}", "|",
    ];
    for s0 in input.iter() {
        let s: String = s0.chars().chain(iter::once('.')).collect();
        let mut stream0 = Stream::read_from_string(s);
        let token0 = Lexer::new(&mut stream0)
            .tokens()
            .unwrap()
            .first()
            .unwrap()
            .clone();
        for s1 in input.iter() {
            if s1 == s0 {
                continue;
            }
            let s: String = s1.chars().chain(iter::once('.')).collect();
            let mut stream1 = Stream::read_from_string(s);
            let token1 = Lexer::new(&mut stream1)
                .tokens()
                .unwrap()
                .first()
                .unwrap()
                .clone();
            let s: String = s0
                .chars()
                .chain(s1.chars().chain(iter::once('.')))
                .collect();
            let mut stream = Stream::read_from_string(s);
            let tokens = Lexer::new(&mut stream).tokens().unwrap();
            // eprintln!("{:?} {:?} {:?}", tokens, token0, token1);
            assert_eq!(tokens, [token0.clone(), token1, Token::End]);
        }
    }
}

#[test]
fn atom() {
    let input = ["a", "'A'", "'_A'", "== ", "'a\\\nb'"];
    let output = ["a", "A", "_A", "==", "ab"];
    assert!(input.len() == output.len());
    for (s, out) in input.iter().zip(output.iter()) {
        let s: String = s.chars().chain(iter::once('.')).collect();
        let mut stream = Stream::read_from_string(s);
        let token = Lexer::new(&mut stream)
            .tokens()
            .unwrap()
            .first()
            .unwrap()
            .clone();
        assert_eq!(token, Token::Atom(Atom::from(*out)));
    }
}

#[test]
fn integer() {
    let input = [
        "0", "0'a", "0'''", "0'\\\\", "0'\\n", "0x16", "0b0101", "0o777",
    ];
    let output = [
        Number::from(0),
        Number::from(b'a'),
        Number::from(b'\''),
        Number::from(b'\\'),
        Number::from(b'\n'),
        Number::from(0x16),
        Number::from(0b0101),
        Number::from(0o777),
    ];
    assert!(input.len() == output.len());
    for (s, out) in input.iter().zip(output.iter()) {
        let s: String = s.chars().chain(iter::once('.')).collect();
        eprintln!("{:?}", s);
        let mut stream = Stream::read_from_string(s);
        let token = Lexer::new(&mut stream)
            .tokens()
            .unwrap()
            .first()
            .unwrap()
            .clone();
        assert_eq!(token, Token::Number(Num::from(out.clone())));
    }
}

#[test]
fn double_quoted_list() {
    let input = ["\"hello\"", "\"a\\\nb\""];
    let output = ["hello", "ab"];
    assert!(input.len() == output.len());
    for (s, &out) in input.iter().zip(output.iter()) {
        let s: String = s.chars().chain(iter::once('.')).collect();
        let mut stream = Stream::read_from_string(s);
        let token = Lexer::new(&mut stream)
            .tokens()
            .unwrap()
            .first()
            .unwrap()
            .clone();
        assert_eq!(token, Token::DoubleQuotedList(out.to_owned()));
    }
}
