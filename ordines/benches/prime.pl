% Source: https://old.reddit.com/r/prolog/comments/o0d6aj/use_sum_to_define_a_predicate_indivisible_x_y/

% ?-('$op'(1200, xfx, :-)).
% ?-('$op'(1200,  fx, ?-)).

% ?- '$op'(700, xfx, =).
% ?- '$op'(700, xfx, @=).
% ?- '$op'(700, xfx, @\=).
% ?- '$op'(700, xfx, @<).
% ?- '$op'(700, xfx, @>).
% ?- '$op'(700, xfx, @=<).
% ?- '$op'(700, xfx, @>=).

% ?- '$op'(900,  fy, \+).
% ?- '$op'(500, yfx, -).

% \+(G) :-
%     call(G), !,
%     false.
% \+(_).
% =(A, A).

nat(0).
nat(s(X)) :-
    nat(X).

add(0, Z, Z).
add(s(X), Y, s(Z)) :-
    add(X, Y, Z).

sub(X, Y, Z) :-
    add(X, Z, Y).

mul(0, _, 0).
mul(s(X), Y, Z) :-
    add(Y, Z0, Z),
    mul(X, Y, Z0).

rem(X, s(Y), X) :-
    less(X, s(Y)).
rem(s(X), s(X), 0).
rem(X, s(Y), Z) :-
    greater(X, s(Y)),
    add(s(Y), X0, X),
    rem(X0, s(Y), Z).

prime(s(s(0))).
prime(S) :-
    less(s(s(0)), S),
    rem(S, s(s(0)), R2),
    less(0, R2),
    is_prime(s(s(s(0))), S).

is_prime(S, S).
is_prime(S0, S) :-
    rem(S, S0, R),
    less(0, R),
    add(s(s(0)), S0, S1),
    is_prime(S1, S).

less(0, s(_)).
less(s(S0), s(S1)) :-
    less(S0, S1).

equal(S, S).

greater(A, B) :-
    less(B, A).

ddqr(A, B, Q, R) :-
    rem(A, B, R),
    add(R, Z, A),
    mul(B, Q, Z).

% Source: https://en.wikipedia.org/wiki/Integer_square_root#Algorithm_using_Newton's_method

fold(G_2, S, S).
fold(G_2, S0, S) :-
    call(G_2, S0, S1),
    fold(G_2, S1, S).

sqrt(0, 0).
sqrt(s(0), s(0)).
sqrt(s(S0), S) :-
    less(0, S0),
    ddqr(s(S0), s(s(0)), X0, _), % Initial estimate.
    ddqr(s(S0), X0, T0, _),
    add(X0, T0, T1),
    ddqr(T1, s(s(0)), X1, _),
    fold(step(s(S0)), X0-X1, S-S1),
    \+ less(S1, S), !.

step(S, X0-X1, X1-X) :-
    less(X1, X0),
    ddqr(S, X1, T0, _),
    add(X1, T0, T1),
    ddqr(T1, s(s(0)), X, _).


nat(0, 0).
nat(s(S0), N) :-
    nat(S0, N0),
    '$number_add'(1, N0, N).

q(N) :-
    prime(P),
    once(nat(P, N)).


fact2(N, F) :-
   fact2(N, F, F).

fact2(0, s(0), _).
fact2(s(X), Y, s(B)) :- fact2(X, Z, B), mul(s(X), Z, Y).

% ?- nat(N), sqrt(N, _), false.
% ?- q(N), N @> 800, halt.

% Run the benchmark:
% $ time (echo benches/prime.p | cargo run --release -- "$(cat bootstrap.pl )")
