validate_op(',') :-
    throw(error(permission_error(modify,operator,','), op/3)).
validate_op([]) :-
    throw(error(permission_error(create,operator,[]), op/3)).
validate_op({}) :-
    throw(error(permission_error(create,operator,{}), op/3)).

op(P, _, _) :-
    nonvar(P),
    \+ integer(P),
    throw(error(type_error(integer, P), op/3)).
op(_, S, _) :-
    nonvar(S),
    \+ atom(S),
    throw(error(type_error(atom, S), op/3)).

op(P, _, _) :-
    nonvar(P),
    element([P @< 0, P @> 1200], G_0),
    call(G_0),
    throw(error(domain_error(operator_priority, P), op/3)).
op(_, S, _) :-
    nonvar(S),
    \+ element([xfx, yfx, xfy, fx, fy, xf, yf], S),
    throw(error(domain_error(operator_specifier, S), op/3)).

op(_, _, Ops) :-
    nonvar(Ops),
    Ops = [_|_],
    '$skip_max_list'(_, _, Ops, Xs),
    nonvar(Xs),
    Xs \= [],
    throw(error(type_error(list, Ops), op/3)).
op(P, S, Ops) :-
    \+ ground(Ops),
    throw(error(instantiation_error, op/3)).

op(P, S, Ops) :-
    Ops = [_|_],
    map(validate_op, Ops).
op(P, S, Ops) :-
    \+ ground(P+S),
    throw(error(instantiation_error, op/3)).
op(P, S, Ops) :-
    Ops = [_|_], !,
    map('$op'(P, S), [Op|Ops]).
op(P, S, Op) :-
    validate_op(Op).
op(P, S, Op) :-
    '$op'(P, S, Op).
