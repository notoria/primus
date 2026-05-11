:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).

% seq([]) --> [].
% seq([S|Ss]) --> [S], seq(Ss).

/*
merge(Vs0, Vs1, Vs) :-
    diff(Vs0, Vs1, Vs2),
    append(Vs0, Vs2, Vs).

diff(Vs0, [V|Vs1], Vs2) :-
    member(V0, Vs0), V0 == V, !,
    diff(Vs0, Vs1, Vs2).
diff(Vs0, [V|Vs1], [V|Vs2]) :-
    diff(Vs0, Vs1, Vs2).

intersect([], _, []).
intersect(_, [], []).
intersect([V|Vs0], Vs1, [V|Vs]) :-
    select(V1, Vs1, Vs2), V1 == V, !,
    intersect(Vs0, Vs2, Vs).
intersect([_|Vs0], Vs1, Vs) :-
    intersect(Vs0, Vs1, Vs).

intersect(Vs0, Vs1, Vs) :-
    intersect(Vs0, Vs1, [], RevVs),
    reverse(RevVs, Vs).
intersect_(Vs0, Vs1, Vs2, Vs) :-
    select(V0, Vs0, Vs3),
    maplist(\==(V0), Vs2),
    select(V1, Vs1, Vs4),
    V0 == V1, !,
    intersect_(Vs3, Vs4, [V0|Vs2], Vs).
intersect_(_, _, Vs, Vs).
% */

either(Vs0, Vs1, Vs) :-
    setof(V, (member(V, Vs0) ; member(V, Vs1)), Vs), !.
either(_, _, []).

% any(Vss, Vs) :-
%     setof(V, Vs0^(member(Vs0, Vss), member(V, Vs0)), Vs), !.
% any(_, []).

both(Vs0, Vs1, Vs) :-
    setof(V, V1^(member(V, Vs0), member(V1, Vs1), V == V1), Vs), !.
both(_, _, []).

/*
permanent_variables((H :- B)) -->
    !,
    {   term_variables(H, Vs0),
        phrase(unfold((',')/2, [B]), Bs0)
    },
    (   { Bs0 = [] } ->
        []
    ;   { Bs0 = [B0] } ->
        []
    ;   { Bs0 = [_, _|_] } ->
        {   maplist(term_variables, Bs0, [Vs1|Vss]),
            setof(V, (member(V, Vs0) ; member(V, Vs1)), Vs)

            % merge(Vs0, Vs1, Vs)
        },
        permanent_variables_([Vs|Vss], [])
    ).
permanent_variables(_) --> [].

permanent_variables_([]) --> [].
% permanent_variables_([Vs|Vss]) -->
% */

list_filter(_, [], []).
list_filter(G, [L|Ls0], [L|Ls]) :-
    call(G, L), !,
    list_filter(G, Ls0, Ls).
list_filter(G, [_|Ls0], Ls) :-
    list_filter(G, Ls0, Ls).

not(G, L) :-
    call(G, L), !,
    false.
not(_, _).

diff(Ls0, Ls1, L) :-
    member(L0, Ls0),
    L0 == L,
    maplist(\==(L), Ls1).

in(Ls0, L) :-
    member(L0, Ls0),
    L0 == L.

both(Ls0, Ls1, L) :-
    member(L0, Ls0),
    L0 == L,
    member(L1, Ls1),
    L1 == L.

either(Ls0, _Ls1, L) :-
    member(L0, Ls0),
    L0 == L.
either(_Ls0, Ls1, L) :-
    member(L1, Ls1),
    L1 == L.

check(L, Ls) :-
    member(L0, Ls),
    L0 == L.

all(Lss, L) :-
    maplist(check(L), Lss).

any(Lss, L) :-
    member(Ls, Lss),
    member(L0, Ls),
    L0 == L.

list_unique(Ls0, Ls) :-
    list_unique_(Ls0, [], RevLs),
    reverse(RevLs, Ls).

list_unique_([], Ls, Ls).
list_unique_([L0|Ls0], Ls1, Ls) :-
    member(L1, Ls1),
    L0 == L1, !,
    list_unique(Ls0, Ls1, Ls).
list_unique_([L|Ls0], [L|Ls1], Ls) :-
    list_unique(Ls0, Ls1, Ls).

permanent_variables((H :- B), Vs) :-
    !,
    term_variables(H, Vs0),
    phrase(unfold((',')/2, [B]), Bs0),
    maplist(term_variables, Bs0, [Vs1|Vss1]),
    append(Vs0, Vs1, Vs2),
    permanent_variables_([Vs2|Vss1], Vss),
    append(Vss, Vs).
permanent_variables(B, Vs) :-
    phrase(unfold((',')/2, [B]), Bs0),
    maplist(term_variables, Bs0, Vss0),
    permanent_variables_(Vss0, Vss),
    append(Vss, Vs).

permanent_variables_([], []).
permanent_variables_([Vs0|Vss0], [Vs|Vss]) :-
    list_filter(any(Vss0), Vs0, Vs),
    permanent_variables_(Vss0, Vss).

% ?- (p(X, Y, Z) :- true, q(U, V, W), r(Y, Z, U), s(U, W), t(X, V)) = (H :- B), term_variables(H, Vs0), phrase(unfold((',')/2, [B]), Bs0), maplist(term_variables, Bs0, [Vs1|Vss1]), either(Vs0, Vs1, Vs2), p_v([Vs2|Vss1], Vss), any(Vss, Vs).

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
        (   { member(C, Bs2), C == ! } ->
            [get_level]
        ;   []
        ),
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
