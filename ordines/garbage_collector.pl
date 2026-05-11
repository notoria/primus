% ?-('$op'(1200, xfx, :-)).
% ?-('$op'(1200,  fx, ?-)).
% ?- '$op'(1200,  fx, :-).
% ?- '$op'(700, xfx, ==).


% Page 180 of `An introduction to logic programmiing through Prolog`.

% Interesting url: https://www.youtube.com/watch?v=1AjhFZVfB9c
% title: Pixie - A Lightweight Lisp with 'Magical' Powers" by Timothy Baldridge
% time: 15mins - tracing JIT

run(and) :- run(_, _).
run(or) :- g(_).

% And-Control.
run(L0, L) :- f(L0, L1), dummy(L1, L).
f([g|X], Y) :- f(X, Y).
dummy(Xs, Xs).

% Or-Control.
g(X) :- f(X).
g(X) :- X == [].
f([f|X]) :- f(X).

% For early reset.
main :- b(X, Y, Z), create_cp(X, Y), use(Z), '$trace', use(Y).
b(f(_), g(_), i(7)).
create_cp(f([a]), g([b])).
create_cp(_, _).
use(_).
