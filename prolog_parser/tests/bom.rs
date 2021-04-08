extern crate prolog_parser;

use prolog_parser::{Constant, Interner};
use prolog_parser::ast;
use prolog_parser::ast::ParserError;
use prolog_parser::lexer::{Lexer, LexerFlags, Token};

#[test]
fn valid_token() {
    let stream = ast::parsing_stream("valid text".as_bytes());
    assert!(stream.is_ok());
}

#[test]
fn empty_stream() {
    let bytes: &[u8] = &[];
    assert!(ast::parsing_stream(bytes).is_ok());
}

#[test]
fn skip_utf8_bom() {
    let mut interner = Interner::new();
    let flags = LexerFlags::default();
    let bytes: &[u8] = &[0xEF, 0xBB, 0xBF, '4' as u8, '\n' as u8];
    let mut stream = ast::parsing_stream(bytes).expect("valid stream");
    let mut lexer = Lexer::new(&mut interner, flags, &mut stream);
    match lexer.next_token() {
        Ok(Token::Constant(Constant::Fixnum(4))) => {}
        _ => assert!(false),
    }
}

#[test]
fn invalid_utf16_bom() {
    let bytes: &[u8] = &[0xFF, 0xFE, 'a' as u8, '\n' as u8];
    let stream = ast::parsing_stream(bytes);
    match stream {
        Err(ParserError::Utf8Error(0, 0)) => {}
        _ => assert!(false),
    }
}
