% This is how the engine is booted.
true.

false :-
    fail.

throw(_) :-
    false.

once(G) :-
    call(G), !.

\=(A, A) :-
    !, false.
\=(_, _).

op(P, S, O) :-
    \=(O, [_|_]), !,
    '$op'(P, S, O).
op(P, S, [O]) :-
    op(P, S, O), !.
op(P, S, [O|Os]) :-
    op(P, S, O),
    op(P, S, Os).

?- op(1200, xfx, [:-, -->]).
?- op(1200,  fx, [:-, ?-]).
?- op(1100, xfy, [;]).
?- op(1050, xfy, [->]).
?- op(1000, xfy, [',']).

?- op(900,  fy, [\+]).
?- op(700, xfx, [=, \=, =..]).
?- op(700, xfx, [==, \==, @<, @>, @=<, @>=]).
?- op(700, xfx, [is, =:=, =\=, <, >, =<, >=]).

?- op(500, yfx, [+, -, \, /\, \/]).
?- op(400, yfx, [*, /, //, div, mod, rem, <<, >>]).
?- op(200, xfx, [**]).
?- op(200, xfy, [^]).
?- op(200,  fy, [+, -, \]).

repeat.
repeat :-
    repeat.

=(A, A).

p(a).
p(b).

cp :-
    p(a), !.
cp.

?- repeat, cp.

?- X = f(X).
