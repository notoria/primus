must_be(Type, Term) :-
    must_be(Type, Term, must_be/2).

must_be(Type, _, _) :-
    var(Type),
    throw(error(instantiation_error, must_be/3)).
must_be(var, Term, Context) :-
    nonvar(Term),
    throw(error(uninstantiation_error, Context)).
must_be(Type, Term, Context) :-
    Type \== var,
    var(Term),
    throw(error(instantiation_error, Context)).
must_be(list, Term, Context) :-
    \+ ilist(Term),
    throw(error(type_error(list, Term), Context)).
must_be(Type, Term, Context) :-
    can_be(Type, Term, Context).


can_be(Type, Term) :-
    can_be(Type, Term, can_be/2).

can_be(Type, _, _) :-
    var(Type),
    throw(error(instantiation_error, can_be/3)).
can_be(Type, Term, Context) :-
    call(Type, Term), !.
can_be(Type, Term, Context) :-
    throw(error(type_error(Type, Term), Context)).

boolean(true).
boolean(false).

character(C) :-
    atom(C),
    atom_length(C, 1).

ilist(Ls) :-
    var(Ls), !,
    false.
ilist([]).
ilist([_|Ls]) :-
    ilist(Ls).

list(Ls) :-
    var(Ls), !.
list([]).
list([_|Ls]) :-
    list(Ls).
