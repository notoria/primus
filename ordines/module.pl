/*
:- use(list, []).
:- use(list, [length/2]).
:- use(Module, _).
The Module is an atom in `([a-z][A-Z])([a-z][A-Z][0-9])*`.

How predicate name is defined?
predicate(G, P) :-
    control_constr(G), !,
    G =.. [A|As0],
    map(predicate, As0, As),
    G =.. [A|As].
predicate(G, P) :-
    builtin(G), !.
predicate(M:G, P) :-
    !,
    atom_chars(M, Cs0),
    G =.. [A0|As],
    atom_chars(A0, Cs1),
    append(Cs0, Cs1, Cs),
    atom_chars(A, Cs),
    P =.. [A|As].
predicate(G, _) :-
    throw(error(unknown_error(G), predicatte/2)).

A goal cannot be observed, it's undefined behavior.
p(G) :-
    write_to_stream(user_output, [], G), % cannot compile due to this observation.
    call(G).
q(G) :-
    G = H, % cannot compile due to this observation.
    call(H).

A goal must be ground.
?- call(list:map(=(A)), As).
?- call(list:map, =(A), As).
?- call(map, =(A), As).
*/

/* Version 0.1:
    current directory only.
    No term expansion.
    No operator management.

*/

?- consult(prepare_execute_cleanup).

load_from_path(Module0, ModStr) :-
    atom_chars(Module0, Cs0),
    append(Cs0, ".pl", Cs),
    atom_chars(Module, Cs),
    prepare_execute_cleanup(
        open_stream_from_file(Module, read, [], Stream),
        load_from_stream(Stream, Module0, ModStr),
        close_stream(Stream, [force(true)])
    ).

% Load, meta-predicate, name mangling.

% program(Modules, MetaPredicates)
% module(Name, Modules, Predicates)
load_from_stream(Stream, Module, module(Module, Modules, Predicates)) :-
    load_from_stream_(Stream, Modules, Predicates).

load_from_stream_(Stream, Ms, Ps) :-
    Params = [variables(Vs), variable_names(VNs), singletons(Ss)],
    read_from_stream(Stream, Params, Term),
    load_from_stream_(Stream, Term, Params, Ms, Ps).

load_from_stream_(_, Term-_, _, _) :-
    var(Term),
    throw(error(instantiation_error, load_from_stream/3)).
load_from_stream_(_, end_of_file, _, [], []) :- !.
load_from_stream_(Stream, (?-use(M, Ps0)), _, [M-Ps0|Ms], Ps) :-
    nonvar(M),
    atom(M), !,
    load_from_stream_(Stream, Ms, Ps).
load_from_stream_(Stream, (?-op(P, S, A)), _, Ms, Ps) :- !,
    '$op'(P, S, A), % TODO: Validation.
    load_from_stream_(Stream, Ms, Ps).
load_from_stream_(Stream, (?-_), _, Ms, Ps) :- !,
    % TODO: Crash or emit warning.
    load_from_stream_(Stream, Ms, Ps).
load_from_stream_(Stream, P, _, Ms, [P|Ps]) :-
    load_from_stream_(Stream, Ms, Ps).

% Term0 = (map(_, [])), MPs = ["list"-map, "error"-_], Ms = [

m([A|_], A).
m([_|As], A) :-
    m(As, A).

meta(_, A, N, As) :-
    m([call, '$exec'], A),
    N @> 0, !,
    length(As, N),
    '$sub'(N, 1, N0),
    As = [N0|As0],
    map(=(?), As0).
% meta(_, ',', 2, [0, 0]) :- !.
% meta(_, ;, 2, [0, 0]) :- !.
% meta(_, ->, 2, [0, 0]) :- !.
meta(Ms, A, N, As) :-
    length(As, N),
    G =.. [A|As],
    m(Ms, G).

meta(_, call, N) :-
    integer(N),
    N @> 0, !.
meta(_, '$exec', N) :-
    integer(N),
    N @> 0, !.
meta(_, ',', 2) :- !.
meta(_, ;, 2) :- !.
meta(_, ->, 2) :- !.
meta(Ms, A, N) :-
    m(Ms, A-N), !.

%?- call((a, b), L). % ','(a, b, L).
%?- my_call((a, b), L). % a(L), b(L).
%?- phrase((a, b), S0, S). % a(S0, S1), b(S1, S).

mpredicate(_, _, V, _) :-
    var(V),
    throw(error(instantiation_error, mpredicate/3)).
mpredicate(MPs, Ms, (H0 :- B0), (H :- B)) :-
    mterm(MPs, Ms, H0, H),
    mterm(MPs, Ms, B0, B).

mterm(_, _, V, _) :-
    var(V),
    throw(error(instantiation_error, mterm/3)).
mterm(MPs, Ms, T0, T) :-
    functor(T0, A, N),
    meta
