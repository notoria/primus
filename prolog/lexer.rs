use prolog_number::{Number, PInteger};

use crate::parser;

use std::error;
use std::fmt::{self, Debug};
use std::iter::Peekable;
use std::rc::Rc;

pub type Atom = Rc<str>;
pub type Var = Rc<str>;
pub type Num = Rc<Number>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Atom(Atom),
    Variable(Var),
    Number(Num),
    DoubleQuotedList(String),
    Open,
    OpenCt,
    Close,
    OpenList,
    CloseList,
    OpenCurly,
    CloseCurly,
    HtSep,
    End,
}

pub struct Lexer<I, E>
where
    I: Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    iter: Peekable<I>,
}

impl<I, E> Debug for Lexer<I, E>
where
    I: Debug + Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lexer").field("iter", &self.iter).finish()
    }
}

impl<I, E> Lexer<I, E>
where
    I: Debug + Iterator<Item = Result<char, E>>,
    E: error::Error,
{
    pub fn new(iter: I) -> Lexer<I, E> {
        let iter = iter.peekable();
        Lexer { iter }
    }

    fn next_char(&mut self) -> Result<char, parser::Error<E>> {
        match self.iter.next() {
            Some(Ok(c)) => Ok(c),
            Some(Err(e)) => return Err(parser::Error::Io(e)),
            None => return Err(parser::Error::UnexpectedEof),
        }
    }

    fn peek_char(&mut self) -> Result<Option<char>, parser::Error<E>> {
        match self.iter.peek() {
            None => Ok(None),
            Some(Ok(c)) => Ok(Some(*c)),
            Some(Err(_)) => {
                let e = self.iter.next().unwrap().unwrap_err();
                Err(parser::Error::Io(e))
            }
        }
    }

    pub fn tokens(&mut self) -> Result<Vec<Token>, parser::Error<E>> {
        let mut tokens = Vec::new();
        let mut c = self.next_char()?;
        loop {
            let mut peek;
            let mut layout = false;
            /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                Layout text.
            - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
            loop {
                peek = self.peek_char()?;
                match (c, peek) {
                    (c0, Some(ch)) if layout_char(c0) => {
                        layout = true;
                        let _ = self.next_char();
                        c = ch;
                        continue;
                    }
                    (c0, None) if layout_char(c0) => {
                        return Err(parser::Error::UnexpectedEof)
                    }
                    (c0, _) if end_line_comment_char(c0) => {
                        layout = true;
                        let _ = self.next_char();
                        self.single_line_comment()?;
                        c = self.next_char()?;
                    }
                    (c0, Some(c1)) if comment_open(c0, c1) => {
                        layout = true;
                        let _ = self.next_char();
                        self.bracketed_comment()?;
                        c = self.next_char()?;
                    }
                    _ => break,
                }
            }
            match (c, peek) {
                (c, Some(ch))
                    if end_char(c)
                        && (layout_char(ch) || end_line_comment_char(ch)) =>
                {
                    tokens.push(Token::End);
                    break;
                }
                (c, None) if end_char(c) => {
                    tokens.push(Token::End);
                    break;
                }
                /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                    Names.
                - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
                (c, _) if small_letter_char(c) => {
                    tokens.push(self.letter_digit_token(c)?)
                }
                (c, _) if graphic_char(c) => {
                    tokens.push(self.graphic_token(c)?)
                }
                (c, _) if single_quote_char(c) => {
                    tokens.push(self.quoted_token()?)
                }
                (c, _) if semicolon_char(c) => {
                    tokens.push(Token::Atom(Atom::from(";")))
                }
                (c, _) if cut_char(c) => {
                    tokens.push(Token::Atom(Atom::from("!")))
                }
                /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                    Variable.
                - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
                (c, _)
                    if capital_letter_char(c) || variable_indicator_char(c) =>
                {
                    tokens.push(self.variable_token(c)?)
                }
                /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                    Integer numbers.
                - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
                (c, Some(ch)) if c == '0' && single_quote_char(ch) => {
                    let _ = self.next_char();
                    let c0;
                    let c = self.next_char()?;
                    let peek = self.peek_char()?;
                    if let Some(ch) = self.non_quote_char(c, peek)? {
                        c0 = ch;
                    } else {
                        match (c, peek) {
                            // (c, peek) if let Some(c) = self.non_quote_char(c, peek)? => Ok(c),
                            (c, Some(ch)) if single_quote_char(c) => {
                                if c == ch {
                                    let _ = self.next_char();
                                    c0 = c;
                                } else {
                                    let error =
                                        Err(parser::Error::ExpectedSingleQuote);
                                    return error;
                                }
                            }
                            (c, _) if double_quote_char(c) => c0 = c,
                            (c, _) if back_quote_char(c) => c0 = c,
                            _ => unreachable!(),
                        }
                    }
                    let n = Number::from(c0 as u32);
                    tokens.push(Token::Number(Num::from(n)))
                }
                (c, Some(ch)) if binary_constant_indicator(c, ch) => {
                    let _ = self.next_char();
                    tokens.push(self.integer_token(2, binary_digit_char)?)
                }
                (c, Some(ch)) if octal_constant_indicator(c, ch) => {
                    let _ = self.next_char();
                    tokens.push(self.integer_token(8, octal_digit_char)?)
                }
                (c, Some(ch)) if hexadecimal_constant_indicator(c, ch) => {
                    let _ = self.next_char();
                    tokens
                        .push(self.integer_token(16, hexadecimal_digit_char)?)
                }
                (c0, _) if decimal_digit_char(c0) => {
                    let mut num = String::new();
                    num.push(c0);
                    loop {
                        match self.peek_char()? {
                            Some(c) if decimal_digit_char(c) => num.push(c),
                            _ => break,
                        }
                        let _ = self.next_char();
                    }
                    match self.peek_char()? {
                        Some(c0) if decimal_point_char(c0) => {
                            let c0 = self.next_char()?;
                            match self.peek_char()? {
                                Some(c1) if decimal_digit_char(c1) => {
                                    num.push(c0);
                                    loop {
                                        match self.peek_char()? {
                                            Some(c)
                                                if decimal_digit_char(c) =>
                                            {
                                                num.push(c)
                                            }
                                            _ => break,
                                        }
                                        let _ = self.next_char();
                                    }
                                }
                                Some(_) | None => {
                                    let n: PInteger = num.parse().unwrap();
                                    let n = Number::from(n);
                                    tokens.push(Token::Number(Num::from(n)));
                                    c = c0;
                                    continue;
                                }
                            }
                            match self.peek_char()? {
                                Some(c) if exponent_char(c) => {
                                    let _ = self.next_char();
                                    num.push(c);
                                    match self.peek_char()? {
                                        Some(c)
                                            if negative_sign_char(c)
                                                || positive_sign_char(c) =>
                                        {
                                            let _ = self.next_char();
                                            num.push(c)
                                        }
                                        Some(_) | None => (),
                                    }
                                    loop {
                                        match self.peek_char()? {
                                            Some(c)
                                                if decimal_digit_char(c) =>
                                            {
                                                num.push(c)
                                            }
                                            _ => break,
                                        }
                                        let _ = self.next_char();
                                    }
                                    let f =
                                        match num.parse::<f64>() {
                                            Ok(f) if f.is_finite() => f,
                                            Ok(_) => return Err(
                                                parser::Error::FloatOverflow,
                                            ),
                                            Err(e) => panic!("{:?}", e),
                                        };
                                    let n = Number::from(f);
                                    tokens.push(Token::Number(Num::from(n)))
                                }
                                Some(_) | None => {
                                    let f = match num.parse::<f64>() {
                                        Ok(f) if f.is_finite() => f,
                                        Ok(_) | Err(_) => panic!(),
                                    };
                                    let n = Number::from(f);
                                    tokens.push(Token::Number(Num::from(n)))
                                }
                            }
                        }
                        Some(_) | None => {
                            let n: PInteger = num.parse().unwrap();
                            let n = Number::from(n);
                            tokens.push(Token::Number(Num::from(n)))
                        }
                    }
                }
                /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                    Quoted characters.
                - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
                (c, _) if double_quote_char(c) => {
                    tokens.push(self.double_quoted_list_token()?)
                }
                // (c, _) if back_quote_char(c) => {
                //     tokens.push(self.back_quoted_string()?)
                // }
                /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                    Other tokens.
                - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
                (c, _) if open_char(c) => {
                    if layout {
                        tokens.push(Token::Open)
                    } else {
                        tokens.push(Token::OpenCt)
                    }
                }
                (c, _) if close_char(c) => tokens.push(Token::Close),
                (c, _) if open_list_char(c) => tokens.push(Token::OpenList),
                (c, _) if close_list_char(c) => tokens.push(Token::CloseList),
                (c, _) if open_curly_char(c) => tokens.push(Token::OpenCurly),
                (c, _) if close_curly_char(c) => tokens.push(Token::CloseCurly),
                (c, _) if head_tail_separator_char(c) => {
                    tokens.push(Token::HtSep)
                }
                (c, _) => return Err(parser::Error::UnexpectedChar(c)),
            }
            c = self.next_char()?;
        }
        Ok(tokens)
    }

    fn single_line_comment(&mut self) -> Result<(), parser::Error<E>> {
        loop {
            match self.next_char()? {
                c if new_line_char(c) => break,
                c if comment_text(c) => (),
                c => return Err(parser::Error::UnexpectedChar(c)),
            }
        }
        Ok(())
    }

    fn bracketed_comment(&mut self) -> Result<(), parser::Error<E>> {
        let mut c = self.next_char()?;
        loop {
            let peek = self.peek_char()?;
            match (c, peek) {
                (c, Some(ch)) if comment_close(c, ch) => break,
                (c0, Some(ch)) if comment_text(c0) => c = ch,
                (_, None) => return Err(parser::Error::UnexpectedEof),
                (c, _) => return Err(parser::Error::UnexpectedChar(c)),
            }
            let _ = self.next_char();
        }
        Ok(())
    }

    fn letter_digit_token(
        &mut self,
        c: char,
    ) -> Result<Token, parser::Error<E>> {
        let mut s = String::with_capacity(16);
        s.push(c);
        while let Some(c) = self.peek_char()? {
            match c {
                c if alphanumeric_char(c) => s.push(c),
                _ => break,
            }
            let _ = self.next_char();
        }
        Ok(Token::Atom(Atom::from(s)))
    }

    fn graphic_token(&mut self, c: char) -> Result<Token, parser::Error<E>> {
        let mut s = String::with_capacity(16);
        s.push(c);
        while let Some(c) = self.peek_char()? {
            match c {
                c if graphic_token_char(c) => s.push(c),
                _ => break,
            }
            let _ = self.next_char();
        }
        Ok(Token::Atom(Atom::from(s)))
    }

    /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        Quoted characters.
    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

    fn escape_char<F>(
        &mut self,
        prefix: &str,
        f: F,
    ) -> Result<Option<char>, parser::Error<E>>
    where
        F: Fn(char) -> bool,
    {
        let mut buffer = String::with_capacity(16);
        buffer.push_str(prefix);
        // This loop could be finite.
        loop {
            match self.next_char()? {
                c if f(c) => buffer.push(c),
                c if backslash_char(c) => break,
                // c => return Err(parser::Error::UnexpectedChar(c)),
                _ => return Err(parser::Error::InvalidCharacterCode),
            }
        }
        match buffer.parse::<u32>() {
            Ok(n) => match char::try_from(n) {
                Ok(c) if _char(c) => Ok(Some(c)),
                Ok(_) | Err(_) => Err(parser::Error::InvalidCharacterCode),
            },
            Err(_) => Err(parser::Error::InvalidCharacterCode),
        }
    }

    fn non_quote_char(
        &mut self,
        c: char,
        peek: Option<char>,
    ) -> Result<Option<char>, parser::Error<E>> {
        match (c, peek) {
            (c, _)
                if graphic_char(c)
                    || alphanumeric_char(c)
                    || solo_char(c)
                    || space_char(c) =>
            {
                Ok(Some(c))
            }
            (c, Some(ch)) if backslash_char(c) => match ch {
                c if meta_char(c) => {
                    let _ = self.next_char();
                    Ok(Some(c))
                }
                c if symbolic_control_char(c) => {
                    let _ = self.next_char();
                    let c = match c {
                        'a' => '\x07',
                        'b' => '\x08',
                        'f' => '\x0c',
                        'r' => '\r',
                        't' => '\t',
                        'n' => '\n',
                        'v' => '\x0b',
                        _ => unreachable!(),
                    };
                    Ok(Some(c))
                }
                c if octal_digit_char(c) => {
                    self.escape_char("0o", octal_digit_char)
                }
                c if symbolic_hexadecimal_char(c) => {
                    let _ = self.next_char();
                    self.escape_char("0x", hexadecimal_digit_char)
                }
                c if new_line_char(c) => Ok(None),
                _ => Err(parser::Error::UnknownEscapeSequence),
            },
            _ => Ok(None),
        }
    }

    fn quoted_token(&mut self) -> Result<Token, parser::Error<E>> {
        let mut s = String::new();
        loop {
            let c = self.next_char()?;
            let peek = self.peek_char()?;
            if let Some(ch) = self.non_quote_char(c, peek)? {
                s.push(ch);
                continue;
            }
            match (c, peek) {
                // (c, peek) if let Some(c) = self.non_quote_char(c, peek)? => Ok(c),
                (c, Some(ch)) if single_quote_char(c) && c == ch => {
                    let _ = self.next_char();
                    s.push(c)
                }
                (c, _) if double_quote_char(c) => s.push(c),
                (c, _) if back_quote_char(c) => s.push(c),
                (c, Some(ch)) if backslash_char(c) && new_line_char(ch) => {
                    let _ = self.next_char();
                }
                (c, _) if single_quote_char(c) => break,
                (c, _) => return Err(parser::Error::UnexpectedChar(c)),
            }
        }
        Ok(Token::Atom(Atom::from(s)))
    }

    fn variable_token(&mut self, c: char) -> Result<Token, parser::Error<E>> {
        let mut s = String::with_capacity(16);
        s.push(c);
        loop {
            match self.peek_char()? {
                Some(c) if alphanumeric_char(c) => s.push(c),
                Some(_) | None => break,
            }
            let _ = self.next_char();
        }
        Ok(Token::Variable(Var::from(s)))
    }

    fn integer_token<F>(
        &mut self,
        radix: u32,
        digit_char: F,
    ) -> Result<Token, parser::Error<E>>
    where
        F: Fn(char) -> bool,
    {
        let mut num = String::new();
        loop {
            match self.peek_char()? {
                Some(c) if digit_char(c) => num.push(c),
                _ => break,
            }
            let _ = self.next_char();
        }
        let n: PInteger = PInteger::from_str_radix(&num, radix).unwrap();
        let n = Number::from(n);
        Ok(Token::Number(Num::from(n)))
    }

    /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        Double quoted lists.
    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
    fn double_quoted_list_token(&mut self) -> Result<Token, parser::Error<E>> {
        let mut s = String::new();
        loop {
            let c = self.next_char()?;
            let peek = self.peek_char()?;
            if let Some(ch) = self.non_quote_char(c, peek)? {
                s.push(ch);
                continue;
            }
            match (c, peek) {
                // (c, peek) if let Some(c) = self.non_quote_char(c, peek)? => Ok(c),
                (c, _) if single_quote_char(c) => s.push(c),
                (c, Some(ch)) if double_quote_char(c) && c == ch => {
                    let _ = self.next_char();
                    s.push(c)
                }
                (c, _) if back_quote_char(c) => s.push(c),
                (c, Some(ch)) if backslash_char(c) && new_line_char(ch) => {
                    let _ = self.next_char();
                }
                (c, _) if double_quote_char(c) => break,
                (c, _) => return Err(parser::Error::UnexpectedChar(c)),
            }
        }
        Ok(Token::DoubleQuotedList(s))
    }

    /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        Back quoted strings.
    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

    #[allow(dead_code)]
    fn back_quoted_string(&mut self) -> Result<Token, parser::Error<E>> {
        let mut s = String::new();
        loop {
            let c = self.next_char()?;
            let peek = self.peek_char()?;
            if let Some(ch) = self.non_quote_char(c, peek)? {
                s.push(ch);
                continue;
            }
            match (c, peek) {
                // (c, peek) if let Some(c) = self.non_quote_char(c, peek)? => Ok(c),
                (c, _) if single_quote_char(c) => s.push(c),
                (c, Some(ch)) if back_quote_char(c) && c == ch => {
                    let _ = self.next_char();
                    s.push(c)
                }
                (c, _) if double_quote_char(c) => s.push(c),
                (c, Some(ch)) if backslash_char(c) && new_line_char(ch) => {
                    let _ = self.next_char();
                }
                (c, _) if back_quote_char(c) => break,
                (c, _) => return Err(parser::Error::UnexpectedChar(c)),
            }
        }
        panic!("Not ready: {:?}", s)
        // Ok(Token::DoubleQuotedList(s))
    }
}

