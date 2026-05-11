an(T0, T1, T) :-
    an_(T0, T1, T), !,
    term_variables(T, Vs),
    s(Vs, T0, T1, T), !.

an_(T0, T1, T) :-
    T0 == T1,
    T = T0.
an_(T0, T1, T) :-
    nonvar(T0),
    nonvar(T1),
    functor(T0, A, N),
    functor(T1, A, N),
    functor(T, A, N),
    T0 =.. [A|As0],
    T1 =.. [A|As1],
    T =.. [A|As],
    maplist(an_, As0, As1, As).
an_(_, _, _).

s([], _, _, _).
s([V|Vs], T0, T1, T) :-
    member(V, Vs),
    subsumes_term(T, T0),
    subsumes_term(T, T1),
    s(Vs, T0, T1, T).
s([_|Vs], T0, T1, T) :-
    s(Vs, T0, T1, T).
