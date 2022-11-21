use prolog_number::{Float, Integer, Number};
use prolog_stream::Stream;

use crate::term::{Atom, Num, Var};

use std::error;
use std::fmt::{self, Debug, Display};
use std::io;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    UnexpectedEof,

    BackQuotedString,
    // ExpectedSingleQuote,
    FloatOverflow,
    InvalidFloat,
    InvalidCharacterCode,
    UnclosedComment,
    UnclosedBackQuote,
    UnclosedDoubleQuote,
    UnclosedSingleQuote,
    UnexpectedChar(char),
    UnknownEscapeSequence,
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(_) => f.debug_tuple("io").finish(),
            Error::UnexpectedEof => f.debug_tuple("unexpected_eof").finish(),
            Error::BackQuotedString => {
                f.debug_tuple("back_quoted_string").finish()
            }
            // Error::ExpectedSingleQuote => {
            //     f.debug_tuple("expected_single_quote").finish()
            // }
            Error::FloatOverflow => f.debug_tuple("float_overflow").finish(),
            Error::InvalidFloat => f.debug_tuple("invalid_float").finish(),
            Error::InvalidCharacterCode => {
                f.debug_tuple("invalid_character_code").finish()
            }
            Error::UnclosedComment => {
                f.debug_tuple("unclosed_comment").finish()
            }
            Error::UnclosedBackQuote => {
                f.debug_tuple("unclosed_back_quote").finish()
            }
            Error::UnclosedDoubleQuote => {
                f.debug_tuple("unclosed_double_quote").finish()
            }
            Error::UnclosedSingleQuote => {
                f.debug_tuple("unclosed_single_quote").finish()
            }
            Error::UnexpectedChar(_) => {
                f.debug_tuple("unexpected_char").finish()
            }
            Error::UnknownEscapeSequence => {
                f.debug_tuple("unknown_escape_sequence").finish()
            }
        }
    }
}

impl error::Error for Error {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
    Comma,
    End,
}

#[derive(Debug)]
pub struct Lexer<'read> {
    stack: Vec<char>,
    stream: &'read mut Stream,
}

