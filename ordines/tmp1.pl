dedup(As0, As) :-
    reverse(As0, Rs0),
    dedup_(Rs0, Rs),
    reverse(Rs, As).

dedup_([], []).
dedup_([A|As0], As) :-
    element(As0, A0), A0 == A, !,
    dedup_(As0, As).
dedup_([A|As0], [A|As]) :-
    dedup_(As0, As).

term_cycles(T, Cs) :-
    term_cycles_([], T, Cs0),
    dedup(Cs0, Cs).

term_cycles_(Visited, T, []) :-
    var(T), !.
term_cycles_(Visited, T, []) :-
    atomic(T), !.
term_cycles_(Visited, T, [T]) :-
    compound(T),
    element(Visited, T0), T0 == T, !.
term_cycles_(Visited, T, Cs) :-
    compound(T), !,
    T =.. [_|Ts],
    map(term_cycles_([T|Visited]), Ts, Css),
    append(Css, Cs).

