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

/*
Is = [control(allocate(2)),
get(variable(y(0)), x(0)),
put(constant(-1), x(1)),
get(variable(y(1)), x(1)),
control(call(repeat/0)),
put(value(y(1)), x(0)),
put(constant(1), x(1)),
put(value(y(0)), x(2)),
control(call('$add'/3)),
% get(variable(y(1)), x(2)),
get(variable(y(1)), x(3)),
control(deallocate),
control(proceed)]
% */

?- Is = [
    control(allocate(2)),
    get(variable(y(0)), x(0)),
    put(constant(-1), x(1)),
    get(variable(y(1)), x(1))|Is0],
    Is0 = [
    control(call(repeat/0)),
    put(value(y(1)), x(0)),
    put(constant(1), x(1)),
    put(value(y(0)), x(2)),
    control(call('$add'/3)),
    get(variable(y(1)), x(2)),
    control(proceed)
    ].
