/*
call_nth_(G, N) :-
    var(N), !,
    S = s(0),
    call(G),
    s(N0) = S,
    '$add'(N0, 1, N1),
    '$arg'(set, 1, S, N1),
    N = N1.
call_nth_(G, N) :-
    integer(N), !,
    N @> 0,
    S = s(0),
    call(G),
    s(N0) = S,
    '$add'(N0, 1, N1),
    '$arg'(set, 1, S, N1),
    N = N1, !.
call_nth_(_, N) :-
    throw(error(type_error(integer, N), call_nth/2)).
% */

% call_nth(_, N) :-
%     nonvar(N),
%     \+ integer(N),
%     throw(error(type_error(integer, N), call_nth/2)).
call_nth(G_0, N) :-
    var(N), !,
    '$call_nth'(G_0, N).
call_nth(G_0, N) :-
    integer(N), !,
    N @> 0,
    '$call_nth'(G_0, N), !.
call_nth(_, N) :-
    throw(error(type_error(integer, N), call_nth/2)).

% '$call_nth'(+callable_term, ?integer).
?- Is = [
        control(allocate(3)),
        get(variable(y(1)), x(1)), % To unify later.
        put(constant(0), x(1)),
        get(value(y(0)), x(1)), % Counter sets to zero.

        control(call(call/1, 3)),

        put(value(y(0)), x(0)),
        put(constant(1), x(1)),
        put(variable(y(2)), x(2)), % Reset cell.
        control(call('$add'/3, 3)),

        put(value(y(2)), x(2)), % Replace address of y(2) with value.
        get(variable(y(0)), x(2)), % Avoid unify to avoid backtracking.
        get(value(y(1)), x(2)), % Unify.

        control(deallocate),
        control(proceed)
    ],
    '$assemble'('$call_nth'/2, Is).

/*
?- Is = [
    control(allocate(5)), % Goal, N, Cut, N0, N1
    get(variable(y(1)), x(0)), % N
    get(variable(x(0)), x(1)), % Goal
    cut(get_level(y(2))), % Cut
    put(constant(0), x(1)),
    get(variable(y(3)), x(1)), % Initialize N0 to zero.
    control(call(call/1)),
    put(value(y(3)), x(0)), % N0
    put(constant(1), x(1)),
    put(variable(y(4)), x(2)), % Reset N0 to unify with N0 + 1.
    control(call('$add'/3)),
    put(unsafe_value(y(4)), x(2)),
    get(variable(y(3)), x(2)),
    put(variable(x(0)), x(0)),
    put(value(y(3)), x(1)),
    put(value(y(1)), x(2)),
    put(variable(x(3)), x(3)),
    put(variable(x(4)), x(4)),
    control(call('$compare'/5)), % '$compare'(O, N0, N, _, _)
    put(value(x(0)), x(3)),
    put(variable(x(0)), x(0)),
    control(call('$b'/1)),
    control(call('$b0'/1)),
    put(value(x(3)), x(0))
    cut(get_level(x(1))),
    put(value(y(2)), x(2)),
    choice(try_me_else(4)),
        get(constant(<), x(0)),
        cut(cut(x(1))),
        control(deallocate),
        control(proceed),
    choice(trust_me),
        cut(cut(x(2))),
        control(deallocate),
        control(proceed)
    ],
    '$assemble'('$nth_call'/2, Is).
% */
