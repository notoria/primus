use ordered_float::OrderedFloat;

use crate::ast::{Constant, ExSpecifier, Fixity, ParserError, Term, *};
use crate::interner::{Interner, Sym};
use crate::lexer::{Lexer, LexerFlags, Token};
use crate::ops::Ops;

use std::io::Read;
use std::mem::swap;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq)]
enum TokenType {
    Term,
    Open,
    OpenCT,
    OpenList,          // '['
    OpenCurly,         // '{'
    HeadTailSeparator, // '|'
    Comma,             // ','
    Close,
    CloseList,  // ']'
    CloseCurly, // '}'
    End,
}

impl TokenType {
    fn is_sep(self) -> bool {
        match self {
            TokenType::HeadTailSeparator
            | TokenType::OpenCT
            | TokenType::Open
            | TokenType::Close
            | TokenType::OpenList
            | TokenType::CloseList
            | TokenType::OpenCurly
            | TokenType::CloseCurly
            | TokenType::Comma => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct TokenDesc {
    tt: TokenType,
    priority: Priority,
    spec: ExSpecifier,
}

pub fn get_clause_spec(
    name: Sym,
    arity: usize,
    ops: &Ops,
) -> Option<(Priority, Specifier)> {
    match arity {
        1 => {
            /* This is a clause with an operator principal functor. Prefix
             * operators are supposed over post.
             */
            if let Some(pri_spec) = ops.get(&(name, Fixity::Pre)).cloned() {
                return Some(pri_spec);
            }

            if let Some(pri_spec) = ops.get(&(name, Fixity::Post)).cloned() {
                return Some(pri_spec);
            }
        }
        2 => {
            if let Some(pri_spec) = ops.get(&(name, Fixity::In)).cloned() {
                return Some(pri_spec);
            }
        }
        _ => {}
    };

    None
}

pub fn get_desc(
    interner: &Interner,
    name: Sym,
    ops: &Ops,
) -> Option<Vec<OpDesc>> {
    let mut list = Vec::with_capacity(2);

    if let Some((pri, spec)) = ops.get(&(name.clone(), Fixity::Pre)).cloned() {
        if pri > 0 {
            // op_desc.pre = pri;
            // op_desc.spec |= spec;
            list.push(OpDesc {
                pre: pri,
                inf: 0,
                post: 0,
                spec: ExSpecifier::Specifier(spec),
            })
        } else if interner.resolve(name).unwrap() == "-" {
            // op_desc.spec |= NEGATIVE_SIGN;
            list.push(OpDesc {
                pre: 0,
                inf: 0,
                post: 0,
                spec: ExSpecifier::NegSign,
            })
        }
    }

    if let Some((pri, spec)) = ops.get(&(name, Fixity::Post)).cloned() {
        if pri > 0 {
            // op_desc.post = pri;
            // op_desc.spec |= spec;
            list.push(OpDesc {
                pre: 0,
                inf: 0,
                post: pri,
                spec: ExSpecifier::Specifier(spec),
            })
        }
    }

    if let Some((pri, spec)) = ops.get(&(name, Fixity::In)).cloned() {
        if pri > 0 {
            // op_desc.inf = pri;
            // op_desc.spec |= spec;
            list.push(OpDesc {
                pre: 0,
                inf: pri,
                post: 0,
                spec: ExSpecifier::Specifier(spec),
            })
        }
    }

    // if op_desc.pre + op_desc.post + op_desc.inf == 0
    //     && !op_desc.spec.is_negate()
    // {
    //     None
    // } else {
    //     Some(op_desc)
    // }
    if list.is_empty() {
        None
    } else {
        Some(list)
    }
}

fn affirm_xfx(
    priority: Priority,
    d2: TokenDesc,
    d3: TokenDesc,
    d1: TokenDesc,
) -> bool {
    d2.priority <= priority
        && d3.spec.is_term()
        && d1.spec.is_term()
        && d3.priority < d2.priority
        && d1.priority < d2.priority
}

fn affirm_yfx(
    priority: Priority,
    d2: TokenDesc,
    d3: TokenDesc,
    d1: TokenDesc,
) -> bool {
    d2.priority <= priority
        && ((d3.spec.is_term() && d3.priority < d2.priority)
            || (d3.spec.is_lterm() && d3.priority == d2.priority))
        && d1.spec.is_term()
        && d1.priority < d2.priority
}

fn affirm_xfy(
    priority: Priority,
    d2: TokenDesc,
    d3: TokenDesc,
    d1: TokenDesc,
) -> bool {
    d2.priority < priority
        && d3.spec.is_term()
        && d3.priority < d2.priority
        && d1.spec.is_term()
        && d1.priority <= d2.priority
}

fn affirm_yf(d1: TokenDesc, d2: TokenDesc) -> bool {
    let is_valid_lterm = d2.spec.is_lterm() && d2.priority == d1.priority;
    (d2.spec.is_term() && d2.priority < d1.priority) || is_valid_lterm
}

fn affirm_xf(d1: TokenDesc, d2: TokenDesc) -> bool {
    d2.spec.is_term() && d2.priority < d1.priority
}

fn affirm_fy(priority: Priority, d1: TokenDesc, d2: TokenDesc) -> bool {
    d2.priority < priority && d1.spec.is_term() && d1.priority <= d2.priority
}

fn affirm_fx(priority: Priority, d1: TokenDesc, d2: TokenDesc) -> bool {
    d2.priority <= priority && d1.spec.is_term() && d1.priority < d2.priority
}

fn sep_to_atom(tt: TokenType) -> Option<Atom> {
    match tt {
        TokenType::Open | TokenType::OpenCT => Some(Atom::from("(")),
        TokenType::Close => Some(Atom::from(")")),
        TokenType::OpenList => Some(Atom::from("[")),
        TokenType::CloseList => Some(Atom::from("]")),
        TokenType::OpenCurly => Some(Atom::from("{")),
        TokenType::CloseCurly => Some(Atom::from("}")),
        TokenType::HeadTailSeparator => Some(Atom::from("|")),
        TokenType::Comma => Some(Atom::from(",")),
        TokenType::End => Some(Atom::from(".")),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OpDesc {
    pub pre: Priority,
    pub inf: Priority,
    pub post: Priority,
    pub spec: ExSpecifier,
    // pub spec: Vec<ExSpecifier>,
}

#[derive(Debug)]
pub struct Parser<'a, R: Read> {
    lexer: Lexer<'a, R>,
    tokens: Vec<Token>,
    stack: Vec<TokenDesc>,
    terms: Vec<Term>,
    ops: &'a Ops,
}

fn read_tokens<'a, R: Read>(
    lexer: &mut Lexer<'a, R>,
) -> Result<Vec<Token>, ParserError> {
    let mut tokens = vec![];

    loop {
        let token = lexer.next_token()?;
        let at_end = Token::End == token;

        tokens.push(token);

        if at_end {
            break;
        }
    }

    tokens.reverse();

    Ok(tokens)
}

impl<'a, R: Read> Parser<'a, R> {
    pub fn new(
        interner: &'a mut Interner,
        stream: &'a mut ParsingStream<R>,
        flags: LexerFlags,
        ops: &'a Ops,
    ) -> Self {
        Parser {
            lexer: Lexer::new(interner, flags, stream),
            ops,
            tokens: vec![],
            stack: Vec::new(),
            terms: Vec::new(),
        }
    }

    #[inline]
    pub fn line_num(&self) -> usize {
        self.lexer.line_num
    }

    #[inline]
    pub fn col_num(&self) -> usize {
        self.lexer.col_num
    }

    #[inline]
    pub fn get_interner(&self) -> Interner {
        self.lexer.interner.clone()
    }

    #[inline]
    pub fn set_interner(&'a mut self, interner: &'a mut Interner) {
        self.lexer.interner = interner;
    }

    fn get_term_name(
        &mut self,
        td: TokenDesc,
    ) -> Option<(Sym, Option<(Priority, Specifier)>)> {
        match td.tt {
            TokenType::HeadTailSeparator => {
                let atom = self.lexer.interner.get_or_intern(Atom::from("|"));
                Some((
                    atom,
                    Some((td.priority, td.spec.get_specifier().unwrap())),
                ))
            }
            TokenType::Comma => {
                let atom = self.lexer.interner.get_or_intern(Atom::from(","));
                Some((atom, Some((1000, Specifier::XFY))))
            }
            TokenType::Term => match self.terms.pop() {
                Some(Term::Constant(Constant::Atom(sym))) => {
                    let _op_desc = get_desc(self.lexer.interner, sym, self.ops);
                    // eprintln!("{:?} {:?}, {:?}", td, op_desc, self.lexer.interner.resolve(sym));
                    Some((
                        sym,
                        Some((td.priority, td.spec.get_specifier().unwrap())),
                    ))
                }
                Some(term) => {
                    self.terms.push(term);
                    None
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn push_binary_op(&mut self, td: TokenDesc, spec: ExSpecifier) {
        if let Some(arg2) = self.terms.pop() {
            // TODO: Inspect this.
            if let Some((name, _shared_op_desc)) = self.get_term_name(td) {
                if let Some(arg1) = self.terms.pop() {
                    let term = Term::Clause(name, vec![arg1, arg2]);

                    self.terms.push(term);
                    self.stack.push(TokenDesc {
                        tt: TokenType::Term,
                        priority: td.priority,
                        spec,
                    });
                }
            }
        }
    }

    fn push_unary_op(
        &mut self,
        td: TokenDesc,
        spec: ExSpecifier,
        assoc: ExSpecifier,
    ) {
        // eprintln!("unary --> td: {:?}, spec: {:?}", td, spec);
        if let Some(mut arg1) = self.terms.pop() {
            if let Some(mut name) = self.terms.pop() {
                if assoc.is_postfix() {
                    swap(&mut arg1, &mut name);
                }

                if let Term::Constant(Constant::Atom(name)) = name {
                    let term = Term::Clause(name, vec![arg1]);

                    self.terms.push(term);
                    self.stack.push(TokenDesc {
                        tt: TokenType::Term,
                        priority: td.priority,
                        spec,
                    });
                }
            }
        }
    }

    fn promote_atom_op(
        &mut self,
        atom: Sym,
        priority: Priority,
        assoc: ExSpecifier,
        _op: Option<(Priority, Specifier)>,
    ) {
        // let spec = ops_val.map(|ops_val| ops_val.shared_op_desc());

        self.terms.push(Term::Constant(Constant::Atom(atom)));
        self.stack.push(TokenDesc {
            tt: TokenType::Term,
            priority,
            spec: assoc,
        });
    }

    fn shift(&mut self, token: Token, priority: Priority, spec: ExSpecifier) {
        let tt = match token {
            Token::Constant(Constant::String(s))
                if self.lexer.flags.double_quotes.is_codes() =>
            {
                let mut list = Term::Constant(Constant::EmptyList);

                for c in s.chars().rev() {
                    list = Term::Cons(
                        Box::new(Term::Constant(Constant::Fixnum(c as isize))),
                        Box::new(list),
                    );
                }

                self.terms.push(list);
                TokenType::Term
            }
            Token::Constant(c) => {
                self.terms.push(Term::Constant(c));
                TokenType::Term
            }
            Token::Var(sym) => {
                let v = self.lexer.interner.resolve(sym).unwrap();
                if v == "_" {
                    self.terms.push(Term::AnonVar);
                } else {
                    self.terms.push(Term::Var(sym));
                }

                TokenType::Term
            }
            Token::Comma => TokenType::Comma,
            Token::Open => TokenType::Open,
            Token::Close => TokenType::Close,
            Token::OpenCT => TokenType::OpenCT,
            Token::HeadTailSeparator => TokenType::HeadTailSeparator,
            Token::OpenList => TokenType::OpenList,
            Token::CloseList => TokenType::CloseList,
            Token::OpenCurly => TokenType::OpenCurly,
            Token::CloseCurly => TokenType::CloseCurly,
            Token::End => TokenType::End,
        };

        self.stack.push(TokenDesc { tt, priority, spec });
    }

    fn reduce_op(&mut self, priority: Priority) {
        loop {
            if let Some(desc1) = self.stack.pop() {
                if let Some(desc2) = self.stack.pop() {
                    if let Some(desc3) = self.stack.pop() {
                        if desc2.spec.is_xfx()
                            && affirm_xfx(priority, desc2, desc3, desc1)
                        {
                            self.push_binary_op(desc2, ExSpecifier::LTerm);
                            continue;
                        } else if desc2.spec.is_yfx()
                            && affirm_yfx(priority, desc2, desc3, desc1)
                        {
                            self.push_binary_op(desc2, ExSpecifier::LTerm);
                            continue;
                        } else if desc2.spec.is_xfy()
                            && affirm_xfy(priority, desc2, desc3, desc1)
                        {
                            self.push_binary_op(desc2, ExSpecifier::Term);
                            continue;
                        } else {
                            self.stack.push(desc3);
                        }
                    }

                    if desc1.spec.is_yf() && affirm_yf(desc1, desc2) {
                        self.push_unary_op(
                            desc1,
                            ExSpecifier::LTerm,
                            ExSpecifier::Specifier(Specifier::YF),
                        );
                        continue;
                    } else if desc1.spec.is_xf() && affirm_xf(desc1, desc2) {
                        self.push_unary_op(
                            desc1,
                            ExSpecifier::LTerm,
                            ExSpecifier::Specifier(Specifier::XF),
                        );
                        continue;
                    } else if desc2.spec.is_fy()
                        && affirm_fy(priority, desc1, desc2)
                    {
                        self.push_unary_op(
                            desc2,
                            ExSpecifier::Term,
                            ExSpecifier::Specifier(Specifier::FY),
                        );
                        continue;
                    } else if desc2.spec.is_fx()
                        && affirm_fx(priority, desc1, desc2)
                    {
                        self.push_unary_op(
                            desc2,
                            ExSpecifier::Term,
                            ExSpecifier::Specifier(Specifier::FX),
                        );
                        continue;
                    } else {
                        self.stack.push(desc2);
                        self.stack.push(desc1);
                    }
                } else {
                    self.stack.push(desc1);
                }
            }

            break;
        }
    }

    fn compute_arity_in_brackets(&self) -> Option<usize> {
        let mut arity = 0;

        for (i, desc) in self.stack.iter().rev().enumerate() {
            if i % 2 == 0 {
                // expect a term or non-comma operator.
                if let TokenType::Comma = desc.tt {
                    return None;
                } else if desc.spec.is_term()
                    || desc.spec.is_op()
                    || desc.spec.is_negate()
                {
                    arity += 1;
                } else {
                    return None;
                }
            } else {
                if desc.tt == TokenType::OpenCT {
                    return Some(arity);
                }

                if let TokenType::Comma = desc.tt {
                    continue;
                } else {
                    return None;
                }
            }
        }

        None
    }

    fn reduce_term(&mut self) -> bool {
        if self.stack.is_empty() {
            return false;
        }

        self.reduce_op(999);

        let arity = match self.compute_arity_in_brackets() {
            Some(arity) => arity,
            None => return false,
        };

        if self.stack.len() > 2 * arity {
            let idx = self.stack.len() - 2 * arity - 1;

            if self.stack[idx].spec.is_infix() && idx > 0 {
                if !self.stack[idx - 1].spec.is_op()
                    && !self.stack[idx - 1].tt.is_sep()
                {
                    return false;
                }
            }

            if arity >= 2
                && self.stack[idx].spec.is_prefix()
                && self.stack[idx].priority > 0
            {
                return false;
            }
        } else {
            return false;
        }

        let stack_len = self.stack.len() - 2 * arity - 1;
        let idx = self.terms.len() - arity;

        if TokenType::Term == self.stack[stack_len].tt {
            if self.atomize_term(&self.terms[idx - 1]).is_some() {
                self.stack.truncate(stack_len + 1);

                let mut subterms: Vec<_> = self.terms.drain(idx..).collect();

                if let Some(atom) =
                    self.terms.pop().and_then(|t| self.atomize_term(&t))
                {
                    // reduce the '.' functor to a cons cell if it applies.
                    if atom.as_str() == "." && subterms.len() == 2 {
                        let tail = subterms.pop().unwrap();
                        let head = subterms.pop().unwrap();

                        self.terms
                            .push(Term::Cons(Box::new(head), Box::new(tail)));
                    } else {
                        let id = self.lexer.interner.get_or_intern(atom);
                        // TODO: Inspect this.
                        let _spec =
                            get_clause_spec(id, subterms.len(), self.ops);
                        self.terms.push(Term::Clause(id, subterms));
                    }

                    if let Some(&mut TokenDesc {
                        ref mut priority,
                        ref mut spec,
                        ref mut tt,
                    }) = self.stack.last_mut()
                    {
                        *tt = TokenType::Term;
                        *priority = 0;
                        *spec = ExSpecifier::Term;
                    }

                    return true;
                }
            }
        }

        false
    }

    pub fn devour_whitespace(&mut self) -> Result<(), ParserError> {
        self.lexer.scan_for_layout()?;
        Ok(())
    }

    pub fn reset(&mut self) {
        self.stack.clear()
    }

    fn expand_comma_compacted_terms(&mut self, index: usize) -> usize {
        if let Some(term) = self.terms.pop() {
            let op_desc = self.stack[index - 1];

            if 0 < op_desc.priority
                && op_desc.priority < self.stack[index].priority
            {
                /* '|' is a head-tail separator here, not
                 * an operator, so expand the
                 * terms it compacted out again. */
                match (term.name(), term.arity()) {
                    (Some(name), 2)
                        if self.lexer.interner.resolve(name).unwrap()
                            == "," =>
                    {
                        let terms =
                            unfold_by_str(self.lexer.interner, term, ",");
                        let arity = terms.len() - 1;

                        self.terms.extend(terms.into_iter());
                        return arity;
                    }
                    _ => {}
                }
            }

            self.terms.push(term);
        }

        0
    }

    fn compute_arity_in_list(&self) -> Option<usize> {
        let mut arity = 0;

        for (i, desc) in self.stack.iter().rev().enumerate() {
            if i % 2 == 0 {
                // expect a term or non-comma operator.
                if let TokenType::Comma = desc.tt {
                    return None;
                } else if desc.spec.is_term() || desc.spec.is_op() {
                    arity += 1;
                } else {
                    return None;
                }
            } else {
                if desc.tt == TokenType::HeadTailSeparator {
                    if arity == 1 {
                        continue;
                    }

                    return None;
                } else if desc.tt == TokenType::OpenList {
                    return Some(arity);
                } else if desc.tt != TokenType::Comma {
                    return None;
                }
            }
        }

        None
    }

    fn reduce_list(&mut self) -> Result<bool, ParserError> {
        if self.stack.is_empty() {
            return Ok(false);
        }

        if let Some(ref mut td) = self.stack.last_mut() {
            if td.tt == TokenType::OpenList {
                td.spec = ExSpecifier::Term;
                td.tt = TokenType::Term;
                td.priority = 0;

                self.terms.push(Term::Constant(Constant::EmptyList));
                return Ok(true);
            }
        }

        self.reduce_op(1000);

        let mut arity = match self.compute_arity_in_list() {
            Some(arity) => arity,
            None => return Ok(false),
        };

        // we know that self.stack.len() >= 2 by this point.
        let idx = self.stack.len() - 2;
        let list_len = self.stack.len() - 2 * arity;

        let end_term = if self.stack[idx].tt != TokenType::HeadTailSeparator {
            Term::Constant(Constant::EmptyList)
        } else {
            let term = match self.terms.pop() {
                Some(term) => term,
                _ => {
                    return Err(ParserError::IncompleteReduction(
                        self.lexer.line_num,
                        self.lexer.col_num,
                    ));
                }
            };

            if self.stack[idx].priority > 1000 {
                arity += self.expand_comma_compacted_terms(idx);
            }

            arity -= 1;

            term
        };

        let idx = self.terms.len() - arity;

        let list =
            self.terms.drain(idx..).rev().fold(end_term, |acc, t| {
                Term::Cons(Box::new(t), Box::new(acc))
            });

        self.stack.truncate(list_len);

        self.stack.push(TokenDesc {
            tt: TokenType::Term,
            priority: 0,
            spec: ExSpecifier::Term,
        });
        self.terms.push(list);

        Ok(true)
    }

    fn reduce_curly(&mut self) -> Result<bool, ParserError> {
        if self.stack.is_empty() {
            return Ok(false);
        }

        if let Some(ref mut td) = self.stack.last_mut() {
            if td.tt == TokenType::OpenCurly {
                td.tt = TokenType::Term;
                td.priority = 0;
                td.spec = ExSpecifier::Term;

                let atom = self.lexer.interner.get_or_intern(Atom::from("{}"));
                let term = Term::Constant(Constant::Atom(atom));
                self.terms.push(term);
                return Ok(true);
            }
        }

        self.reduce_op(1201);

        if self.stack.len() > 1 {
            if let Some(td) = self.stack.pop() {
                if let Some(ref mut oc) = self.stack.last_mut() {
                    if td.tt != TokenType::Term {
                        return Ok(false);
                    }

                    if oc.tt == TokenType::OpenCurly {
                        oc.tt = TokenType::Term;
                        oc.priority = 0;
                        oc.spec = ExSpecifier::Term;

                        let term = match self.terms.pop() {
                            Some(term) => term,
                            _ => {
                                return Err(ParserError::IncompleteReduction(
                                    self.lexer.line_num,
                                    self.lexer.col_num,
                                ));
                            }
                        };

                        self.terms.push(Term::Clause(
                            self.lexer.interner.get_or_intern(Atom::from("{}")),
                            vec![term],
                        ));

                        return Ok(true);
                    }
                }
            }
        }

        Ok(false)
    }

    fn reduce_brackets(&mut self) -> bool {
        if self.stack.is_empty() {
            return false;
        }

        self.reduce_op(1400);

        if self.stack.len() == 1 {
            return false;
        }

        let idx = self.stack.len() - 2;

        match self.stack.remove(idx) {
            td => match td.tt {
                TokenType::Open | TokenType::OpenCT => {
                    if self.stack[idx].tt == TokenType::Comma {
                        return false;
                    }

                    if let Some(atom) = sep_to_atom(self.stack[idx].tt) {
                        let atom = self.lexer.interner.get_or_intern(atom);
                        self.terms.push(Term::Constant(Constant::Atom(atom)));
                    }

                    self.stack[idx].spec = ExSpecifier::Term;
                    self.stack[idx].tt = TokenType::Term;
                    self.stack[idx].priority = 0;
                    true
                }
                _ => false,
            },
        }
    }

    fn shift_op(&mut self, name: Sym) -> Result<bool, ParserError> {
        // TODO: Make sure it's correct.
        // Order: Pre, Post, In.
        // eprintln!("neg: {:?} {:?}", name, self.lexer.interner.resolve(name));
        if let Some(mut ops) =
            get_desc(self.lexer.interner, name.clone(), self.ops)
        {
            // eprintln!("ops: {:?}", ops);
            let is_neg = ops.iter().any(|op| op.spec.is_negate());
            // eprintln!("neg: {}", is_neg);
            let mut pre_op = if ops[0].spec.is_prefix() {
                vec![ops.remove(0)]
            } else {
                Vec::new()
            };
            let mut inf_post_op = ops;
            // eprintln!("ops: {:?} {:?}", pre_op, inf_post_op);
            if (pre_op.len() > 0 && inf_post_op.len() > 0) || is_neg
            // if (op.pre > 0 && op.inf + op.post > 0) || op.spec.is_negate()
            {
                // debug_assert!((op.inf != op.post) || op.spec.is_negate());
                match *self.tokens.last().ok_or(ParserError::UnexpectedEof)? {
                    // do this when layout hasn't been inserted,
                    // ie. why we don't match on Token::Open.
                    Token::OpenCT => {
                        // can't be prefix, so either inf == 0
                        // or post == 0.

                        let op = inf_post_op.pop().unwrap();
                        let priority = op.inf + op.post;
                        self.reduce_op(priority);

                        let fixity =
                            op.spec.get_specifier().unwrap().to_fixity();

                        let pri_spec = self.ops.get(&(name, fixity)).cloned();

                        // debug_assert!(op.spec.is_infix() || op.spec.is_postfix());
                        self.promote_atom_op(name, priority, op.spec, pri_spec);
                    }
                    _ => {
                        // Order: Pre, Post, In.
                        // It's either Post or Infix.
                        let op = inf_post_op.pop().unwrap();
                        // println!("op: {:?}", op);
                        self.reduce_op(op.inf + op.post);

                        if let Some(TokenDesc { spec: pspec, .. }) =
                            self.stack.last().cloned()
                        {
                            // rterm.c: 412
                            if pspec.is_term() {
                                // let fixity = if op.inf > 0 {
                                //     Fixity::In
                                // } else {
                                //     Fixity::Post
                                // };
                                let fixity = op
                                    .spec
                                    .get_specifier()
                                    .unwrap()
                                    .to_fixity();
                                let pri_spec =
                                    self.ops.get(&(name, fixity)).cloned();

                                self.promote_atom_op(
                                    name,
                                    op.inf + op.post,
                                    op.spec,
                                    pri_spec,
                                );
                            } else {
                                // debug_assert!(op.spec.is_prefix() || op.spec.is_negate());
                                let pri_spec =
                                    self.ops.get(&(name, Fixity::Pre)).cloned();
                                self.promote_atom_op(
                                    name, op.pre, op.spec, pri_spec,
                                );
                            }
                        } else {
                            let op = pre_op.pop().unwrap();
                            // debug_assert!(op.spec.is_prefix() || op.spec.is_negate());
                            let pri_spec =
                                self.ops.get(&(name, Fixity::Pre)).cloned();
                            self.promote_atom_op(
                                name, op.pre, op.spec, pri_spec,
                            );
                        }
                    }
                }
            } else {
                // eprintln!("only here");
                let (op, pri_spec): (_, Option<(Priority, _)>) = match (inf_post_op.pop(), pre_op.pop()) {
                    (Some(op), _) => {
                        let pri = op.inf + op.post;
                        (op, Some((pri, (op.spec.get_specifier().unwrap()))))
                    }
                    (None, Some(op)) => {
                        (op, Some((op.pre, op.spec.get_specifier().unwrap())))
                    }
                    (None, None) => panic!(),
                };
                /*
                let op = inf_post_op.pop().unwrap();
                let pri_spec = self
                    .ops
                    .get(&(
                        name,
                        if op.pre + op.inf == 0 {
                            Fixity::Post
                        } else if op.post + op.pre == 0 {
                            Fixity::In
                        } else {
                            Fixity::Pre
                        },
                    ))
                    .cloned();
                // */

                self.reduce_op(op.pre + op.inf + op.post); // only one non-zero priority among these.
                self.promote_atom_op(
                    name,
                    op.pre + op.inf + op.post,
                    op.spec,
                    pri_spec,
                );
            }

            Ok(true)
        }
        /*
        {
            if (pre > 0 && inf + post > 0) || spec.is_negate() {
                match *self.tokens.last().ok_or(ParserError::UnexpectedEof)? {
                    // do this when layout hasn't been inserted,
                    // ie. why we don't match on Token::Open.
                    Token::OpenCT => {
                        // can't be prefix, so either inf == 0
                        // or post == 0.
                        self.reduce_op(inf + post);

                        let fixity =
                            if inf > 0 { Fixity::In } else { Fixity::Post };
                        let ops_val = self.ops.get(name.clone(), fixity);

                        self.promote_atom_op(
                            name,
                            inf + post,
                            spec & (XFX | XFY | YFX | YF | XF),
                            // spec.is_infix() && spec.is_postfix(),
                            ops_val,
                        );
                    }
                    _ => {
                        self.reduce_op(inf + post);

                        if let Some(TokenDesc { spec: pspec, .. }) =
                            self.stack.last().cloned()
                        {
                            // rterm.c: 412
                            if pspec.is_term() {
                                let fixity = if inf > 0 {
                                    Fixity::In
                                } else {
                                    Fixity::Post
                                };
                                let ops_val =
                                    self.ops.get(name.clone(), fixity);

                                self.promote_atom_op(
                                    name,
                                    inf + post,
                                    spec & (XFX | XFY | YFX | XF | YF),
                                    ops_val,
                                );
                            } else {
                                let ops_val =
                                    self.ops.get(name.clone(), Fixity::Pre);
                                self.promote_atom_op(
                                    name,
                                    pre,
                                    spec & (FX | FY | NEGATIVE_SIGN),
                                    ops_val,
                                );
                            }
                        } else {
                            let ops_val =
                                self.ops.get(name.clone(), Fixity::Pre);
                            self.promote_atom_op(
                                name,
                                pre,
                                spec & (FX | FY | NEGATIVE_SIGN),
                                ops_val,
                            );
                        }
                    }
                }
            } else {
                let ops_val = self.ops.get(
                    name.clone(),
                    if pre + inf == 0 {
                        Fixity::Post
                    } else if post + pre == 0 {
                        Fixity::In
                    } else {
                        Fixity::Pre
                    },
                );

                self.reduce_op(pre + inf + post); // only one non-zero priority among these.
                self.promote_atom_op(name, pre + inf + post, spec, ops_val);
            }

            Ok(true)
        } */
        else {
            // not an operator.
            Ok(false)
        }
    }

    fn atomize_term(&self, term: &Term) -> Option<Atom> {
        match *term {
            Term::Constant(ref c) => self.atomize_constant(c),
            _ => None,
        }
    }

    fn atomize_constant(&self, c: &Constant) -> Option<Atom> {
        match *c {
            Constant::Atom(id) => {
                Some(self.lexer.interner.resolve(id).unwrap().to_string())
            }
            Constant::Char(c) => Some(Atom::from(c.to_string())),
            Constant::EmptyList => Some(Atom::from("[]")),
            _ => None,
        }
    }

    fn negate_number<N, Negator, ToConstant>(
        &mut self,
        n: N,
        negator: Negator,
        constr: ToConstant,
    ) where
        N: std::fmt::Debug,
        Negator: Fn(N) -> N,
        ToConstant: Fn(N) -> Constant,
    {
        // eprintln!("negate_number: {:?}", n);
        if let Some(desc) = self.stack.last().cloned() {
            // eprintln!("desc: {:?}", desc);
            if let Some(term) = self.terms.last().cloned() {
                // eprintln!("term: {:?}", term);
                match term {
                    Term::Constant(Constant::Atom(name))
                        if self.lexer.interner.resolve(name).unwrap()
                            == "-"
                            && (desc.spec.is_prefix()
                                || desc.spec.is_negate()) =>
                    {
                        self.stack.pop();
                        self.terms.pop();

                        self.shift(
                            Token::Constant(constr(negator(n))),
                            0,
                            ExSpecifier::Term,
                        );
                        return;
                    }
                    _ => {}
                }
            }
        }

        self.shift(Token::Constant(constr(n)), 0, ExSpecifier::Term);
    }

    fn shift_token(&mut self, token: Token) -> Result<(), ParserError> {
        use std::fmt::Debug;
        use std::ops::Neg;

        fn negate_rc<T: Debug + Neg<Output = T>>(t: Rc<T>) -> Rc<T> {
            Rc::new(-Rc::try_unwrap(t).unwrap())
            /*
            match Rc::try_unwrap(t) {
                Ok(t) => Rc::new(-t),
                Err(t) => t // This should probably panic.
            }
            // */
        }

        match token {
            Token::Constant(Constant::Fixnum(n)) => {
                self.negate_number(n, |n| -n, Constant::Fixnum)
            }
            Token::Constant(Constant::Integer(n)) => {
                self.negate_number(n, negate_rc, Constant::Integer)
            }
            Token::Constant(Constant::Rational(n)) => {
                self.negate_number(n, negate_rc, Constant::Rational)
            }
            Token::Constant(Constant::Float(n)) => self.negate_number(
                n,
                |n| OrderedFloat(-n.into_inner()),
                Constant::Float,
            ),
            Token::Constant(c) => {
                if let Some(atom) = self.atomize_constant(&c) {
                    let atom_id = self.lexer.interner.get_or_intern(atom);
                    if !self.shift_op(atom_id)? {
                        self.shift(Token::Constant(c), 0, ExSpecifier::Term);
                    }
                } else {
                    self.shift(Token::Constant(c), 0, ExSpecifier::Term);
                }
            }
            Token::Var(v) => self.shift(Token::Var(v), 0, ExSpecifier::Term),
            Token::Open => {
                self.shift(Token::Open, 1300, ExSpecifier::Delimiter)
            }
            Token::OpenCT => {
                self.shift(Token::OpenCT, 1300, ExSpecifier::Delimiter)
            }
            Token::Close => {
                if !self.reduce_term() {
                    if !self.reduce_brackets() {
                        return Err(ParserError::IncompleteReduction(
                            self.lexer.line_num,
                            self.lexer.col_num,
                        ));
                    }
                }
            }
            Token::OpenList => {
                self.shift(Token::OpenList, 1300, ExSpecifier::Delimiter)
            }
            Token::CloseList => {
                if !self.reduce_list()? {
                    return Err(ParserError::IncompleteReduction(
                        self.lexer.line_num,
                        self.lexer.col_num,
                    ));
                }
            }
            Token::OpenCurly => {
                self.shift(Token::OpenCurly, 1300, ExSpecifier::Delimiter)
            }
            Token::CloseCurly => {
                if !self.reduce_curly()? {
                    return Err(ParserError::IncompleteReduction(
                        self.lexer.line_num,
                        self.lexer.col_num,
                    ));
                }
            }
            Token::HeadTailSeparator => {
                /* '|' as an operator must have priority > 1000 and can only be infix.
                 * See: http://www.complang.tuwien.ac.at/ulrich/iso-prolog/dtc2#Res_A78
                 */
                let atom_id =
                    self.lexer.interner.get_or_intern(Atom::from("|"));
                let (priority, spec) =
                    get_desc(self.lexer.interner, atom_id, self.ops)
                        .map(|ops| {
                            ops.into_iter()
                                .filter_map(|OpDesc { inf, spec, .. }| {
                                    if inf > 0 {
                                        Some((inf as Priority, spec))
                                    } else {
                                        None
                                    }
                                })
                                .next()
                                .unwrap_or((1000, ExSpecifier::Delimiter))
                        })
                        .unwrap_or((1000, ExSpecifier::Delimiter));

                self.reduce_op(priority);
                self.shift(Token::HeadTailSeparator, priority, spec);
            }
            Token::Comma => {
                self.reduce_op(1000);
                self.shift(
                    Token::Comma,
                    1000,
                    ExSpecifier::Specifier(Specifier::XFY),
                );
            }
            Token::End => match self.stack.last().map(|t| t.tt) {
                Some(TokenType::Open)
                | Some(TokenType::OpenCT)
                | Some(TokenType::OpenList)
                | Some(TokenType::OpenCurly)
                | Some(TokenType::HeadTailSeparator)
                | Some(TokenType::Comma) => {
                    return Err(ParserError::IncompleteReduction(
                        self.lexer.line_num,
                        self.lexer.col_num,
                    ));
                }
                _ => {}
            },
        }

        Ok(())
    }

    pub fn eof(&mut self) -> Result<bool, ParserError> {
        self.lexer.eof()
    }

    pub fn read_term(&mut self) -> Result<Term, ParserError> {
        self.tokens = read_tokens(&mut self.lexer)?;

        while let Some(token) = self.tokens.pop() {
            self.shift_token(token)?;
        }

        self.reduce_op(1400);

        if self.terms.len() > 1 || self.stack.len() > 1 {
            return Err(ParserError::IncompleteReduction(
                self.lexer.line_num,
                self.lexer.col_num,
            ));
        }

        match self.terms.pop() {
            Some(term) => {
                if self.terms.is_empty() {
                    Ok(term)
                } else {
                    Err(ParserError::IncompleteReduction(
                        self.lexer.line_num,
                        self.lexer.col_num,
                    ))
                }
            }
            _ => Err(ParserError::IncompleteReduction(
                self.lexer.line_num,
                self.lexer.col_num,
            )),
        }
    }

    pub fn read(&mut self) -> Result<Vec<Term>, ParserError> {
        let mut terms = Vec::new();

        loop {
            terms.push(self.read_term()?);

            if self.lexer.eof()? {
                break;
            }
        }

        Ok(terms)
    }
}
