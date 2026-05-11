:- use_module(library(dcgs)).
:- use_module(library(lists)).

unifiable(T0, T1, U) :-
    % \+ \+ T0 = T1,
    phrase(unifiable_([], [T0=T1]), U).

make_eq(A, B, A=B).

unifiable_(_, []) --> [].
% unifiable_(Visited, [T0=T1|Eqs]) -->
%     { T0 == T1 }, !,
%     unifiable_(Visited, Eqs).
unifiable_(Visited, [Eq|Eqs]) -->
    { member(Eq0, Visited), Eq0 == Eq }, !,
    unifiable_(Visited, Eqs).
unifiable_(Visited, [T0=T1|Eqs]) -->
    { atomic(T0), atomic(T1) }, !,
    { T0 = T1 },
    unifiable_(Visited, Eqs).
unifiable_(Visited, [T0=T1|Eqs]) -->
    { nonvar(T0), nonvar(T1) }, !,
    { functor(T0, A, N),
      functor(T1, A, N),
      T0 =.. [A|As0],
      T1 =.. [A|As1],
      maplist(make_eq, As0, As1, Eqs0)
    },
    unifiable_([T0=T1|Visited], Eqs0),
    unifiable_(Visited, Eqs).
unifiable_(Visited, [T0=T1|Eqs]) -->
    { var(T0), var(T1) }, !, { T0=T1 }, unifiable_(Visited, Eqs).
unifiable_(Visited, [T0=T1|Eqs]) -->
    { var(T0) }, !, [T0=T1], unifiable_(Visited, Eqs).
unifiable_(Visited, [T0=T1|Eqs]) -->
    { var(T1) }, !, [T1=T0], unifiable_(Visited, Eqs).
% unifiable_([T0=T1|Eqs]) -->
%     { atomic(T0), atomic(T1) }, !, { T0 = T1 }, unifiable_(Eqs).
% unifiable_([T0=T1|Eqs]) -->
%     { compound(T0), compound(T1) }, !,
%     { T0 =.. [A|As0],
%       T1 =.. [A|As1],
%       maplist(make_eq, As0, As1, Eqs0)
%     },
%     unifiable_(Eqs0),
%     unifiable_(Eqs).

unifiable([], []) --> [].
unifiable([T0|Ts0], [T1|Ts1]) --> { var(T0) }, !, [T0=T1], unifiable(Ts0, Ts1).
unifiable([T0|Ts0], [T1|Ts1]) --> { var(T1) }, !, [T0=T1], unifiable(Ts0, Ts1).
unifiable([T0|Ts0], [T1|Ts1]) -->
    { atomic(T0), atomic(T1) }, !, { T0 = T1 }, unifiable(Ts0, Ts1).
unifiable([T0|Ts0], [T1|Ts1]) -->
    { compound(T0), compound(T1) }, !,
    { T0 =.. [A|As0], T1 =.. [A|As1] },
    unifiable(As0, As1),
    unifiable(Ts0, Ts1).

make_graph([]) --> [].
% make_graph([V=T|Eqs]) -->
%     { var(T) }, !,
%     [V-T, T-V],
%     make_graph(Eqs).
make_graph([_=T|Eqs]) -->
    { atomic(T) }, !,
    make_graph(Eqs).
make_graph([V=T|Eqs]) -->
    { term_variables(T, Vs) },
    make_graph_(V, Vs),
    make_graph(Eqs).

make_graph_(_, []) --> [].
make_graph_(V0, [V|Vs]) --> [V0-V], make_graph_(V0, Vs).

cycle(Path, VVs) :-
    term_variables(VVs, Vs),
    member(V0, Vs),
    cycle_([V0|Path], VVs), !.

cycle_([V0|Path], VVs) :-
    member(V1-V2, VVs), V1 == V0,
    member(V, [V0|Path]), V2 == V, !.
cycle_([V0|Path], VVs) :-
    member(V1-V, VVs), V1 == V0,
    cycle_([V, V0|Path], VVs).
