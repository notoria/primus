expr(Ns0, _) :-
    '$skip_max_sequence'(_, _, Ns0, Ns),
    var(Ns),
    throw(error(instantiation_error,expr/2)).
expr(Ns0, _) :-
    '$skip_max_sequence'(_, _, Ns0, Ns),
    Ns \= [],
    throw(error(type_error(list,Ns0),expr/2)).
expr(Ns, _) :-
    element(Ns, N),
    var(N),
    throw(error(instantiation_error,expr/2)).
% expr(Ns, _) :-
%     element(Ns, N),
%     nonvar(N),
%     \+ number(N),
%     throw(error(type_error(number,N),expr/2)).
expr(_, _=E) :-
    \+ ground(E),
    throw(error(instantiation_error,expr/2)).
expr(Ns, N=E) :-
    map(number, Ns),
    expr_(E, N).

expr_(E, _) :-
    \+ valid_expression(E),
    throw(error(evaluation_error(E),expr/2)).
expr_(E, N) :-
    number(E), !,
    N = E.
expr_(E0+E1, N) :-
    expr_(E0, N0),
    expr_(E1, N1),
    '$number_add'(N0, N1, N).
expr_(E0-E1, N) :-
    expr_(E0, N0),
    expr_(E1, N1),
    '$number_sub'(N0, N1, N).
expr_(E0*E1, N) :-
    expr_(E0, N0),
    expr_(E1, N1),
    '$number_mul'(N0, N1, N).
expr_(E0/E1, N) :-
    expr_(E0, N0),
    expr_(E1, N1),
    '$number_ddq'(N0, N1, N).

valid_expression(E) :-
    number(E).
valid_expression(_+_).
valid_expression(_-_).
valid_expression(_*_).
valid_expression(_/_).

% term_expansion((H :- B0), (H :- B)) :-
%     expand_expr(B0, B),
%     B0 \= B.

expand_expr(expr(Ns, _), throw(error(type_error(number, N), expr/2))) :-
    element(Ns, N),
    nonvar(N),
    \+ number(N), !.
expand_expr(expr(Ns, N=E), G) :-
    same_length(Ns, Gs0),
    map(copy_term(number(_)), Gs0),
    map(arg(1), Gs0, Ns),
    phrase(expand_expr_(Ns, E, N), Gs1),
    append(Gs0, Gs1, [G0|Gs]),
    foldl(conj, Gs, G0, G).

conj(G, Gs, (Gs, G)).

expand_expr_(Ns, N, N) -->
    { element(Ns, M), M == N }, !.
expand_expr_(Ns, E, N) -->
    { var(E) }, !,
    [expr_(E, N)].
expand_expr_(Ns, N, N) -->
    { nonvar(N), number(N) }, !.
expand_expr_(Ns, E0+E1, N) -->
    expand_expr_(Ns, E0, N0),
    expand_expr_(Ns, E1, N1),
    ['$number_add'(N0, N1, N)].
expand_expr_(Ns, E0-E1, N) -->
    expand_expr_(Ns, E0, N0),
    expand_expr_(Ns, E1, N1),
    ['$number_sub'(N0, N1, N)].
expand_expr_(Ns, E0*E1, N) -->
    expand_expr_(Ns, E0, N0),
    expand_expr_(Ns, E1, N1),
    ['$number_mul'(N0, N1, N)].
expand_expr_(Ns, E0/E1, N) -->
    expand_expr_(Ns, E0, N0),
    expand_expr_(Ns, E1, N1),
    ['$number_ddq'(N0, N1, N)].
