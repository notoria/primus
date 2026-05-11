/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    charsio.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

char_code(Char, Code) :-
    '$variable'(Char),
    '$variable'(Code),
    throw(error(instantiation_error,char_code/2)).
char_code(Char, _) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char), !,
    throw(error(type_error(atom,Char),char_code/2)).
char_code(Char, _) :-
    '$nonvariable'(Char),
    \+ '$atom_length'(Char, 1), !,
    throw(error(type_error(character,Char),char_code/2)).
char_code(_, Code) :-
    '$nonvariable'(Code),
    \+ '$integer'(Code), !,
    throw(error(type_error(integer,Code),char_code/2)).
char_code(Char, Code) :-
    '$char_code'(Char, Code).

ctype(alnum).
ctype(alpha).
ctype(alphabetic).
ctype(alphanumeric).
ctype(ascii).
ctype(ascii_graphic).
ctype(ascii_punctuation).
ctype(backslash).
ctype(binary_digit).
ctype(control).
ctype(decimal_digit).
ctype(exponent).
ctype(graphic).
ctype(hexadecimal_digit).
ctype(layout).
ctype(lower).
ctype(meta).
ctype(numeric).
ctype(octal_digit).
ctype(octet).
ctype(prolog).
ctype(sign).
ctype(solo).
ctype(symbolic_control).
ctype(symbolic_hexadecimal).
ctype(upper).
ctype(whitespace).

char_type(Char, Type) :-
    '$variable'(Char),
    throw(error(instantiation_error,char_type/2)).
char_type(Char, Type) :-
    \+ '$atom'(Char), !,
    throw(error(type_error(atom,Char),char_type/2)).
char_type(Char, Type) :-
    \+ '$atom_length'(Char, 1), !,
    throw(error(type_error(character,Char),char_type/2)).
char_type(Char, Type) :-
    ctype(Type),
    '$char_type'(Char, Type).
