extern crate prolog_number;
extern crate prolog_parser;

use prolog_number::Number;
use prolog_parser::ast;
use prolog_parser::ast::ParserError;
use prolog_parser::lexer::{Lexer, LexerFlags, Token};
use prolog_parser::{Atom, Constant};

fn read_all_tokens<'read>(text: &'read str) -> Result<Vec<Token>, ParserError> {
    let flags = LexerFlags::default();
    let mut stream = ast::parsing_stream(text.as_bytes())?;
    let mut lexer = Lexer::new(flags, &mut stream);

    let mut tokens = Vec::new();
    loop {
        if lexer.eof()? {
            break;
        }
        let token = lexer.next_token()?;
        tokens.push(token);
    }
    Ok(tokens)
}

#[test]
fn empty_multiline_comment() -> Result<(), ParserError> {
    let tokens = read_all_tokens("/**/ 4\n")?;
    assert_eq!(tokens, [Token::Constant(Constant::from(Number::from(4)))]);
    Ok(())
}

#[test]
fn any_char_multiline_comment() -> Result<(), ParserError> {
    let tokens = read_all_tokens("/* █╗╚═══╝ © */ 4\n")?;
    assert_eq!(tokens, [Token::Constant(Constant::from(Number::from(4)))]);
    Ok(())
}

#[test]
fn simple_char() -> Result<(), ParserError> {
    let tokens = read_all_tokens("'a'\n")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom(Atom::from("a")))]);
    Ok(())
}

#[test]
fn char_with_meta_seq() -> Result<(), ParserError> {
    let tokens = read_all_tokens(r#"'\\' '\'' '\"' '\`' "#)?; // use literal string so \ are escaped
    assert_eq!(
        tokens,
        [
            Token::Constant(Constant::Atom(Atom::from("\\"))),
            Token::Constant(Constant::Atom(Atom::from("'"))),
            Token::Constant(Constant::Atom(Atom::from("\""))),
            Token::Constant(Constant::Atom(Atom::from("`")))
        ]
    );
    Ok(())
}

#[test]
fn char_with_control_seq() -> Result<(), ParserError> {
    let tokens = read_all_tokens(r"'\a' '\b' '\r' '\f' '\t' '\n' '\v' ")?;
    assert_eq!(
        tokens,
        [
            Token::Constant(Constant::Atom(Atom::from("\u{07}"))),
            Token::Constant(Constant::Atom(Atom::from("\u{08}"))),
            Token::Constant(Constant::Atom(Atom::from("\r"))),
            Token::Constant(Constant::Atom(Atom::from("\u{0c}"))),
            Token::Constant(Constant::Atom(Atom::from("\t"))),
            Token::Constant(Constant::Atom(Atom::from("\n"))),
            Token::Constant(Constant::Atom(Atom::from("\u{0b}"))),
        ]
    );
    Ok(())
}

#[test]
fn char_with_octseq() -> Result<(), ParserError> {
    let tokens = read_all_tokens(r"'\60433\' ")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom(Atom::from("愛")))]); // Japanese character
    Ok(())
}

#[test]
fn char_with_octseq_0() -> Result<(), ParserError> {
    let tokens = read_all_tokens(r"'\0\' ")?;
    assert_eq!(
        tokens,
        [Token::Constant(Constant::Atom(Atom::from("\u{0000}")))]
    );
    Ok(())
}

#[test]
fn char_with_hexseq() -> Result<(), ParserError> {
    let tokens = read_all_tokens(r"'\x2124\' ")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom(Atom::from("ℤ")))]); // Z math symbol
    Ok(())
}

#[test]
fn char_with_hexseq_invalid() {
    assert!(read_all_tokens(r"'\x\' ").is_err());
}

#[test]
fn empty() -> Result<(), ParserError> {
    let tokens = read_all_tokens("")?;
    assert!(tokens.is_empty());
    Ok(())
}

#[test]
fn comment_then_eof() -> Result<(), ParserError> {
    let tokens = read_all_tokens("% only a comment");
    if let Err(ParserError::UnexpectedEof) = tokens {
    } else {
        panic!()
    }
    Ok(())
}
