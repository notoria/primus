succ(S0, S) :-
    var(S0),
    var(S),
    throw(error(instantiation_error,succ/2)).
succ(S0, S) :-
    element([S0,S], T),
    nonvar(T),
    \+ integer(T), !,
    throw(error(type_error(integer,T),succ/2)).
succ(S0, S) :-
    element([S0,S], T),
    nonvar(T),
    T @< 0, !,
    throw(error(domain_error(not_less_than_zero,T), succ/2)).
succ(S0, S) :-
    '$number_add'(S0, 1, S),
    S0 @>= 0.