impl<'read> Lexer<'read> {
    pub fn new(stream: &'read mut Stream) -> Lexer<'read> {
        let stack = Vec::new();
        Lexer { stack, stream }
    }

    fn next_char(&mut self) -> Result<char, Error> {
        match self.stack.pop() {
            Some(c) => Ok(c),
            None => match self.stream.next_char() {
                Some(Ok(c)) => Ok(c),
                Some(Err(e)) => Err(Error::Io(e)),
                None => Err(Error::UnexpectedEof),
            },
        }
    }

    fn peek_char(&mut self) -> Result<Option<char>, Error> {
        match self.stack.last() {
            Some(c) => Ok(Some(*c)),
            None => match self.stream.peek_char() {
                Some(Ok(c)) => Ok(Some(c)),
                Some(Err(e)) => Err(Error::Io(e)),
                None => Ok(None),
            },
        }
    }

    pub fn empty_stack(&self) -> bool {
        self.stack.is_empty()
    }

    pub fn is_eof(&mut self) -> bool {
        self.stack.is_empty() && self.stream.peek_char().is_none()
    }

    pub fn token(&mut self) -> Result<Token, Error> {
        let mut c = self.next_char()?;
        let mut peek;
        let mut layout = false;
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Layout text.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        loop {
            peek = self.peek_char()?;
            match (c, peek) {
                (c0, Some(c1)) if layout_char(c0) => {
                    layout = true;
                    c = self.next_char()?;
                    debug_assert!(c1 == c)
                }
                (c0, None) if layout_char(c0) => {
                    return match self.next_char() {
                        Err(Error::UnexpectedEof) => Err(Error::UnexpectedEof),
                        result => panic!("Unexpected char: {:?}", result),
                    }
                }
                (c0, _) if end_line_comment_char(c0) => {
                    layout = true;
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
        let token = match (c, peek) {
            (c, Some(ch))
                if end_char(c)
                    && (layout_char(ch) || end_line_comment_char(ch)) =>
            {
                Token::End
            }
            (c, None) if end_char(c) => Token::End,
            /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                Names.
            - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
            (c, _) if small_letter_char(c) => self.letter_digit_token(c)?,
            (c, _) if graphic_token_char(c) => self.graphic_token(c)?,
            (c, _) if single_quote_char(c) => self.quoted_token()?,
            (c, _) if semicolon_char(c) => Token::Atom(Atom::from(";")),
            (c, _) if cut_char(c) => Token::Atom(Atom::from("!")),
            /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                Variable.
            - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
            (c, _) if capital_letter_char(c) || variable_indicator_char(c) => {
                self.variable_token(c)?
            }
            /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                Numbers.
            - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
            (c, Some(ch)) if c == '0' && single_quote_char(ch) => {
                let _ = self.next_char();
                let c0;
                // This shouldn't loop.
                loop {
                    let c = match self.peek_char()? {
                        Some(c) => c,
                        None => {
                            c0 = 0 as char;
                            self.stack.push('\'');
                            break;
                        }
                    };
                    let _ = self.next_char();
                    if let Some(ch) = self.non_quote_char(c)? {
                        c0 = ch;
                    } else {
                        match c {
                            // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
                            c if single_quote_char(c) => {
                                match self.peek_char()? {
                                    Some(ch) if single_quote_char(ch) => {
                                        let _ = self.next_char();
                                        c0 = c;
                                    }
                                    // _ => return Err(Error::ExpectedSingleQuote),
                                    _ => {
                                        c0 = 0 as char;
                                        self.stack.extend(['\'', '\'']);
                                    }
                                }
                            }
                            c if double_quote_char(c) => c0 = c,
                            c if back_quote_char(c) => c0 = c,
                            c => {
                                c0 = 0 as char;
                                self.stack.push(c);
                                self.stack.push('\'');
                            }
                        }
                    }
                    break;
                }
                let n = Number::from(c0 as u32);
                Token::Number(Num::from(n))
            }
            (c, Some(ch)) if binary_constant_indicator(c, ch) => {
                let _ = self.next_char();
                match self.integer_token(2, binary_digit_char) {
                    Ok(token) => token,
                    Err(_) => {
                        self.stack.push(ch);
                        let n = Num::from(Number::from(0));
                        Token::Number(n)
                    }
                }
            }
            (c, Some(ch)) if octal_constant_indicator(c, ch) => {
                let _ = self.next_char();
                match self.integer_token(8, octal_digit_char) {
                    Ok(token) => token,
                    Err(_) => {
                        self.stack.push(ch);
                        let n = Num::from(Number::from(0));
                        Token::Number(n)
                    }
                }
            }
            (c, Some(ch)) if hexadecimal_constant_indicator(c, ch) => {
                let _ = self.next_char();
                match self.integer_token(16, hexadecimal_digit_char) {
                    Ok(token) => token,
                    Err(_) => {
                        self.stack.push(ch);
                        let n = Num::from(Number::from(0));
                        Token::Number(n)
                    }
                }
            }
            (c0, _) if decimal_digit_char(c0) => self.number_token(c0)?,
            /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                Quoted characters.
            - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
            (c, _) if double_quote_char(c) => {
                self.double_quoted_list_token()?
            }
            (c, _) if back_quote_char(c) => self.back_quoted_string()?,
            /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
                Other tokens.
            - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
            (c, _) if open_char(c) => {
                if layout {
                    Token::Open
                } else {
                    Token::OpenCt
                }
            }
            (c, _) if close_char(c) => Token::Close,
            (c, _) if open_list_char(c) => Token::OpenList,
            (c, _) if close_list_char(c) => Token::CloseList,
            (c, _) if open_curly_char(c) => Token::OpenCurly,
            (c, _) if close_curly_char(c) => Token::CloseCurly,
            (c, _) if head_tail_separator_char(c) => Token::HtSep,
            (c, _) if comma_char(c) => Token::Comma,
            (c, _) => return Err(Error::UnexpectedChar(c)),
        };
        Ok(token)
    }

    fn single_line_comment(&mut self) -> Result<(), Error> {
        loop {
            match self.next_char()? {
                c if new_line_char(c) => break,
                c if comment_text(c) => (),
                c => return Err(Error::UnexpectedChar(c)),
            }
        }
        Ok(())
    }

    fn bracketed_comment(&mut self) -> Result<(), Error> {
        loop {
            let c = match self.peek_char()? {
                Some(c) => c,
                None => return Err(Error::UnclosedComment),
            };
            let _ = self.next_char();
            let peek = self.peek_char()?;
            match (c, peek) {
                (c, Some(ch)) if comment_close(c, ch) => {
                    let _ = self.next_char();
                    break;
                }
                (c0, Some(_)) if comment_text(c0) => (),
                (_, None) => return Err(Error::UnclosedComment),
                (c, _) => return Err(Error::UnexpectedChar(c)),
            }
        }
        Ok(())
    }

    fn letter_digit_token(&mut self, c: char) -> Result<Token, Error> {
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

    fn graphic_token(&mut self, c: char) -> Result<Token, Error> {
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

    fn number_token(&mut self, c0: char) -> Result<Token, Error> {
        let mut num = String::with_capacity(16);
        num.push(c0);
        let decimal_digits = |lexer: &mut Lexer, num: &mut String| {
            let mut n = 0;
            loop {
                match lexer.peek_char()? {
                    Some(c) if decimal_digit_char(c) => num.push(c),
                    Some(_) | None => break,
                }
                let _ = lexer.next_char();
                n += 1;
            }
            Ok(n)
        };
        let undo = |lexer: &mut Lexer, num: &mut String| loop {
            let c = num.pop().unwrap();
            if decimal_digit_char(c) {
                num.push(c);
                break;
            }
            lexer.stack.push(c);
        };

        let mut integer = true;
        // This shouldn't loop.
        loop {
            let _ = decimal_digits(self, &mut num)?;
            match self.peek_char()? {
                Some(c) if decimal_point_char(c) => {
                    let _ = self.next_char();
                    num.push(c);
                }
                Some(_) | None => break,
            }
            match decimal_digits(self, &mut num)? {
                0 => {
                    // Undo the point.
                    undo(self, &mut num);
                    // self.stack.push(num.pop().unwrap());
                    break;
                }
                _ => (),
            }
            integer = false;
            match self.peek_char()? {
                Some(c) if exponent_char(c) => {
                    let _ = self.next_char();
                    num.push(c);
                    match self.peek_char()? {
                        Some(c) if sign_char(c) => {
                            let _ = self.next_char();
                            num.push(c);
                        }
                        Some(_) | None => (),
                    }
                }
                Some(_) | None => break,
            }
            match decimal_digits(self, &mut num)? {
                0 => {
                    // Undo the exponent and also the sign if present.
                    undo(self, &mut num);
                    // self.stack.push(num.pop().unwrap());
                }
                _ => (),
            }
            break;
        }
        if integer {
            let n: Integer = num.parse().unwrap();
            let n = Number::from(n);
            Ok(Token::Number(Num::from(n)))
        } else {
            let f = match num.parse::<f64>() {
                Ok(f) if f.is_finite() => f,
                Ok(_) => return Err(Error::FloatOverflow),
                Err(_) => return Err(Error::InvalidFloat),
            };
            let n = Number::from(Float::from(f));
            Ok(Token::Number(Num::from(n)))
        }
    }

    /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        Quoted characters.
    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

    fn escape_char<F>(&mut self, radix: u32, f: F) -> Result<char, Error>
    where
        F: Fn(char) -> bool,
    {
        let mut buffer = String::with_capacity(16);
        // This loop could be finite.
        loop {
            let c = match self.peek_char()? {
                Some(c) => c,
                None => return Err(Error::InvalidCharacterCode),
            };
            let _ = self.next_char();
            match c {
                c if f(c) => buffer.push(c),
                c if backslash_char(c) => break,
                // c => return Err(Error::UnexpectedChar(c)),
                _ => return Err(Error::InvalidCharacterCode),
            }
        }
        match u32::from_str_radix(&buffer, radix) {
            Ok(n) => match char::try_from(n) {
                // Ok(c) if _char(c) => Ok(c),
                Ok(c) => Ok(c),
                Err(_) => Err(Error::InvalidCharacterCode),
            },
            Err(_) => Err(Error::InvalidCharacterCode),
        }
    }

    fn non_quote_char(&mut self, c: char) -> Result<Option<char>, Error> {
        match c {
            c if graphic_char(c)
                || alphanumeric_char(c)
                || solo_char(c)
                || space_char(c) =>
            {
                Ok(Some(c))
            }
            c if backslash_char(c) => {
                let ch = match self.peek_char()? {
                    Some(ch) => ch,
                    None => return Ok(None),
                };
                match ch {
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
                        Ok(Some(self.escape_char(8, octal_digit_char)?))
                    }
                    c if symbolic_hexadecimal_char(c) => {
                        let _ = self.next_char();
                        Ok(Some(self.escape_char(16, hexadecimal_digit_char)?))
                    }
                    c if new_line_char(c) => Ok(None),
                    _ => Err(Error::UnknownEscapeSequence),
                }
            }
            _ => Ok(None),
        }
    }

    fn quoted_token(&mut self) -> Result<Token, Error> {
        let mut s = String::new();
        loop {
            let c = match self.peek_char()? {
                Some(c) => c,
                None => return Err(Error::UnclosedSingleQuote),
            };
            let _ = self.next_char();
            if let Some(ch) = self.non_quote_char(c)? {
                s.push(ch);
                continue;
            }
            match c {
                // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
                c if single_quote_char(c) => match self.peek_char()? {
                    Some(peek) if single_quote_char(peek) => {
                        let _ = self.next_char();
                        s.push(c);
                        continue;
                    }
                    _ => break,
                },
                c if double_quote_char(c) => {
                    s.push(c);
                    continue;
                }
                c if back_quote_char(c) => {
                    s.push(c);
                    continue;
                }
                c if backslash_char(c) => match self.peek_char()? {
                    Some(c) if new_line_char(c) => {
                        let _ = self.next_char();
                        continue;
                    }
                    Some(c) => return Err(Error::UnexpectedChar(c)),
                    None => return Err(Error::UnclosedSingleQuote),
                },
                c => return Err(Error::UnexpectedChar(c)),
            }
        }
        Ok(Token::Atom(Atom::from(s)))
    }

    fn variable_token(&mut self, c: char) -> Result<Token, Error> {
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
    ) -> Result<Token, Error>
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
        if !num.is_empty() {
            let n: Integer = Integer::from_str_radix(&num, radix).unwrap();
            let n = Number::from(n);
            Ok(Token::Number(Num::from(n)))
        } else {
            match self.peek_char()? {
                Some(c) => Err(Error::UnexpectedChar(c)),
                None => Err(Error::UnexpectedEof),
            }
        }
    }

    /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        Double quoted lists.
    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
    fn double_quoted_list_token(&mut self) -> Result<Token, Error> {
        let mut s = String::new();
        loop {
            let c = match self.peek_char()? {
                Some(c) => c,
                None => return Err(Error::UnclosedDoubleQuote),
            };
            let _ = self.next_char();
            if let Some(ch) = self.non_quote_char(c)? {
                s.push(ch);
                continue;
            }
            match c {
                // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
                c if single_quote_char(c) => {
                    s.push(c);
                    continue;
                }
                c if double_quote_char(c) => match self.peek_char()? {
                    Some(peek) if double_quote_char(peek) => {
                        let _ = self.next_char();
                        s.push(c);
                        continue;
                    }
                    _ => break,
                },
                c if back_quote_char(c) => {
                    s.push(c);
                    continue;
                }
                c if backslash_char(c) => match self.peek_char()? {
                    Some(c) if new_line_char(c) => {
                        let _ = self.next_char();
                        continue;
                    }
                    Some(c) => return Err(Error::UnexpectedChar(c)),
                    None => return Err(Error::UnclosedDoubleQuote),
                },
                c => return Err(Error::UnexpectedChar(c)),
            }
        }
        Ok(Token::DoubleQuotedList(s))
    }

    /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
        Back quoted strings.
    - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
    fn back_quoted_string(&mut self) -> Result<Token, Error> {
        let mut s = String::new();
        loop {
            let c = match self.peek_char()? {
                Some(c) => c,
                None => return Err(Error::UnclosedBackQuote),
            };
            let _ = self.next_char();
            if let Some(ch) = self.non_quote_char(c)? {
                s.push(ch);
                continue;
            }
            match c {
                // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
                c if single_quote_char(c) => {
                    s.push(c);
                    continue;
                }
                c if double_quote_char(c) => {
                    s.push(c);
                    continue;
                }
                c if back_quote_char(c) => match self.peek_char()? {
                    Some(peek) if back_quote_char(peek) => {
                        let _ = self.next_char();
                        s.push(c);
                        continue;
                    }
                    _ => break,
                },
                c if backslash_char(c) => match self.peek_char()? {
                    Some(c) if new_line_char(c) => {
                        let _ = self.next_char();
                        continue;
                    }
                    Some(c) => return Err(Error::UnexpectedChar(c)),
                    None => return Err(Error::UnclosedDoubleQuote),
                },
                c => return Err(Error::UnexpectedChar(c)),
            }
        }
        // Validated the string.
        Err(Error::BackQuotedString)
        // Ok(Token::DoubleQuotedList(s))
    }
}

pub const fn prolog_char(c: char) -> bool {
    _char(c)
}

const fn comment_open(c0: char, c1: char) -> bool {
    comment_1_char(c0) && comment_2_char(c1)
}
const fn comment_close(c0: char, c1: char) -> bool {
    comment_2_char(c0) && comment_1_char(c1)
}
const fn comment_text(_: char) -> bool {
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

pub const fn symbolic_control_char(c: char) -> bool {
    match c {
        'a' | 'b' | 'f' | 'r' | 't' | 'n' | 'v' => true,
        _ => false,
    }
}

pub const fn symbolic_hexadecimal_char(c: char) -> bool {
    c == 'x'
}

pub const fn variable_indicator_char(c: char) -> bool {
    underscore_char(c)
}

const fn binary_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'b'
}
const fn octal_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'o'
}
const fn hexadecimal_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'x'
}

pub const fn sign_char(c: char) -> bool {
    positive_sign_char(c) || negative_sign_char(c)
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
    graphic_char(c)
        || alphanumeric_char(c)
        || solo_char(c)
        || layout_char(c)
        || meta_char(c)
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
    alpha_char(c) || decimal_digit_char(c)
}

pub const fn alpha_char(c: char) -> bool {
    letter_char(c) || underscore_char(c)
}

pub const fn letter_char(c: char) -> bool {
    capital_letter_char(c) || small_letter_char(c)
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
    cut_char(c)
        || open_char(c)
        || close_char(c)
        || comma_char(c)
        || semicolon_char(c)
        || open_list_char(c)
        || close_list_char(c)
        || open_curly_char(c)
        || close_curly_char(c)
        || head_tail_separator_char(c)
        || end_line_comment_char(c)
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
    space_char(c) || horizontal_tab_char(c) || new_line_char(c)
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
    backslash_char(c)
        || single_quote_char(c)
        || double_quote_char(c)
        || back_quote_char(c)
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
