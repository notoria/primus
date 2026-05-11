/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Temporary.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

quoted(Cs0, _) :-
    '$variable'(Cs0),
    throw(error(instantiation_error,quoted/2)).
quoted(Cs0, Cs) :-
    quoted_(Cs0, Cs), !.

quoted_(Cs, Cs) :-
    '$list_element'(["[]","{}","!",";"], Cs).
quoted_(Cs0, Cs) :-
    '$list_element'(Cs0, C),
    \+ '$char_type'(C, graphic),
    \+ '$char_type'(C, backslash),
    % Handle single quote, layout, escape character.
    '$list_map'('$char_chars', Cs0, Css),
    '$list_append'(Css, Cs1),
    Cs0 \= Cs1,
    '$list_append'(["'",Cs1,"'"], Cs).
quoted_(Cs0, Cs) :-
    Cs0 = [C|_],
    '$list_element'([numeric,upper], T),
    '$char_type'(C, T),
    '$list_append'(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    '$list_element'([".",""], Cs0),
    '$list_append'(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    '$list_element'([['_'|_],[/,*|_]], Cs0),
    '$list_append'(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    '$list_element'(Cs0, C),
    '$list_element'([solo,layout], T),
    '$char_type'(C, T),
    '$list_append'(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    '$list_element'(Cs0, C),
    '$list_element'(",\"%`", C),
    '$list_append'(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    '$list_element'(Cs0, C0),
    '$char_type'(C0, alphanumeric),
    '$list_element'(Cs0, C1),
    '$list_element'([graphic,backslash], T),
    '$char_type'(C1, T),
    '$list_append'(["'",Cs0,"'"], Cs).
quoted_(Cs, Cs).

% `write_canonical_to_chars/3`?
write_term_to_chars0(Term, Settings, Cs) :-
    write_term_to_chars0(Term, [], Settings, Cs).

write_term_to_chars0(Term, _Visited, Settings, Cs) :-
    '$variable'(Term), !,
    '$list_element'(Settings, variable_names(VNs)),
    '$list_element'(VNs, A=V),
    V == Term,
    atom_chars(A, Cs), !.
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    number(Term), !,
    number_chars(Term, Cs).
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    atom(Term), !,
    atom_chars(Term, Cs0),
    quoted(Cs0, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    '$list_element'(Visited, Term0), Term0 == Term,
    '$list_element'(Settings, variable_names(VNs)),
    '$list_element'(VNs, A=V), V == Term, !,
    atom_chars(A, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    compound(Term), !,
    Term =.. [A|Args],
    write_term_to_chars0(A, Settings, Cs0),
    write_args_to_chars0(Args, [Term|Visited], Settings, Cs2),
    '$list_append'([Cs0,"(",Cs2,")"], Cs).

write_args_to_chars0([A|As], Visited, Settings, Cs) :-
    write_args_to_chars0(As, A, Visited, Settings, Cs).

write_args_to_chars0([], A0, Visited, Settings, Cs) :-
    write_term_to_chars0(A0, Visited, Settings, Cs).
write_args_to_chars0([A|As], A0, Visited, Settings, Cs) :-
    write_term_to_chars0(A0, Visited, Settings, Cs0),
    write_args_to_chars0(As, A, Visited, Settings, Cs1),
    '$list_append'([Cs0,",",Cs1], Cs).
