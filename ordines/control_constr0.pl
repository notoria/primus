/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

true.

once(G_0) :-
    call(G_0), !.

% /* ','(G0, G) :- '$b0'(B0), '$exec'(G0), '$b0'(B0), '$exec'(G), '$b'(B0).
?- '$assemble'((',')/2, [
        control(allocate(2)),
        cut(get(y(0))),
        get(variable(y(1)), x(1)),
        control(call('$exec'/1, 2)),
        cut(set(y(0))),
        put(value(y(1)), x(0)),
        control(call('$exec'/1, 1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed)
    ]).
% */

?- '$assemble'(!/0, [cut(neck),control(proceed)]).

% /* ->(G0, G) :- '$b0'(B0), once(G0), '$b0'(B0), '$exec'(G).
?- '$assemble'((->)/2, [
        control(allocate(2)),
        cut(get(y(0))),
        get(variable(y(1)), x(1)),
        control(call(once/1, 2)),
        put(value(y(1)), x(0)),
        cut(set(y(0))),
        control(deallocate),
        control(execute('$exec'/1))
    ]).
% */

?- '$assemble'((;)/2, [
        get(variable(x(2)), x(0)),
        cut(get(x(0))),
        cut(block),
        choice(try_me_else(13)),
        control(allocate(3)),
        get(variable(y(1)), x(0)), % Store B0.
        get(structure((->)/2), x(2)),
        unify(variable(x(0))),
        unify(variable(y(0))),
        cut(get(y(2))),
        control(call(once/1, 3)),
        cut(cut(y(2))),
        cut(set(y(1))),
        put(value(y(0)), x(0)),
        control(deallocate),
        control(execute('$exec'/1)),

        choice(retry_me_else(4)),
        cut(set(x(0))),
        put(value(x(2)), x(0)),
        control(execute('$exec'/1)),

        choice(trust_me),
        cut(set(x(0))),
        put(value(x(1)), x(0)),
        control(execute('$exec'/1))
    ]).

    /*
    [
        set_noa(3), % Something like this.
        cut(get(x(2)),
        cut(block),
        choice(try_me_else(13)),
        control(allocate(3)),
        get(structure((->)/2), x(3)),
        unify(variable(x(0))),
        unify(variable(y(0))),
        get(variable(y(1)), x(2)), % Store B0.
        cut(get(y(2))),
        control(call(once/1, 3)),
        cut(cut(y(2))),
        cut(set(y(1))),
        put(value(y(0)), x(0)),
        control(deallocate),
        control(execute('$exec'/1)),

        choice(retry_me_else(3)),
        cut(set(x(2))),
        control(execute('$exec'/1)),

        choice(trust_me),
        cut(set(x(2))),
        put(value(x(1)), x(0)),
        control(execute('$exec'/1))
    ]
    % */
