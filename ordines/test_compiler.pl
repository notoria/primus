?- consult(between).
%?- consult(findall).
?- consult(call_nth).

test0 :-
    call_nth(predicate(1, 1, 3, P), N),
    % step 3006730?
    % N @> 7151461,
    % N @> 13397513,
    % N @> 19565597,
    % N @> 25334178, % 27060576
    write(N), nl,
        % term_variables(P, Vs),
        % extend_variable_list(fabricated, Vs, [], VNs),
        % write_term_to_chars0(P, [variable_names(VNs)], Cs),
        % maplist(write, Cs), nl,
    % write_to_stream(user_output, [ops(true)], P), write('.\n'),
    '$compile_predicates_from_clauses'([P]),
    false.

run(A-B) :-
    call_nth(predicate(1, 1, 3, P), N),
    N @>= A,
    '$compile_predicates_from_clauses'([P]),
    N @>= B,
    !.
run(A-_) :-
    write(A), nl.

test :-
    findall(P, predicate(0, 1, 3, P), Ps0),
    '$sort'(Ps0, Ps),
    '$compile_predicates_from_clauses'(Ps).

head((H :- _), H) :- !.
head(H, H).

predicate(0, D, N, T) :-
    term(D, N, T),
    nonvar(T),
    term_variables(T, Vs),
    alleq(Vs).
    % validate(Vs, Ws),
    % combination(Vs, Ws),
    % maplist(=(_), Ws).
predicate(1, D, N, T) :-
    T = (H :- B),
    term(D, N, H),
    nonvar(H),
    term(D, N, B),
    nonvar(B),
    term_variables(T, Vs),
    alleq(Vs).
    % validate(Vs, Ws),
    % combination(Vs, Ws),
    % maplist(=(_), Ws).
predicate(2, D, N, T) :-
    T = (H :- G0, G),
    term(D, N, H),
    nonvar(H),
    term(D, N, G0),
    nonvar(G0),
    term(D, N, G),
    nonvar(G),
    term_variables(T, Vs),
    alleq(Vs).
    % combination(Vs, Ws),
    % validate(Vs, Ws),
    % maplist(=(_), Ws).

validate([_, _|_], [_, _|_]).
validate([_, _|_], []) :- !.
validate([_], [_]) :- !.
validate([], []).

term(_, _, _).
term(0, N, T) :-
    between(0, N, I),
    functor(T, a, I).
term(D, N, T) :-
    D @> 0,
    '$sub'(D, 1, D0),
    between(0, N, I),
    functor(T, a, I),
    T =.. [a|As],
    maplist(term(D0, N), As).

combination([], []).
combination([L|Ls], [L|Ms]) :-
    combination(Ls, Ms).
combination([_|Ls], Ms) :-
    combination(Ls, Ms).

alleq([]).
alleq([A|As]) :-
    split_eq(A, As, Cs),
    % split(As, Bs, Cs),
    % map(=(A), Bs),
    alleq(Cs).

split([], [], []).
split([A|As], [A|Bs], Cs) :-
    split(As, Bs, Cs).
split([A|As], Bs, [A|Cs]) :-
    split(As, Bs, Cs).

split_eq(_, [], []).
split_eq(Z, [Z|As], Bs) :-
    split_eq(Z, As, Bs).
split_eq(Z, [A|As], [A|Bs]) :-
    split_eq(Z, As, Bs).
