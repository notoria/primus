can_be(Type, Term, Ctx) :-
    '$type_check'(type, must, Type, Ctx),
    '$can_be'(Type, Term, Ctx).

'$can_be'(Type, Term, Ctx) :-
    var(Term), !.
'$can_be'(Type, Term, Ctx) :-
    '$type_check'(Type, can, Term, Ctx).

must_be(Type, Term, Ctx) :-
    '$type_check'(type, must, Type, Ctx),
    '$must_be'(Type, Term, Ctx).

'$must_be'(Type, Term, Ctx) :-
    var(Term),
    throw(error(instantiation_error, Ctx)).
'$must_be'(Type, Term, Ctx) :-
    '$type_check'(Type, must, Term, Ctx).

'$type'(rational).
'$type'(float).
'$type'(byte).
'$type'(integer).
'$type'(number). %
'$type'(character).
'$type'(atom). %
'$type'(atomic). %%
'$type'(bytes).
'$type'(chars).
'$type'(list).
'$type'(compound). %
'$type'(type).

'$type_check'(type, _, Term, Ctx) :-
    \+ '$type'(Term),
    throw(error(domain_error(type,Term),Ctx)).
'$type_check'(byte, _, Term, Ctx) :-
    element([\+integer(Term),Term@<0,Term@>=256], G),
    call(G),
    throw(error(type_error(byte,Term),Ctx)).
'$type_check'(character, _, Term, Ctx) :-
    element([atom(Term),atom_length(Term,1)], G),
    \+ call(G),
    throw(error(type_error(character,Term),Ctx)).
'$type_check'(bytes, _, Term, Ctx) :-
    '$skip_max_list'(_, _, Term, Tail),
    '$list_kind_check'(Kind, bytes, Term, Tail, Ctx),
    element(Term, T),
    element([\+integer(T),T@<0,T@>=256], G),
    call(G),
    throw(error(type_error(bytes,Term),Ctx)).
'$type_check'(chars, _, Term, Ctx) :-
    '$skip_max_list'(_, _, Term, Tail),
    '$list_kind_check'(Kind, chars, Term, Tail, Ctx),
    element(Term, T),
    element([atom(T),atom_length(T,1)], G),
    \+ call(G),
    throw(error(type_error(bytes,Term),Ctx)).
'$type_check'(list, Kind, Term, Ctx) :-
    '$skip_max_list'(_, _, Term, Tail),
    '$list_kind_check'(Kind, list, Term, Tail, Ctx).
'$type_check'(Type, _, Term, Ctx) :-
    element([rational,float,integer,number,atom,atomic,compound], Type),
    \+ call(Type, Term),
    throw(error(type_error(Type,Term),Ctx)).
'$type_check'(Type, _, Term, Ctx).

'$list_kind_check'(can, Type, Term, Tail, Ctx) :-
    var(Tail), !.
'$list_kind_check'(_, Type, Term, Tail, Ctx) :-
    Tail \== [],
    throw(error(type_error(Type,Term),Ctx)).
'$list_kind_check'(Kind, Type, Term, Tail, Ctx).
