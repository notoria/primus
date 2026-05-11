:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).

fact_instr(T) -->
    {   compound(T),
        T =.. [_|Ts]
    }, !,
    fact_instr_(Ts, []).
fact_instr(_) --> [].

fact_instr_([], _) --> [].
fact_instr_([T|Ts], Visited0) -->
    { var(T) }, !,
    % { format("var\n", []) },
    {   (   member(T0-N0, Visited0), T0 == T ->
            N = N0
        ;   true
        )
    },
    (   { member(T1-_, Visited0), T1 == T } ->
        { Visited = Visited0 },
        [get(value(T), x(N), x(_))]
    ;   { Visited = [T-N|Visited0] },
        [get(variable(T), x(N), x(_))]
    ),
    fact_instr_(Ts, Visited).
fact_instr_([T|Ts], Visited) -->
    { atomic(T) }, !,
    % { format("atomic\n", []) },
    [get(constant(T), x(_))],
    fact_instr_(Ts, Visited).
fact_instr_([T|Ts0], Visited0) -->
    { compound(T) }, !,
    % { format("compound\n", []) },
    {   (   member(T0-N0, Visited0), T0 == T ->
            N = N0
        ;   true
        )
    },
    (   { false, member(T1-N0, Visited0), T1 == T } ->
        {   Ts = Ts0,
            Visited = Visited0
        },
        [get(value(T), x(N0), x(N0))]
    ;   { Visited1 = [T-N|Visited0] },
        [get(structure(T), x(N))],
        {   T =.. [_|Ts1] },
        fact_instr_args(Ts1, Ts2, Visited1, Visited),
        { append(Ts0, Ts2, Ts) }
    ),
    fact_instr_(Ts, Visited).

fact_instr_args([], [], Visited, Visited) --> [].
fact_instr_args([T|Ts0], Ts, Visited0, Visited) -->
    { var(T) }, !,
    % { format("var2\n", []) },
    (   { member(T0-V0, Visited0), T0 == T } ->
        { Visited1 = Visited0 },
        [unify(value(T), x(V0))]
    ;   { Visited1 = [T-V|Visited0] },
        [unify(variable(T), x(V))]
    ),
    fact_instr_args(Ts0, Ts, Visited1, Visited).
fact_instr_args([T|Ts0], Ts, Visited0, Visited) -->
    { atomic(T) }, !,
    % { format("atomic2\n", []) },
    [unify(constant(T))],
    fact_instr_args(Ts0, Ts, Visited0, Visited).
fact_instr_args([T|Ts0], [T|Ts], Visited0, Visited) -->
    { compound(T) }, !,
    % { format("compound2\n", []) },
    (   { member(T0-N0, Visited0), T0 == T } ->
        { Visited1 = Visited0 },
        [unify(value(T), x(N0))]
    ;   { Visited1 = [T-N|Visited0] },
        [unify(variable(T), x(N))]
    ),
    fact_instr_args(Ts0, Ts, Visited1, Visited).


position(_, [], []).
position(N, [A|As], [A-N|Bs]) :-
    N0 is N - 1,
    position(N0, As, Bs).

:- meta_predicate list_filter(1, ?, ?).
list_filter(_, [], []).
list_filter(G, [L|Ls0], [L|Ls2]) :-
    call(G, L), !,
    list_filter(G, Ls0, Ls2).
list_filter(G, [_|Ls0], Ls1) :-
    list_filter(G, Ls0, Ls1).
