:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).


/*
pre_order(T, Ts) :-
    pre_order([], T, Ts).

pre_order(_Visited, T0, [T0]) :-
    var(T0), !.
pre_order(_Visited, T0, [T0]) :-
    atomic(T0), !.
pre_order(Visited, T0, []) :-
    member(T, Visited), T == T0.
pre_order(Visited, T0, Ts) :-
    compound(T0), !,
    T0 =.. [_|Args],
    maplist(pre_order([T0|Visited]), Args, Tss0),
    append([[T0]|Tss0], Ts).

% */

/*
pre_order(T, Ts) :-
    pre_order([T], [], RevTs),
    reverse(RevTs, Ts).

pre_order([], Ts, Ts).
pre_order([T|Ts0], Ts1, Ts) :-
    var(T), !,
    pre_order(Ts0, [T|Ts1], Ts).
pre_order([T|Ts0], Ts1, Ts) :-
    atomic(T), !,
    pre_order(Ts0, [T|Ts1], Ts).
pre_order([T|Ts0], Ts1, Ts) :-
    compound(T), !,
    T =.. [_|Ts2],
    pre_order(Ts2, [T|Ts1], Ts3),
    pre_order(Ts0, Ts3, Ts).

breadth_first(T, Ts) :-
    breadth_first([T], [T], RevTs),
    reverse(RevTs, Ts).

breadth_first([], Ts, Ts).
% breadth_first([T|Ts0], Ts1, Ts) :-
%     var(T), !,
%     breadth_first(Ts0, Ts1, Ts).
% breadth_first([T|Ts0], Ts1, Ts) :-
%     atomic(T), !,
%     breadth_first(Ts0, Ts1, Ts).
breadth_first([T|Ts0], Ts1, Ts) :-
    compound(T), !,
    T =.. [_|Ts2],
    % append([T], Ts2, Ts3),
    % append(Ts0, Ts2, Ts4),
    % reverse(Ts3, Ts1, Ts5),
    % breadth_first(Ts4, Ts5, Ts).

    % append([T], Ts2, Ts3),
    append(Ts0, Ts2, Ts4),
    reverse(Ts2, Ts1, Ts5),
    breadth_first(Ts4, Ts5, Ts).
breadth_first([_|Ts0], Ts1, Ts) :-
    breadth_first(Ts0, Ts1, Ts).

list_terms(Ls, Ts) :-
    list_terms(Ls, [], -1, Ts).
list_terms([], _, _, []).
list_terms([L|Ls], Visited, N, [term(L, N0, _)|Ts]) :-
    member(L0-N0, Visited), L0 == L, !,
    list_terms(Ls, Visited, N, Ts).
% list_terms([L|Ls], Visited, N, Ts) :-
%     member(L0-N0, Visited), L0 == L, !,
%     list_terms(Ls, Visited, N, Ts).
list_terms([L|Ls], Visited, N0, [term(L, N0, _)|Ts]) :-
    '$add'(N0, 1, N),
    list_terms(Ls, [L-N0|Visited], N, Ts).
% */

terms(T0, term(_, _, T0)) :-
    var(T0), !.
terms(T0, term(_, _, T0)) :-
    atomic(T0), !.
terms(T0, term(_, _, T)) :-
    compound(T0), !,
    T0 =.. [F|As0],
    maplist(terms, As0, As),
    T =.. [F|As].

'$add'(A, B, C) :-
    C is A + B.

register(N0, T) :-
    register_([T], N0).

register_([], _).
register_([term(N0, _, T)|Ts], N0) :-
    var(T), !,
    '$add'(N0, 1, N),
    register_(Ts, N).
register_([term(N0, _, T)|Ts], N0) :-
    atomic(T), !,
    '$add'(N0, 1, N),
    register_(Ts, N).
register_([term(N0, _, T)|Ts0], N0) :-
    compound(T), !,
    T =.. [_|Ts1],
    append(Ts0, Ts1, Ts),
    '$add'(N0, 1, N),
    register_(Ts, N).

instr(term(_, _, T)) -->
    { T =.. [_|As] },
    instr__(As).
instr__([]) --> [].
instr__([T|Ts]) --> [],
    instr_(T),
    instr__(Ts).

instr_([]) --> [].
instr_(term(N, I, T)) -->
    { var(T) }, !,
    [get(variable(T), x(I), x(N))].
instr_(term(N, _, T)) -->
    { atomic(T) }, !,
    [get(constant(T), x(N))].
instr_(term(N, I, T)) -->
    { compound(T) }, !,
    { functor(T, A, M) },
    [get(structure(A/M), x(N))],
    { T =.. [_|As] },
    instr_arg(As, Ts),
    list_instr(Ts).

instr_arg([], []) --> [].
instr_arg([term(_, I, T)|As], Ts) -->
    { var(T) }, !,
    [unify(variable(T), x(I))],
    instr_arg(As, Ts).
instr_arg([term(_, _, T)|As], Ts) -->
    { atomic(T) }, !,
    [unify(constant(T))],
    instr_arg(As, Ts).
instr_arg([term(N, I, T)|As], [term(N, I, T)|Ts]) -->
    { compound(T) }, !,
    [unify(variable(T), x(I))],
    instr_arg(As, Ts).

list_instr([]) --> [].
list_instr([T|Ts]) -->
    instr_(T),
    list_instr(Ts).

/*
instr([]) --> [].
instr([term(N, I, T)|Ts]) -->
    [get(variable(T), x(I), x(N))],
    var(T), !,
    instr(Ts).
instr([term(N, _, T)|Ts]) -->
    [get(constant(T), x(N))],
    atomic(T), !,
    instr(Ts).
instr([term(N, I, T)|Ts]) -->
    [get(structure(T), x(I), x(N))],
    compound(T), !,
    { T =.. [_|As] },
    instr_arg(As),
    instr(Ts).
% */

/*
terms_(Ls, Ts) :-
    terms_(Ls, -1, Ts).

terms_([], _, []).
terms_([L|Ls], N, [term(L, -1, _)|Ts]) :-
    false,
    % Skipping atomic doesn't help (how to handle the first n arguments of p/n?).
    atomic(L), !,
    terms_(Ls, N, Ts).
terms_([L|Ls], N0, [term(L, N0, _)|Ts]) :-
    '$add'(N0, 1, N),
    terms_(Ls, N, Ts).
% */
