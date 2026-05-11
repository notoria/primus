member(Z, [A|As]) :-
    member_(As, A, Z).

% member_(_, Z, Z).
% member_([A|As], _, Z) :-
%     member_(As, A, Z).

?- '$assemble'(member_/3, [
    indexing(switch_on_term(0, 1, 2, 1, 2)), % The only change.
    choice(try_me_else(3)),
    get(value(x(1)),x(2)),
    control(proceed),
    choice(trust_me),
    get(list,x(0)),
    unify(variable(x(1))),
    unify(variable(x(0))),
    control(execute(member_/3))
]).
