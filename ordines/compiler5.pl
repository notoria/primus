:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).
:- use_module(library(reif)).

state(S), [S] --> [S].
state(S0, S), [S] --> [S0].

% s(Terms, Is, T).

fact_instr(T, []) --> state(s([T], _, [], [])),
    { var(T) ; atomic(T) }, !.
fact_instr(T, Is) -->
    {   compound(T),
        T =.. [_|Ts]
    },
    state(s(Ts, Is, [], [])),
    fact_instr_.

fact_instr_ --> state(s([], [], _, _)).
fact_instr_ --> state(S0, S),
    {   s([T|Ts], [I|Is], Visited0, Heap) = S0,
        var(T),
        (   member(T0-N0, Visited0), T0 == T ->
            Visited = Visited0,
            I = get(value(T), x(N0), x(_))
        ;   Visited = [T-N|Visited0],
            I = get(variable(T), x(N), x(_))
        ),
        S = s(Ts, Is, Visited, Heap)
    },
    fact_instr_.
fact_instr_ --> state(S0, S),
    {   s([T|Ts], [get(constant(T), x(_))|Is], Visited, Heap) = S0,
        atomic(T),
        S = s(Ts, Is, Visited, Heap)
    },
    fact_instr_.
fact_instr_ --> state(S0, S),
    {   s([T|Ts0], [get(structure(T), x(N))|Is0], Visited0, Heap0) = S0,
        compound(T),
        (   member(T0-N0, Visited0), T0 == T ->
            Visited1 = Visited0,
            Heap1 = Heap0,
            N = N0
        ;   Visited1 = [T-N|Visited0],
            Heap1 = [N|Heap0]
        ),
        T =.. [_|Ts1],
        phrase(
            fact_instr_args(Ts2),
            [s(Ts1, Is0, Visited1, Heap1)],
            [s([], Is, Visited, Heap)]
        ),
        append(Ts0, Ts2, Ts),
        % S = s(Ts0, Is0, Visited1, Heap1),
        S = s(Ts, Is, Visited, Heap)
    },
    fact_instr_.

fact_instr_args([]) --> state(s([], _, _, _)), !.
fact_instr_args(Ts) --> state(S0, S),
    {   s([T0|Ts0], [I|Is], Visited0, Heap0) = S0,
        var(T0),
        (   member(T1-N0, Visited0), T1 == T0 ->
            Visited = Visited0,
            (   member(N1, Heap0), N1 == N0 ->
                Heap = Heap0,
                I = unify(value(T), x(N0))
            ;   Heap = [N0|Heap0],
                I = unify(local(T), x(N0))
            )
        ;   Visited = [T0-N|Visited0],
            Heap = [N|Heap0],
            I = unify(variable(T0), x(N))
        ),
        S = s(Ts0, Is, Visited, Heap)
    },
    fact_instr_args(Ts).
fact_instr_args(Ts) --> state(S0, S),
    {   s([T0|Ts0], [unify(constant(T0))|Is], Visited, Heap) = S0,
        atomic(T0),
        S = s(Ts0, Is, Visited, Heap)
    },
    fact_instr_args(Ts).
fact_instr_args([T0|Ts]) --> state(S0, S),
    {   s([T0|Ts0], [I|Is], Visited0, Heap0) = S0,
        compound(T0),
        (   member(T1-N0, Visited0), T1 == T ->
            Visited = Visited0,
            Heap = Heap0,
            I = unify(value(T), x(N0))
        ;   Visited = [T0-N|Visited0],
            Heap = [N|Heap0],
            I = unify(variable(T0), x(N))
        ),
        S = s(Ts0, Is, Visited, Heap)
    },
    fact_instr_args(Ts).

list_without_([], _, []).
list_without_([L0|Ls0], L, Ls) :-
    if_(
        L0 = L,
        list_without_(Ls0, L, Ls),
        (   Ls = [L0|Ls1],
            list_without_(Ls0, L, Ls1)
        )
    ).
