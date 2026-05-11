:- include("dcgs").

op(_+_).
op(_-_).
op(_*_).
op(_/_).

eval(A0, A) :-
    number(A0), !,
    A = A0.
eval(A0+A1, A) :-
    eval(A0, A2),
    eval(A1, A3),
    '$number_add'(A2, A3, A).
eval(A0-A1, A) :-
    eval(A0, A2),
    eval(A1, A3),
    '$number_sub'(A2, A3, A).
eval(A0*A1, A) :-
    eval(A0, A2),
    eval(A1, A3),
    '$number_mul'(A2, A3, A).
eval(A0/A1, A) :-
    eval(A0, A2),
    eval(A1, A3),
    '$number_ddq'(A2, A3, A).

compile(A0, A) -->
    { number(A0) }, !, { A = A0 }.
compile(A0+A1, A) -->
    compile(A0, A2), compile(A1, A3), ['$number_add'(A2, A3, A)].
compile(A0-A1, A) -->
    compile(A0, A2), compile(A1, A3), ['$number_sub'(A2, A3, A)].
compile(A0*A1, A) -->
    compile(A0, A2), compile(A1, A3), ['$number_mul'(A2, A3, A)].
compile(A0/A1, A) -->
    compile(A0, A2), compile(A1, A3), ['$number_ddq'(A2, A3, A)].

/*
transform(N0 + N1, N) :-
    number(N0),
    number(N1), !,
    N is N0 + N1.
transform(N + T, T + N) :-
    number(N).
transform(N0 - N1, N) :-
    number(N0),
    number(N1), !,
    N is N0 - N1.
transform(N - T, -T + N) :-
    number(N).
transform(N0 * N1, N) :-
    number(N0),
    number(N1), !,
    N is N0 * N1.
transform(N * T, T * N) :-
    number(N).
transform((T + N0) * N1, T * N1 + N) :-
    number(N0),
    number(N1), !,
    N is N0 * N1.
% */
