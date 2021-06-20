% Source: https://old.reddit.com/r/prolog/comments/o0d6aj/use_sum_to_define_a_predicate_indivisible_x_y/

add(0, A, A).
add(s(X), Y, s(Z)) :-
    add(X, Y, Z).

mul(0, _, 0).
mul(s(X), Y, Z) :-
    mul(X, Y, Z0),
    add(Y, Z0, Z).

rem(X, s(Y), X) :-
    less(X, s(Y)).
rem(s(X), s(X), 0).
rem(X, s(Y), Z) :-
    greater(X, s(Y)),
    add(s(Y), X0, X),
    rem(X0, s(Y), Z).

prim(s(s(0))).
prim(s(s(X))) :-
    indivisible_from_2_to_(s(s(X)), s(X)).

prime(s(s(0))).
prime(S) :-
    greater(S, s(s(0))),
    rem(S, s(s(0)), R2),
    greater(R2, 0),
    is_prime(s(s(s(0))), S).

is_prime(X, X).
is_prime(S0, S) :-
    rem(S, S0, R),
    greater(R, 0),
    is_prime(s(S0), S).

less(0, s(_)).
less(s(N0), s(N1)) :-
    less(N0, N1).

equal(0, 0).
equal(s(N0), s(N1)) :-
    equal(N0, N1).

greater(S, 0) :-
    S = s(_).
greater(S, s(N1)) :-
    S = s(N0),
    greater(N0, N1).

nat(0, 0).
nat(s(S0), N) :-
    nat(S0, N0),
    N is N0 + 1.

q(N) :-
    prime(P),
    once(nat(P, N)).

% indivisible_from_2_to_(s(s(X)), s(X)) :-

% Run the benchmark:
% $ time (echo "[is]. ['/tmp/prime']. q(N), N > 600, halt. " | cargo run --release -- "$(cat toplevel.pl )")
