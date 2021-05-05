extern crate prolog_parser;

use prolog_parser::ast;
use prolog_parser::ast::ParserError;
use prolog_parser::lexer::{Lexer, LexerFlags, Token};
use prolog_parser::{Constant, Interner};

fn read_all_tokens<'read, 'sym: 'read>(
    interner: &'sym Interner<'sym>,
    text: &'read str,
) -> Result<Vec<Token<'sym>>, ParserError> {
    let flags = LexerFlags::default();
    let mut stream = ast::parsing_stream(text.as_bytes())?;
    let mut lexer = Lexer::new(&interner, flags, &mut stream);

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
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, "/**/ 4\n")?;
    assert_eq!(tokens, [Token::Constant(Constant::from(4))]);
    Ok(())
}

#[test]
fn any_char_multiline_comment() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, "/* █╗╚═══╝ © */ 4\n")?;
    assert_eq!(tokens, [Token::Constant(Constant::from(4))]);
    Ok(())
}

#[test]
fn simple_char() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, "'a'\n")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom("a"))]);
    Ok(())
}

#[test]
fn char_with_meta_seq() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, r#"'\\' '\'' '\"' '\`' "#)?; // use literal string so \ are escaped
    assert_eq!(
        tokens,
        [
            Token::Constant(Constant::Atom("\\")),
            Token::Constant(Constant::Atom("'")),
            Token::Constant(Constant::Atom("\"")),
            Token::Constant(Constant::Atom("`"))
        ]
    );
    Ok(())
}

#[test]
fn char_with_control_seq() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens =
        read_all_tokens(&interner, r"'\a' '\b' '\r' '\f' '\t' '\n' '\v' ")?;
    assert_eq!(
        tokens,
        [
            Token::Constant(Constant::Atom("\u{07}")),
            Token::Constant(Constant::Atom("\u{08}")),
            Token::Constant(Constant::Atom("\r")),
            Token::Constant(Constant::Atom("\u{0c}")),
            Token::Constant(Constant::Atom("\t")),
            Token::Constant(Constant::Atom("\n")),
            Token::Constant(Constant::Atom("\u{0b}")),
        ]
    );
    Ok(())
}

#[test]
fn char_with_octseq() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, r"'\60433\' ")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom("愛"))]); // Japanese character
    Ok(())
}

#[test]
fn char_with_octseq_0() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, r"'\0\' ")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom("\u{0000}"))]);
    Ok(())
}

#[test]
fn char_with_hexseq() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, r"'\x2124\' ")?;
    assert_eq!(tokens, [Token::Constant(Constant::Atom("ℤ"))]); // Z math symbol
    Ok(())
}

#[test]
fn char_with_hexseq_invalid() {
    let interner = Interner::new();
    assert!(read_all_tokens(&interner, r"'\x\' ").is_err());
}

#[test]
fn empty() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, "")?;
    assert!(tokens.is_empty());
    Ok(())
}

#[test]
fn comment_then_eof() -> Result<(), ParserError> {
    let interner = Interner::new();
    let tokens = read_all_tokens(&interner, "% only a comment");
    if let Err(ParserError::UnexpectedEof) = tokens {
    } else {
        panic!()
    }
    Ok(())
}
