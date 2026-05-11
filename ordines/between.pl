between(A, _B, _N) :-
    '$variable'(A), !,
    throw(error(instantiation_error,between/2)).
between(_A, B, _N) :-
    '$variable'(B), !,
    throw(error(instantiation_error,between/2)).
between(A, _B, _N) :-
    \+ integer(A), !,
    throw(error(type_error(integer,A),between/2)).
between(_A, B, _N) :-
    \+ integer(B), !,
    throw(error(type_error(integer,B),between/2)).
between(_A, _B, N) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),between/2)).
between(A, B, N) :-
    '$nonvariable'(N), !,
    A @=< B,
    A @=< N,
    N @=< B.
between(A, B, N) :-
    A @=< B,
    '$between'(A, B, N).

'$between'(A, B, N) :-
    A @< B,
    '$between_'(A, B, N).
'$between'(_, A, A).

'$between_'(A, _, A).
'$between_'(A0, B, N) :-
    '$number_add'(A0, 1, A),
    A @< B,
    '$between_'(A, B, N).

range(A, B, _N) :-
    '$variable'(A), !,
    throw(error(instantiation_error,range/2)).
range(_A, B, _N) :-
    '$variable'(B), !,
    throw(error(instantiation_error,range/2)).
range(A, _B, _N) :-
    \+ integer(A), !
    throw(error(type_error(integer,A),range/2)).
range(_A, B, _N) :-
    \+ integer(B), !,
    throw(error(type_error(integer,B),range/2)).
range(_A, _B, N) :-
    '$nonvariable'(N),
    \+ integer(N),
    throw(error(type_error(integer,N),range/2)).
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