pub const fn comment_open(c0: char, c1: char) -> bool {
    comment_1_char(c0) && comment_2_char(c1)
}
pub const fn comment_close(c0: char, c1: char) -> bool {
    comment_2_char(c0) && comment_1_char(c1)
}
pub const fn comment_text(_: char) -> bool {
    // _char(c)
    true
}

pub const fn comment_1_char(c: char) -> bool {
    c == '/'
}
pub const fn comment_2_char(c: char) -> bool {
    c == '*'
}

pub const fn graphic_token_char(c: char) -> bool {
    graphic_char(c) || backslash_char(c)
}

const fn symbolic_control_char(c: char) -> bool {
    match c {
        'a' | 'b' | 'f' | 'r' | 't' | 'n' | 'v' => true,
        _ => false,
    }
}

const fn symbolic_hexadecimal_char(c: char) -> bool {
    c == 'x'
}

pub const fn variable_indicator_char(c: char) -> bool {
    underscore_char(c)
}

pub const fn binary_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'b'
}
pub const fn octal_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'o'
}
pub const fn hexadecimal_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'x'
}

pub const fn positive_sign_char(c: char) -> bool {
    c == '+'
}
pub const fn negative_sign_char(c: char) -> bool {
    c == '-'
}
pub const fn decimal_point_char(c: char) -> bool {
    c == '.'
}
pub const fn exponent_char(c: char) -> bool {
    c == 'e' || c == 'E'
}

