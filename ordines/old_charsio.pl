atom_length(A, N) :-
    var(A),
    throw(error(instantiation_error, atom_length/2))
atom_length(A, N) :-
    \+ atom(A),
    throw(type_error(atom, A), atom_length/2).
atom_length(A, N) :-
    \+ integer(N),
    throw(type_error(integer, N), atom_length/2).
atom_length(A, N) :-
    '$atom_length'(A, N).

char_type(Char, Type) :-
    (   var(Char) ->
        throw(error(instantiation_error, char_type/2))
    ;   \+ atom_length(Char, 1) ->
        throw(error(type_error(character, Char), char_type/2))
    ),
    (   ground(Type) ->
        (   ctype(Type) ->
            '$char_type'(Char, Type)
        ;   throw(error(domain_error(char_type, Type), char_type/2))
        )
    ;   ctype(Type),
        '$char_type'(Char, Type)
    ).

ctype(alnum).
ctype(alpha).
ctype(alphabetic).
ctype(ascii).
ctype(ascii_graphic).
ctype(ascii_punctuation).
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
ctype(prolog).
ctype(sign).
ctype(solo).
ctype(symbolic_control).
ctype(symbolic_hexadecimal).
ctype(upper).
ctype(whitespace).
