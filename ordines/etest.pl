true.

false :-
    fail.

throw(_) :-
    false.

call(G) :-
    '$call'(G).

once(G) :-
    call(G), !.

op(P, S, O) :-
    % TODO: A lot.
    '$op'(P, S, O).

?- op(700, xfx, =).
=(A, A).

?- op(700, xfx, ==).

clean(C) :-
    call(C), !.
clean(_).

clean_up(A, B, C) :-
    A == B, !,
    clean(C).
clean_up(_, _, _).

setup_call_cleanup(S, G, C) :-
    once(S),
    '$b'(B),
    call(G),
    '$b'(LastestB),
    clean_up(B, LastestB, C).
    % (   LastestB == B ->
    %     once(C)
    % ;   true
    % ).

p(a).
p(b).

?- op(1100, xfy, ;).
?- op(1050, xfy, ->).

?- X = Y, setup_call_cleanup(true, (true; true), Y = det), !, Y == det.
