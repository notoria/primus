/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Number.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

between(A, B, N) :-
    '$list_element'([A,B,N], T),
    '$nonvariable'(T),
    \+ '$integer'(T), !,
    throw(error(type_error(integer,T),between/3)).
between(A, B, _N) :-
    '$list_element'([A,B], T),
    '$variable'(T), !,
    throw(error(instantiation_error,between/3)).
between(A, B, N) :-
    '$nonvariable'(N), !,
    A @=< B,
    A @=< N,
    N @=< B.
between(A, B, N) :-
    A @< B,
    '$between'(A, B, N).
between(A, B, B) :-
    A @=< B.

'$between'(A, _, A).
'$between'(A0, B, N) :-
    '$number_add'(1, A0, A),
    A @< B,
    '$between'(A, B, N).

range(A, B, N) :-
    '$list_element'([A,B,N], T),
    '$nonvariable'(T),
    \+ '$integer'(T), !,
    throw(error(type_error(integer,T),range/3)).
range(A, B, _N) :-
    '$list_element'([A,B], T),
    '$variable'(T), !,
    throw(error(instantiation_error,range/3)).
range(A, B, N) :-
    '$nonvariable'(N), !,
    A @< B,
    A @=< N,
    N @< B.
range(A, B, N) :-
    A @< B,
    '$range'(A, B, N).

'$range'(A, _, A).
'$range'(A, B, N0) :-
    '$number_add'(1, N0, N),
    N @< B,
    '$range'(A, B, N).

succ(S0, S) :-
    '$variable'(S0),
    '$variable'(S), !,
    throw(error(instantiation_error,succ/2)).
succ(S0, S) :-
    '$list_element'([S0,S], T),
    '$nonvariable'(T),
    \+ '$integer'(T), !,
    throw(error(type_error(integer,T),succ/2)).
succ(S0, S) :-
    '$list_element'([S0,S], T),
    '$nonvariable'(T),
    T @< 0, !,
    throw(error(domain_error(not_less_than_zero,T), succ/2)).
succ(S0, S) :-
    '$number_add'(1, S0, S),
    S0 @>= 0.
