p(T, U, V, W) :-
    q(a, T, U, V, W).

p(T, U, a) :-
    q(T, b, f(U)).

% T, b, f(U), U.
% get_variable(x(4), x(1)) % T
% get_variable(x(5), x(2)) % U
% get_constant(a, x(3))

% put_value(x(4), x(1)) % T
% put_constant(b, x(2))
% put_structure(f/1, x(3))
% set_value(x(5)) % U
% execute(q/3)

p(X) :-
    q(Y, Y, X).

% get_variable(x(4), x(1))

% put_variable(x(5), x(1))
% put_value(x(5), x(2))
% put_value(x(4), x(2))
% execute(q/3)

p(X) :-
    q(Y, f(Z, X, Z), X).

% get_variable(x(4), x(1))

% put_variable(x(5), x(1))
% put_structure(f/3, x(2))
% set_value(x(6))
% set_value(x(4))
% set_value(x(6))
% put_value(x(4), x(1))

p([X|Xs]) :-
    q(Y, f(Y, Xs), X).

% get_list(x(0))
% 3 = max(1, 3)
% unify_variable(x(3)) % X
% unify_variable(x(4)) % Xs

% 5 = 3 + 2
% put_variable(x(5), x(1)) % Y
% put_structure(f/2, x(2))
% put_value(x(5)) % Y
% put_value(x(4)) % Xs
% put_value(x(3)) % X
