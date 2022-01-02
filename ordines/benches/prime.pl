% Source: https://old.reddit.com/r/prolog/comments/o0d6aj/use_sum_to_define_a_predicate_indivisible_x_y/

add(0, A, A).
add(s(X), Y, s(Z)) :-
    add(X, Y, Z).

mul(0, _, 0).
mul(s(X), Y, Z) :-
    add(Y, Z0, Z),
    mul(X, Y, Z0).

rem(X, s(Y), X) :-
    less(X, s(Y)).
rem(A, s(X), 0) :-
    A = s(X).
rem(X, s(Y), Z) :-
    greater(X, s(Y)),
    add(s(Y), X0, X),
    rem(X0, s(Y), Z).

prim(s(s(0))).
prim(s(s(X))) :-
    indivisible_from_2_to_(s(s(X)), s(X)).

prime(s(s(0))).
prime(S) :-
    less(s(s(0)), S),
    rem(S, s(s(0)), R2),
    less(0, R2),
    is_prime(s(s(s(0))), S).

is_prime(X, X).
is_prime(S0, S) :-
    rem(S, S0, R),
    less(0, R),
    add(s(s(0)), S0, S1),
    is_prime(S1, S).

less(0, s(_)).
less(s(N0), s(N1)) :-
    less(N0, N1).

equal(0, 0).
equal(s(N0), s(N1)) :-
    equal(N0, N1).

greater(A, B) :-
    less(B, A).

nat(0, 0).
nat(s(S0), N) :-
    nat(S0, N0),
    N is N0 + 1.

q(N) :-
    prime(P),
    once(nat(P, N)).

% indivisible_from_2_to_(s(s(X)), s(X)) :-

% Run the benchmark:
% $ time (echo "[is]. ['benches/prime']. q(N), N > 800, halt." | cargo run --release -- "$(cat toplevel.pl )")
