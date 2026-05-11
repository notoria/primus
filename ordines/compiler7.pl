:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).

clause_instr((H :- B)) -->
    rule_instr((H :- B)).
clause_instr(T) -->
    fact_instr(T).

fact_instr(T) -->
    head_instr(T),
    [proceed].

rule_instr((H :- B)) -->
    head_instr(H),
    query_instr(B).

query_instr(B) -->
    {   phrase(unfold((',')/2, [B]), Bs0),
        without_consecutive_cut(Bs0, Bs1)
    },
    neck_cut_instr(Bs1, Bs2),
    (   { Bs2 = [] } ->
        []
    ;   { Bs2 = [B1] } ->
        bs_instr(B1, [], false)
    ;   { Bs2 = [B1, B2|Bs] } ->
        [allocate],
        bs_instr(B1, [B2|Bs], true)
    ).
/*
    (   { B0 == !, Bs0 == [] } ->
        [neck_cut]
    ;   { B0 == !, Bs0 = [B1] } ->
        [neck_cut],
        bs_instr(B1, [], false)
    ;   { B0 == !, Bs0 = [_, _|_] } ->
        [neck_cut, allocate],
        { [B1|Bs1] = Bs0 },
        bs_instr(B1, Bs1, true)
    ;   { Bs0 = [_, _|_], B0 \== ! } ->
        [allocate],
        bs_instr(B0, Bs0, true)
    ;   bs_instr(B0, Bs0, false)
    ).
% */

neck_cut_instr([B|Bs], Bs) -->
    { B == ! }, !,
    [neck_cut].
neck_cut_instr(Bs, Bs) --> [].

without_consecutive_cut([], []).
without_consecutive_cut([B0, B1|Bs0], Bs) :-
    B0 == !,
    B1 == !, !,
    without_consecutive_cut([B1|Bs0], Bs).
without_consecutive_cut([B|Bs0], [B|Bs]) :-
    without_consecutive_cut(Bs0, Bs).

bs_instr(B, [], false) -->
    { B == ! }, !.
bs_instr(B, [], true) -->
    { B == ! }, !,
    [cut, deallocate, proceed].
bs_instr(B, [], Allocated) -->
    body_instr(B),
    { functor(B, A, N) },
    (   { Allocated == true } ->
        [deallocate]
    ;   []
    ),
    [execute(A/N)].
bs_instr(B0, [B1|Bs], false) -->
    % Unlikely.
    { B0 == ! }, !,
    bs_instr(B1, Bs, false).
bs_instr(B0, [B1|Bs], true) -->
    { B0 == ! }, !,
    [cut],
    bs_instr(B1, Bs, true).
bs_instr(B0, [B1|Bs], _Allocated) -->
    body_instr(B0),
    { functor(B0, A, N) },
    [call(A/N)],
    bs_instr(B1, Bs, true).

unfold(_, []) --> [].
unfold(F, [B|Bs]) -->
    {   compound(B),
        F = A/N,
        functor(B, A, N),
        B =.. [_|Bs0]
    }, !,
    unfold(F, Bs0),
    unfold(F, Bs).
unfold(F, [B|Bs]) --> [B], unfold(F, Bs).

head_instr(T) -->
    {   compound(T),
        T =.. [_|Ts]
    }, !,
    get_instr(Ts).
head_instr(_) --> [].

get_instr([]) --> [].
get_instr([T|Ts]) -->
    [get(variable(T))],
    { var(T) }, !,
    get_instr(Ts).
get_instr([T|Ts]) -->
    [get(constant(T))],
    { atomic(T) }, !,
    get_instr(Ts).
get_instr([T|Ts0]) -->
    [get(structure(T))],
    { compound(T) }, !,
    { T =.. [_|Ts1] },
    unify_instr(Ts1, Ts2), % Arguments.
    get_instr(Ts0),
    get_instr(Ts2).

unify_instr([], []) --> [].
unify_instr([T|Ts0], Ts) -->
    [unify(variable(T))],
    { var(T) }, !,
    unify_instr(Ts0, Ts).
unify_instr([T|Ts0], Ts) -->
    [unify(constant(T))],
    { atomic(T) }, !,
    unify_instr(Ts0, Ts).
unify_instr([T|Ts0], [T|Ts]) -->
    [unify(variable(T))],
    { compound(T) }, !,
    unify_instr(Ts0, Ts).

body_instr(T) -->
    {   compound(T),
        T =.. [_|Ts]
    }, !,
    put_instr(Ts).
body_instr(_) --> [].

put_instr([]) --> [].
put_instr([T|Ts]) -->
    [put(variable(T))],
    { var(T) }, !,
    put_instr(Ts).
put_instr([T|Ts]) -->
    [put(constant(T))],
    { atomic(T) }, !,
    put_instr(Ts).
put_instr([T|Ts0]) -->
    { compound(T) }, !,
    { T =.. [_|Ts1] },
    str_instr(Ts1),
    [put(structure(T))],
    set_instr(Ts1),
    put_instr(Ts0).

set_instr([]) --> [].
set_instr([T|Ts]) -->
    [set(variable(T))],
    { var(T) }, !,
    set_instr(Ts).
set_instr([T|Ts]) -->
    [set(constant(T))],
    { atomic(T) }, !,
    set_instr(Ts).
set_instr([T|Ts]) -->
    [set(variable(T))],
    { compound(T) }, !,
    set_instr(Ts).

str_instr([]) --> [].
str_instr([T|Ts]) -->
    { var(T) }, !,
    str_instr(Ts).
str_instr([T|Ts]) -->
    { atomic(T) }, !,
    str_instr(Ts).
str_instr([T|Ts0]) -->
    { compound(T) }, !,
    { T =.. [_|Ts1] },
    str_instr(Ts1),
    [put(structure(T))],
    set_instr(Ts1),
    str_instr(Ts0).
