op(P, S, O) :-
    '$op'(P, S, O).

?- op(700, xfx, =).
=(A, A).

?- op(700, xfx, \=).
\=(A, A) :-
    !,
    false.
\=(_, _).

?- op(700, xfx, ==).
