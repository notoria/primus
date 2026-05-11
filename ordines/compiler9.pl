:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).

predicate_instr([]) --> [].
predicate_instr([C]) -->
    !,
    clause_instr(C).
predicate_instr([C0, C1|Cs]) -->
    [try_me(_)],
    clause_instr(C0),
    predicate_instr(C1, Cs).

predicate_instr(C0, []) -->
    [trust_me],
    clause_instr(C0).
predicate_instr(C0, [C|Cs]) -->
    [retry_me(_)],
    clause_instr(C0),
    predicate_instr(C, Cs).

clause_instr((H :- B)) -->
    !,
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
        body_instr(B1, [], false)
    ;   { Bs2 = [B1, B2|Bs] } ->
        [allocate],
        body_instr(B1, [B2|Bs], true)
    ).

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

body_instr(B, [], false) -->
    % This is wrong.
    { B == ! }, !.
body_instr(B, [], true) -->
    { B == ! }, !,
    [cut, deallocate, proceed].
body_instr(B, [], Allocated) -->
    body_instr(B),
    { functor(B, A, N) },
    (   { Allocated == true } ->
        [deallocate]
    ;   []
    ),
    [execute(A/N)].
body_instr(B0, [B1|Bs], false) -->
    % Unlikely.
    { B0 == ! }, !,
    body_instr(B1, Bs, false).
body_instr(B0, [B1|Bs], true) -->
    { B0 == ! }, !,
    [cut],
    body_instr(B1, Bs, true).
body_instr(B0, [B1|Bs], _Allocated) -->
    body_instr(B0),
    { functor(B0, A, N) },
    [call(A/N)],
    body_instr(B1, Bs, true).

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
        T =.. [_|As]
    }, !,
    get_arg_instr(As, 0, Ts),
    get_instr(Ts).
head_instr(_) --> [].

get_arg_instr([], _, []) --> [].
get_arg_instr([A|As], N0, Ts) -->
    [get(variable(A), _, x(N0))],
    { var(A) }, !,
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).
get_arg_instr([A|As], N0, Ts) -->
    [get(constant(A), x(N0))],
    { atomic(A) }, !,
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).
get_arg_instr([A|As], N0, Ts0) -->
    [get(structure(A), x(N0))],
    { compound(A) }, !,
    {   A =.. [_|Ts1],
        phrase(Ts1, Ts0, Ts)
    },
    unify_instr(Ts1), % Arguments.
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).

get_instr([]) --> [].
get_instr([T|Ts]) -->
    { var(T) }, !,
    get_instr(Ts).
get_instr([T|Ts]) -->
    { atomic(T) }, !,
    get_instr(Ts).
get_instr([T|Ts0]) -->
    [get(structure(T), x(_))],
    { compound(T) }, !,
    {   T =.. [_|Ts1],
        append(Ts0, Ts1, Ts)
    },
    unify_instr(Ts1), % Arguments.
    get_instr(Ts).

unify_instr([]) --> [].
unify_instr([T|Ts]) -->
    [unify(variable(T))],
    { var(T) }, !,
    unify_instr(Ts).
unify_instr([T|Ts]) -->
    [unify(constant(T))],
    { atomic(T) }, !,
    unify_instr(Ts).
unify_instr([T|Ts]) -->
    [unify(structure(T))],
    { compound(T) }, !,
    unify_instr(Ts).


body_instr(T) -->
    {   compound(T),
        T =.. [_|Ts]
    }, !,
    put_arg_instr(Ts, 0).
body_instr(_) --> [].

put_arg_instr([], _) --> [].
put_arg_instr([T|Ts], N0) -->
    [put(variable(T), _, x(N0))],
    { var(T) }, !,
    { N is N0 + 1 },
    put_arg_instr(Ts, N).
put_arg_instr([T|Ts], N0) -->
    [put(constant(T), x(N0))],
    { atomic(T) }, !,
    { N is N0 + 1 },
    put_arg_instr(Ts, N).
put_arg_instr([T|Ts0], N0) -->
    { compound(T) }, !,
    { T =.. [_|Ts1] },
    put_instr(Ts1),
    [put(structure(T), x(N0))],
    set_instr(Ts1),
    { N is N0 + 1 },
    put_arg_instr(Ts0, N).

put_instr([]) --> [].
put_instr([T|Ts]) -->
    { var(T) }, !,
    put_instr(Ts).
put_instr([T|Ts]) -->
    { atomic(T) }, !,
    put_instr(Ts).
put_instr([T|Ts0]) -->
    { compound(T) }, !,
    { T =.. [_|Ts1] },
    put_instr(Ts1),
    [put(structure(T), x(_))],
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
    [set(structure(T))],
    { compound(T) }, !,
    set_instr(Ts).
