/*
expand_call(G0, G) :-
    functor(G0, call, _),
    G0 =.. [call, G1|As0],
    % G1 =.. As1,
    % append(As1, As0, As),
    % G2 =.. As,
    expand_call_(As0, G1, G2), !,
    expand_call(G2, G).
expand_call(G, G).

expand_call_([], G, G).
expand_call_([A0|As0], G0, G) :-
    G0 =.. As1,
    append(As1, [A0|As0], As),
    G =.. As.
% */

expand_call(G0, G) :-
    G0 =.. [A0|As0],
    expand_call_(A0, As0, As),
    G =.. As.

expand_call_(call, [A0|As0], As) :-
    !,
    expand_call_(A0, As0, As).
expand_call_(A0, As0, As) :-
    functor(A0, call, _),
    A0 =.. [call, A1|As1],
    append(As1, As0, As2), !,
    expand_call_(A1, As2, As).
expand_call_(A0, As0, As) :-
    A0 =.. As1,
    append(As1, As0, As).

?- '$op'(600, xfy, :).

module_expand_call(M0:G0, M:G) :-
    module_expand_call_(M0, G0, [], M, As),
    % call(G0) =.. [A0|As0],
    % module_expand_call_(M0, A0, As0, M, As),
    G =.. As.

module_expand_call_(M0, call, [A0|As0], M, As) :-
    !,
    module_expand_call_(M0, A0, As0, M, As).
module_expand_call_(M0, A0, As0, M, As) :-
    functor(A0, call, _),
    A0 =.. [call, A1|As1],
    append(As1, As0, As2), !,
    module_expand_call_(M0, A1, As2, M, As).
module_expand_call_(_, M0:A0, As0, M, As) :-
    !,
    module_expand_call_(M0, A0, As0, M, As).
module_expand_call_(M, A0, As0, M, As) :-
    A0 =.. As1,
    append(As1, As0, As).

module_make_goal(M:G0, G) :-
    G0 =.. [A0|As],
    atom_chars(M, Cs0),
    atom_chars(A0, Cs1),
    append(Cs0, ['_'|Cs1], Cs),
    atom_chars(A, Cs),
    G =.. [A|As].

constr(',', 2).
constr(;, 2).
constr(->, 2).
constr(!, 0).
constr(call, N) :-
    integer(N),
    N @> 0.
constr(once, 1).
constr('$exec', N) :-
    integer(N),
    N @> 0.

:(M, G0_0) :-
    functor(G0_0, Z, N),
    \+ constr(Z, N), !,
    G0_0 =.. [A0|As],
    atom_chars(M, Cs0),
    atom_chars(A0, Cs1),
    append(Cs0, ['_'|Cs1], Cs),
    atom_chars(A, Cs),
    G_0 =.. [A|As],
    call(G_0).
:(_, G0_0) :-
    '$exec'(G0_0).
:(M, G0_0) :-
