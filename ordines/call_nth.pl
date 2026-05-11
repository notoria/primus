/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    call_nth/2
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% call_nth(_, N) :-
%     '$nonvariable'(N),
%     \+ integer(N), !,
%     throw(error(type_error(integer,N),call_nth/2)).
call_nth(G_0, N) :-
    '$variable'(N), !,
    '$call_nth'(G_0, N).
call_nth(G_0, N) :-
    '$integer'(N), !,
    N @> 0,
    '$call_nth'(G_0, N), !.
call_nth(_, N) :-
    throw(error(type_error(integer,N),call_nth/2)).

% '$call_nth'(?term, ?integer).
?- Is = [
        control(allocate(3)),
        get(variable(y(0)), x(1)), % To unify later.
        put(constant(0), x(1)),
        get(variable(y(1)), x(1)), % Counter sets to zero.

        control(call(call/1, 3)),

        put(constant(1), x(0)),
        put(value(y(1)), x(1)),
        put(variable(y(2)), x(2)), % Reset cell.
        control(call('$number_add'/3, 3)),

        put(value(y(2)), x(2)), % Replace address of y(2) with value.
        get(variable(y(1)), x(2)), % Avoid unify to avoid backtracking.
        get(value(y(0)), x(2)), % Unify.

        control(deallocate),
        control(proceed)
    ],
    '$assemble'('$call_nth'/2, Is).
