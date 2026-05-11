:- include("list").


allocate([L|R]) :-
    R \== [], !,
    list_equisized(R, L),
    list_map(allocate, [L,R]).
allocate(_).

blam([]).
blam([L|L]) :-
    blam(L).

blem([]).
blem([L|R]) :-
    list_equisized(R, L),
    list_map(blem, [L,R]).

nat(0).
nat(N) :-
    call_nth(repeat, N).

log(T) :-
    write_to_stream(user_error, [ops(true)], T),
    nl(user_error),
    flush_stream(user_error).

goal(blam).
goal(blem).

test(G_1) :-
    goal(G_1),
    E = 4,
    % nat(E),
    between(0, 4, E),
    log([G_1,E]),
    '$integer_lshift'(E, 1, N),
    list_length(Es, N),
    allocate(Es), % Unclear.
    '$trace',
    call(G_1, Es),
    log([trace,E]),
    '$trace',
    '$trace',
    _ = Es,
    halt,
    false.
% test(G_1) :-
%     halt.