pub const fn end_char(c: char) -> bool {
    c == '.'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Processor character set.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn _char(c: char) -> bool {
    match c {
        c if graphic_char(c) => true,
        c if alphanumeric_char(c) => true,
        c if solo_char(c) => true,
        c if layout_char(c) => true,
        c if meta_char(c) => true,
        _ => false,
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Graphic characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn graphic_char(c: char) -> bool {
    // "#$&*+-./:<=>?@^~".contains(c)
    match c {
        '#' | '$' | '&' | '*' | '+' | '-' | '.' | '/' | ':' | '<' | '='
        | '>' | '?' | '@' | '^' | '~' => true,
        _ => false,
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Alphanumeric characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn alphanumeric_char(c: char) -> bool {
    match c {
        c if alpha_char(c) => true,
        c if decimal_digit_char(c) => true,
        _ => false,
    }
}

pub const fn alpha_char(c: char) -> bool {
    match c {
        c if letter_char(c) => true,
        c if underscore_char(c) => true,
        _ => false,
    }
}

pub const fn letter_char(c: char) -> bool {
    match c {
        c if capital_letter_char(c) => true,
        c if small_letter_char(c) => true,
        _ => false,
    }
}

pub const fn small_letter_char(c: char) -> bool {
    match c {
        'a'..='z' => true,
        // c if c.is_lowercase() => c.to_uppercase().count() == 1,
        // c if c.is_lowercase() => !c.to_uppercase().any(|ch| c == ch),
        _ => false,
    }
}
pub const fn capital_letter_char(c: char) -> bool {
    match c {
        'A'..='Z' => true,
        // c if c.is_uppercase() => c.to_lowercase().count() == 1,
        // c if c.is_uppercase() => !c.to_lowercase().any(|ch| c == ch),
        _ => false,
    }
}
pub const fn decimal_digit_char(c: char) -> bool {
    match c {
        '0'..='9' => true,
        _ => false,
    }
}
pub const fn binary_digit_char(c: char) -> bool {
    match c {
        '0'..='1' => true,
        _ => false,
    }
}
pub const fn octal_digit_char(c: char) -> bool {
    match c {
        '0'..='7' => true,
        _ => false,
    }
}
pub const fn hexadecimal_digit_char(c: char) -> bool {
    match c {
        '0'..='9' => true,
        'a'..='f' => true,
        'A'..='F' => true,
        _ => false,
    }
}
pub const fn underscore_char(c: char) -> bool {
    c == '_'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Solo characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn solo_char(c: char) -> bool {
    match c {
        c if cut_char(c) => true,
        c if open_char(c) => true,
        c if close_char(c) => true,
        c if comma_char(c) => true,
        c if semicolon_char(c) => true,
        c if open_list_char(c) => true,
        c if close_list_char(c) => true,
        c if open_curly_char(c) => true,
        c if close_curly_char(c) => true,
        c if head_tail_separator_char(c) => true,
        c if end_line_comment_char(c) => true,
        _ => false,
    }
}

pub const fn cut_char(c: char) -> bool {
    c == '!'
}
pub const fn open_char(c: char) -> bool {
    c == '('
}
pub const fn close_char(c: char) -> bool {
    c == ')'
}
pub const fn comma_char(c: char) -> bool {
    c == ','
}
pub const fn semicolon_char(c: char) -> bool {
    c == ';'
}
pub const fn open_list_char(c: char) -> bool {
    c == '['
}
pub const fn close_list_char(c: char) -> bool {
    c == ']'
}
pub const fn open_curly_char(c: char) -> bool {
    c == '{'
}
pub const fn close_curly_char(c: char) -> bool {
    c == '}'
}
pub const fn head_tail_separator_char(c: char) -> bool {
    c == '|'
}
pub const fn end_line_comment_char(c: char) -> bool {
    c == '%'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Layout characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn layout_char(c: char) -> bool {
    match c {
        c if space_char(c) => true,
        c if horizontal_tab_char(c) => true,
        c if new_line_char(c) => true,
        _ => false,
    }
}

pub const fn space_char(c: char) -> bool {
    c == ' '
}
pub const fn horizontal_tab_char(c: char) -> bool {
    c == '\t'
}
pub const fn new_line_char(c: char) -> bool {
    c == '\n'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Meta characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn meta_char(c: char) -> bool {
    match c {
        c if backslash_char(c) => true,
        c if single_quote_char(c) => true,
        c if double_quote_char(c) => true,
        c if back_quote_char(c) => true,
        _ => false,
    }
}
pub const fn backslash_char(c: char) -> bool {
    c == '\\'
}
pub const fn single_quote_char(c: char) -> bool {
    c == '\''
}
pub const fn double_quote_char(c: char) -> bool {
    c == '"'
}
pub const fn back_quote_char(c: char) -> bool {
    c == '`'
}
