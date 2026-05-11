/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * Operators.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?-('$op'(1200, xfx, :-)).
?-('$op'(1200, xfx, -->)).
?-('$op'(1200,  fx, ?-)).
?- '$op'(1200,  fx, :-).
?- '$op'(1100, xfy, ;).
?- '$op'(1050, xfy, ->).
%?- '$op'(1000, xfy, ',').

?- '$op'(900,  fy, \+).

?- '$op'(700, xfx, =).
?- '$op'(700, xfx, \=).
?- '$op'(700, xfx, =..).

?- '$op'(700, xfx, ==).
?- '$op'(700, xfx, \==).
?- '$op'(700, xfx, @<).
?- '$op'(700, xfx, @>).
?- '$op'(700, xfx, @=<).
?- '$op'(700, xfx, @>=).

?- '$op'(700, xfx, is).
?- '$op'(700, xfx, =:=).
?- '$op'(700, xfx, =\=).
?- '$op'(700, xfx, <).
?- '$op'(700, xfx, >).
?- '$op'(700, xfx, =<).
?- '$op'(700, xfx, >=).

?- '$op'(500, yfx, +).
?- '$op'(500, yfx, -).
?- '$op'(500, yfx, \).
?- '$op'(500, yfx, /\).
?- '$op'(500, yfx, \/).

?- '$op'(400, yfx, *).
?- '$op'(400, yfx, /).
?- '$op'(400, yfx, //).
?- '$op'(400, yfx, div).
?- '$op'(400, yfx, mod).
?- '$op'(400, yfx, rem).
?- '$op'(400, yfx, <<).
?- '$op'(400, yfx, >>).

?- '$op'(200, xfx, **).

?- '$op'(200, xfy, ^).

?- '$op'(200, fy, +).
?- '$op'(200, fy, -).
?- '$op'(200, fy, \).

=(A, A).

member(A, [A|_]).
member(A, [_|As]) :-
    member(A, As).

?- Is = [
    control(allocate(5)), % Goal, N, Cut, N0, N1
    get(variable(y(1)), x(0)), % N
    get(variable(x(0)), x(1)), % Goal
    cut(get_level(y(2))), % Cut
    put(constant(0), x(1)),
    get(variable(y(3)), x(1)), % Initialize N0 to zero.
    control(call(call/1))|Is0],

    Is0 = [put(value(y(3)), x(0)), % N0
    put(constant(1), x(1)),
    put(variable(y(4)), x(2)), % Reset N0 to unify with N0 + 1.
    control(call('$add'/3)),
    put(unsafe_value(y(4)), x(2)),
    get(variable(y(3)), x(2))|Is1],

    Is1 = [put(variable(x(0)), x(0)),
    put(value(y(3)), x(1)),
    put(value(y(1)), x(2)),
    put(variable(x(3)), x(3)),
    put(variable(x(4)), x(4)),
    control(call('$compare'/5))|Is2], % '$compare'(O, N0, N, _, _)

    % B0 = B
    Is2 = [put(value(x(0)), x(3)),
    put(variable(x(0)), x(0)),
    control(call('$b'/1)),
    control(call('$b0'/1)),
    put(value(x(3)), x(0))|Is3],

    Is3 = [cut(get_level(x(1))),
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
'$assemble'('$nth_call'/2, Is), '$nth_call'(2, member(_, "abc")).
