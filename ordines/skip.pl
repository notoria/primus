?- consult(between).
?- consult(is).

run_length :-
    N is 2^24,
    length(_, N),
    false.

run_between :-
    between(1, 2000000, _),
    false.

run :-
    N is 2^10,
    length(Ls, N),
    between(1, 2000000, _),
    '$skip_max_list'(_, _, Ls, _),
    false.

?- consult(phrase).

q :-
    '$powi'(2, 24, N),
    length(Ls, N),
    Xs0 = Ls,
    % write(length), nl,
    % phrase(Ls, Xs0, Xs),
    % write(phrase), nl,
    % Xs = Xs0,
    '$skip_max_list0'(Z, _, Xs0, Y),
    '$skip_max_list'(A, _, Xs0, B),
    e([A, B], [Z, Y]).

e(A, B) :-
    A == B,
    halt.
e(A, B) :-
    throw(dif(A, B)).
