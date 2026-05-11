:- include("list").

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Big Cyclic Term Generator
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

head(A0, N, A) :-
    atom_chars(A0, Cs0),
    number_chars(N, Cs1),
    list_append(Cs0, Cs1, Cs),
    atom_chars(A, Cs).

nat(N) :-
    var(N), !,
    nat(0, N).
nat(N) :-
    integer(N),
    N @>= 0.

nat(N, N).
nat(N0, N) :-
    '$number_add'(N0, 1, N1),
    nat(N1, N).

nats(N, Ns) :-
    compare(O, 0, N),
    nats_(O, 0, N, Ns).

nats_(=, N, N, []).
nats_(<, N0, N, [N0|Ns]) :-
    '$number_add'(N0, 1, N1),
    compare(O, N1, N),
    nats_(O, N1, N, Ns).

a(Ts, A, T) :-
    T =.. [A|Ts].

bctg(N, Ts) :-
    list_length(Ts, N),
    nats(N, Ns),
    list_map(head('_'), Ns, As),
    list_map(a(Ts), As, Ts).

bctg2(N, T) :-
    nat(N),
    compare(O, 0, N),
    bctg2_(O, 0, N, T, T).

bctg2_(=, N, N, A, A).
bctg2_(<, N0, N, A0, A) :-
    '$number_add'(N0, 1, N1),
    compare(O, N1, N),
    head(a, N0, H),
    F =.. [H, A0],
    bctg2_(O, N1, N, F, A).

q(N, PIs) :-
    bctg(N, Ts),
    list_map(functor, Ts, As, Ns),
    list_map(make(/), As, Ns, PIs).

make(A, T0, T1, T) :- T =.. [A, T0, T1].
