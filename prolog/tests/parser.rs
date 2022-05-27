extern crate prolog;

use prolog::ops::{self, OpAs, Ops, Priority, Specifier};
use prolog::{
    Atom, Constant, DoubleQuotes, Lexer, Num, Number, Parser, Stream, Term,
    Token, Var,
};

// use std::iter;

#[test]
fn parser() {
    let ops = ops::default();
    let dquotes = DoubleQuotes::default();
    // let input = "a.";
    // let input = "a, b.";
    let input = "a, 1.";
    let mut stream = Stream::options().read(true).open_with_bytes(input);
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    // assert_eq!(term, Term::Atomic(Constant::Atom(Atom::from("a"))));
    let args = vec![
        Term::Atomic(Constant::Atom(Atom::from("a"))),
        // Term::Atomic(Constant::Atom(Atom::from("b"))),
        Term::Atomic(Constant::Number(Num::from(Number::from(1u8)))),
    ];
    assert_eq!(term, Term::Compound(Atom::from(","), args));
}

#[test]
fn comment() {
    let ops = ops::default();
    let dquotes = DoubleQuotes::default();
    let input = "/* */ true.";
    let mut stream = Stream::options().read(true).open_with_bytes(input);
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(term, Term::Atomic(Constant::Atom(Atom::from("true"))));
}

#[test]
fn list() {
    let ops = ops::default();
    let dquotes = DoubleQuotes::default();
    let input = "[]. [a]. [a|b].";
    let mut stream = Stream::options().read(true).open_with_bytes(input);
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(term, Term::Atomic(Constant::Atom(Atom::from("[]"))));
    let dot = Atom::from(".");
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(
        term,
        Term::Compound(
            dot.clone(),
            vec![
                Term::Atomic(Constant::Atom(Atom::from("a"))),
                Term::Atomic(Constant::Atom(Atom::from("[]"))),
            ]
        )
    );
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(
        term,
        Term::Compound(
            dot.clone(),
            vec![
                Term::Atomic(Constant::Atom(Atom::from("a"))),
                Term::Atomic(Constant::Atom(Atom::from("b"))),
            ]
        )
    );
}

#[test]
fn disjonction() {
    let mut ops = ops::default();
    let dquotes = DoubleQuotes::default();
    let d = Atom::from(";");
    ops.insert(
        d.clone(),
        OpAs::from((Specifier::XFY, Priority::from(1100u16))),
    );
    let input = "(a;b).";
    let mut stream = Stream::options().read(true).open_with_bytes(input);
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(
        term,
        Term::Compound(
            Atom::from(";"),
            vec![
                Term::Atomic(Constant::Atom(Atom::from("a"))),
                Term::Atomic(Constant::Atom(Atom::from("b"))),
            ]
        )
    );
}

#[test]
fn disjonction2() {
    let mut ops = ops::default();
    let dquotes = DoubleQuotes::default();
    let d = Atom::from(";");
    let e = Atom::from("->");
    ops.insert(
        d.clone(),
        OpAs::from((Specifier::XFY, Priority::from(1100u16))),
    );
    ops.insert(
        e.clone(),
        OpAs::from((Specifier::XFY, Priority::from(1050u16))),
    );
    let input = "(a->b;c).";
    let mut stream = Stream::options().read(true).open_with_bytes(input);
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(
        term,
        Term::Compound(
            Atom::from(";"),
            vec![
                Term::Compound(
                    Atom::from("->"),
                    vec![
                        Term::Atomic(Constant::Atom(Atom::from("a"))),
                        Term::Atomic(Constant::Atom(Atom::from("b"))),
                    ],
                ),
                Term::Atomic(Constant::Atom(Atom::from("c"))),
            ]
        )
    );
}

#[test]
fn not_not() {
    let mut ops = ops::default();
    let dquotes = DoubleQuotes::default();
    let not = Atom::from("\\+");
    ops.insert(
        not.clone(),
        OpAs::from((Specifier::FY, Priority::from(900u16))),
    );
    let input = "\\+ \\+ true.";
    let mut stream = Stream::options().read(true).open_with_bytes(input);
    let term = prolog::read_term(&mut stream, &ops, dquotes).unwrap();
    assert_eq!(
        term,
        Term::Compound(
            not.clone(),
            vec![Term::Compound(
                not,
                vec![Term::Atomic(Constant::Atom(Atom::from("true"))),],
            ),]
        )
    );
}
