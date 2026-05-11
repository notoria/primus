#![no_main]
use libfuzzer_sys::fuzz_target;

extern crate prolog;

use prolog::{Atom, Var, Num, Number};
use prolog::lexer::Token;
use prolog::ops::{self, Ops, Priority, OpAs, Specifier};
use prolog::parser::DoubleQuotes;

use std::convert::TryFrom;
use std::str;

// tokens, ops
fn ops(data: &[u8]) -> Ops {
    let mut ops = ops::default();
    for data in data.chunks_exact(4) {
        let atom = if let Ok(s) = str::from_utf8(&data[..1]) {
            if s == "," {
                continue;
            }
            Atom::from(s)
        } else {
            continue;
        };
        let spec = match data[1] % 7 {
            0 => Specifier::FY,
            1 => Specifier::FX,
            2 => Specifier::XFX,
            3 => Specifier::YFX,
            4 => Specifier::XFY,
            5 => Specifier::YF,
            6 => Specifier::XF,
            _ => panic!(),
        };
        let mut priority = u16::from_ne_bytes([data[2], data[3]]) % 1200;
        if priority == 0 {
            priority += 1;
        }
        ops.insert(atom, OpAs::from((spec, Priority::try_from(priority).unwrap())));
    }
    ops
}

fn tokens(mut data: &[u8]) -> Vec<Token> {
    let mut tokens = Vec::new();
    while !data.is_empty() {
        let token = match data[0] % 0xe {
            0x0 => Token::End,
            0x1 => Token::Comma,
            0x2 => Token::HtSep,
            0x3 => Token::CloseCurly,
            0x4 => Token::OpenCurly,
            0x5 => Token::CloseList,
            0x6 => Token::OpenList,
            0x7 => Token::Close,
            0x8 => Token::OpenCt,
            0x9 => Token::Open,
            0xa => {
                if let Some(&len) = data.get(1) {
                    let len = len as usize;
                    if data[1..].len() >= len {
                        if let Ok(s) = str::from_utf8(&data[1..][..len]) {
                            tokens.push(Token::DoubleQuotedList(s.to_owned()));
                            data = &data[1..][len..];
                            continue
                        }
                    }
                }
                Token::DoubleQuotedList(String::new())
            }
            0xb => {
                Token::Number(Num::from(Number::from(1)))
            }
            0xc => {
                if let Some(&len) = data.get(1) {
                    let len = len as usize;
                    if data[1..].len() >= len {
                        if let Ok(s) = str::from_utf8(&data[1..][..len]) {
                            tokens.push(Token::Variable(Var::from(s)));
                            data = &data[1..][len..];
                            continue
                        }
                    }
                }
                Token::Variable(Var::from("_"))
            }
            0xd => {
                if let Some(&len) = data.get(1) {
                    let len = len as usize;
                    if data[1..].len() >= len {
                        if let Ok(s) = str::from_utf8(&data[1..][..len]) {
                            tokens.push(Token::Atom(Atom::from(s)));
                            data = &data[1..][len..];
                            continue
                        }
                    }
                }
                Token::Atom(Atom::from("-"))
            }
            _ => panic!(),
        };
        tokens.push(token);
        data = &data[1..];
    }
    tokens.push(Token::End);
    tokens
}

fuzz_target!(|data: &[u8]| {
    if !data.is_empty() {
        let len = data[0] as usize;
        if data[1..].len() >= len {
            let ops = ops(&data[1..][..len]);
            // eprintln!("{:?}", ops);
            let tokens = tokens(&data[1..][len..]);
            // eprintln!("{:?}", tokens);
            let mut parser = prolog::Parser::new(&ops, DoubleQuotes::Chars, tokens);
            let _ = parser.read_term();
        }
    }
});
