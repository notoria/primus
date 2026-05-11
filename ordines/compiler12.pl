:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).

% seq([]) --> [].
% seq([S|Ss]) --> [S], seq(Ss).


list_filter(_, [], []).
list_filter(G, [L|Ls0], [L|Ls]) :-
    call(G, L), !,
    list_filter(G, Ls0, Ls).
list_filter(G, [_|Ls0], Ls) :-
    list_filter(G, Ls0, Ls).

/*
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

list_any(G, [L|_]) :-
    call(G, L).
list_any(G, [_|Ls]) :-
    list_any(G, Ls).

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

check(L, Ls) :-
    member(L0, Ls),
    L0 == L.

all(Lss, L) :-
    % maplist(list_any(==(L)), Lss).
    maplist(check(L), Lss).
% */

any(Lss, L) :-
    member(Ls, Lss),
    member(L0, Ls),
    L0 == L.

permanent_variables((H :- B), Vs) :-
    !,
    term_variables(H, Vs0),
    phrase(unfold((',')/2, [B]), Bs),
    maplist(term_variables, Bs, [Vs1|Vss1]),
    append(Vs0, Vs1, Vs2),
    permanent_variables_([Vs2|Vss1], Vss),
    append(Vss, Vs).
permanent_variables(B, Vs) :-
    phrase(unfold((',')/2, [B]), Bs),
    maplist(term_variables, Bs, Vss0),
    permanent_variables_(Vss0, Vss),
    append(Vss, Vs).

permanent_variables_([], []).
permanent_variables_([Vs0|Vss0], [Vs|Vss]) :-
    list_filter(any(Vss0), Vs0, Vs),
    permanent_variables_(Vss0, Vss).

% ?- (p(X, Y, Z) :- true, q(U, V, W), r(Y, Z, U), s(U, W), t(X, V)) = (H :- B), term_variables(H, Vs0), phrase(unfold((',')/2, [B]), Bs0), maplist(term_variables, Bs0, [Vs1|Vss1]), either(Vs0, Vs1, Vs2), p_v([Vs2|Vss1], Vss), any(Vss, Vs).

/*
instr_term_register(get(variable(A), B)), A, B).
instr_term_register(get(constant(A), B)), A, B).
instr_term_register(get(structure(A), B)), A, B).

instr_term_register(put(variable(A), B)), A, B).
instr_term_register(put(constant(A), B)), A, B).
instr_term_register(put(structure(A), B)), A, B).

instr_term_register(unify(variable(A))), A, _).
instr_term_register(unify(constant(A))), A, _).
instr_term_register(unify(structure(A))), A, _).

instr_term_register(set(variable(A))), A, _).
instr_term_register(set(constant(A))), A, _).
instr_term_register(set(structure(A))), A, _).
% */


term_(T, term(T, _)) :-
    var(T), !.
term_(T, term(T, _)) :-
    atomic(T), !.
term_(T0, term(T, _)) :-
    compound(T0), !,
    T0 =.. [F|Ts0],
    maplist(term_, Ts0, Ts),
    T =.. [F|Ts].

index(T) :-
    index_([], [T]).

index_(_, []).
index_(Vs, [term(T, R)|Ts]) :-
    var(T),
    member(term(T0, R), Vs),
    T == T0, !,
    index_(Vs, Ts).
index_(Vs0, [term(T, R)|Ts]) :-
    var(T), !,
    phrase((Vs0, [term(T, R)]), Vs),
    index_(Vs, Ts).
index_(Vs, [term(T, _)|Ts]) :-
    atomic(T), !,
    index_(Vs, Ts).
index_(Vs, [term(T, _)|Ts0]) :-
    compound(T), !,
    T =.. [_|Ts1],
    append(Ts0, Ts1, Ts),
    index_(Vs, Ts).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Code generator
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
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
    query_instr(?-(B)).

query_instr(?-(B)) -->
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
    { var(T) }, !.
head_instr(T) -->
    { atomic(T) }, !.
head_instr(T0) -->
    {   compound(T0),
        term_(T0, T1),
        index(T1),
        T1 = term(T, _),
        T =.. [_|As]
    }, !,
    get_arg_instr(As, 0, Ts),
    get_instr(Ts).

get_arg_instr([], _, []) --> [].
get_arg_instr([term(A, R)|As], N0, Ts) -->
    { var(A) }, !,
    [get(variable(R), x(N0))],
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).
get_arg_instr([term(A, _)|As], N0, Ts) -->
    { atomic(A) }, !,
    [get(constant(A), x(N0))],
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).
get_arg_instr([term(A0, _)|As], N0, Ts0) -->
    { compound(A0) }, !,
    {   A0 =.. [_|Ts1],
        functor(A0, A, N),
        phrase(Ts1, Ts0, Ts)
    },
    [get(structure(A/N), x(N0))],
    unify_instr(Ts1), % Arguments.
    { N1 is N0 + 1 },
    get_arg_instr(As, N1, Ts).

get_instr([]) --> [].
get_instr([term(T, _)|Ts]) -->
    { var(T) }, !,
    get_instr(Ts).
get_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    get_instr(Ts).
get_instr([term(T, x(R))|Ts0]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts1],
        functor(T, A, N),
        append(Ts0, Ts1, Ts)
    },
    [get(structure(A/N), x(R))],
    unify_instr(Ts1), % Arguments.
    get_instr(Ts).

unify_instr([]) --> [].
unify_instr([term(T, R)|Ts]) -->
    { var(T) }, !,
    [unify(variable(R))],
    unify_instr(Ts).
unify_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [unify(constant(T))],
    unify_instr(Ts).
unify_instr([term(T, R)|Ts]) -->
    { compound(T) }, !,
    [unify(variable(R))],
    unify_instr(Ts).


body_instr(T) -->
    { var(T) }, !.
body_instr(T) -->
    { atomic(T) }, !.
body_instr(T0) -->
    {   compound(T0),
        term_(T0, T1),
        index(T1),
        T1 = term(T, _),
        T =.. [_|Ts]
    }, !,
    put_arg_instr(Ts, 0).

put_arg_instr([], _) --> [].
put_arg_instr([term(T, R)|Ts], N0) -->
    { var(T) }, !,
    [put(variable(R), x(N0))],
    { N is N0 + 1 },
    put_arg_instr(Ts, N).
put_arg_instr([term(T, _)|Ts], N0) -->
    { atomic(T) }, !,
    [put(constant(T), x(N0))],
    { N is N0 + 1 },
    put_arg_instr(Ts, N).
put_arg_instr([term(T, _)|Ts], N0) -->
    { compound(T) }, !,
    {   T =.. [_|Ts0],
        functor(T, A, N)
    },
    put_instr(Ts0),
    [put(structure(A/N), x(N0))],
    set_instr(Ts0),
    { N1 is N0 + 1 },
    put_arg_instr(Ts, N1).

put_instr([]) --> [].
put_instr([term(T, _)|Ts]) -->
    { var(T) }, !,
    put_instr(Ts).
put_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    put_instr(Ts).
put_instr([term(T, x(R))|Ts]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts0],
        functor(T, A, N)
    },
    put_instr(Ts0),
    [put(structure(A/N), x(R))],
    set_instr(Ts0),
    put_instr(Ts).

set_instr([]) --> [].
set_instr([term(T, R)|Ts]) -->
    { var(T) }, !,
    [set(variable(R))],
    set_instr(Ts).
set_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [set(constant(T))],
    set_instr(Ts).
set_instr([term(T, R)|Ts]) -->
    [set(variable(R))],
    { compound(T) }, !,
    set_instr(Ts).
