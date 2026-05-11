% Ordines: Thu, 08 Dec 2022 10:49:29 +0100

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Operators.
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

?- '$op'(200, fy, -).
?- '$op'(200, fy, \).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    % Get current block.
    '$block'(Block),
    '$catch'(G, C, R, Block).

'$catch'(G, C, R, Block) :-
    % Install new block.
    '$b'(NewBlock),
    '$block'(NewBlock),
    call(G),
    '$end_block'(Block, NewBlock).
'$catch'(G, C, R, Block) :-
    % Reset.
    '$block'(Block),
    % Recorded ball.
    '$ball'(Ball),
    '$found_ball'(Ball, C, R).

'$found_ball'(Ball, Ball, R) :-
    !,
    '$erase_ball',
    call(R).
'$found_ball'(_, _, _) :-
    '$unwind_stack'.

'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$block'(Block),
    '$clean_block'(NewBlock).
'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$block'(NewBlock),
    false.

'$unwind_stack' :-
    '$block'(Block),
    '$b'(Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    '$variable'(Ball),
    throw(error(instantiation_error,throw/1)).
throw(Ball) :-
    '$ball'(Ball),
    '$unwind_stack'.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

true.

once(G) :-
    call(G), !.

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

?- '$assemble'(!/0, [cut(neck), control(proceed)]).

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

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Built-In.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

variable(T) :-
    '$variable'(T).

atomic(T) :-
    '$atomic'(T).

compound(T) :-
    '$compound'(T).

acyclic(T) :-
    '$acyclic'(T).

atom(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,atom/1)).
atom(T) :-
    '$atom'(T).

number(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,number/1)).
number(T) :-
    '$number'(T).

integer(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,integer/1)).
integer(T) :-
    '$integer'(T).

rational(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,rational/1)).
rational(T) :-
    '$rational'(T).

float(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,float/1)).
float(T) :-
    '$float'(T).

=(A, A).

\=(A, A) :-
    !, false.
\=(_, _).

\+(G_0) :-
    call(G_0), !,
    false.
\+(_).

compare(R, T, U) :-
    '$lcmp'(R, T, U, _, _).

=..(Term, As) :-
    '$variable'(Term),
    '$variable'(As), !,
    throw(error(instantiation_error,(=..)/2)).
=..(Term, As0) :-
    '$variable'(Term),
    '$skip_max_list'(_, _, As0, As),
    '$variable'(As), !,
    throw(error(instantiation_error,(=..)/2)).
=..(Term, As0) :-
    '$skip_max_list'(_, _, As0, As),
    '$nonvariable'(As),
    As \== [], !,
    throw(error(type_error(list,As0),(=..)/2)).
=..(Term, [A|_]) :-
    '$variable'(Term),
    '$variable'(A), !,
    throw(error(instantiation_error,(=..)/2)).
=..(Term, [A|_]) :-
    '$variable'(Term),
    \+ atomic(A), !,
    throw(error(type_error(atomic,A),(=..)/2)).
=..(Term, [A|As]) :-
    '$variable'(Term),
    \+ atom(A),
    '$nonvariable'(As),
    As \= [], !,
    % \+ '$tcmp'(=, As, [], _, _), !,
    throw(error(type_error(atom,A),(=..)/2)).
=..(Term, [A|As]) :-
    '$variable'(Term), !,
    '$skip_max_list'(N, _, As, []),
    '$univ'(Term, A, N, As, []).
=..(Term, [A|As]) :-
    '$univ'(Term, A, _, As, []).

arg(N, F, A) :-
    '$variable'(N), !,
    throw(error(instantiation_error,arg/3)).
arg(N, F, A) :-
    '$variable'(F), !,
    throw(error(instantiation_error,arg/3)).
arg(N, F, A) :-
    \+ integer(N), !,
    throw(error(type_error(integer,N),arg/3)).
arg(N, F, A) :-
    \+ compound(F), !,
    throw(error(type_error(compound,F),arg/3)).
arg(N0, F, A) :-
    '$number_sub'(N0, 1, N),
    '$arg'(unify, N, F, A).

arg0(N, F, A) :-
    '$variable'(N), !,
    throw(error(instantiation_error,arg0/3)).
arg0(N, F, A) :-
    '$variable'(F), !,
    throw(error(instantiation_error,arg0/3)).
arg0(N, F, A) :-
    \+ integer(N), !,
    throw(error(type_error(integer,N),arg0/3)).
arg0(N, F, A) :-
    \+ compound(F), !,
    throw(error(type_error(compound,F),arg0/3)).
arg0(N, F, A) :-
    '$arg'(unify, N, F, A).

functor(F, A, _) :-
    '$variable'(F),
    '$variable'(A), !,
    throw(error(instantiation_error,functor/3)).
functor(F, _, N) :-
    '$variable'(F),
    '$variable'(N), !,
    throw(error(instantiation_error,functor/3)).
functor(F, A, _) :-
    '$variable'(F),
    '$nonvariable'(A),
    \+ atomic(A), !,
    throw(error(type_error(atomic,A),functor/3)).
functor(F, _, N) :-
    '$variable'(F),
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),functor/3)).
functor(F, A, N) :-
    '$variable'(F),
    '$nonvariable'(A),
    '$nonvariable'(N),
    N @> 0,
    \+ atom(A), !,
    throw(error(type_error(atom,A),functor/3)).
functor(F, A, N) :-
    '$functor'(F, A, N).

halt :-
    halt(0).

halt(N) :-
    '$variable'(N), !,
    throw(error(instantiation_error,halt/1)).
halt(N) :-
    \+ integer(N), !,
    throw(error(type_error(integer,N),halt/1)).
halt(N) :-
    '$halt'(N).

atom_chars(A, Cs) :-
    '$variable'(A),
    '$variable'(Cs), !,
    throw(error(instantiation_error,atom_chars/2)).
atom_chars(A, _) :-
    '$nonvariable'(A),
    \+ atom(A), !,
    throw(error(type_error(atom,A),atom_chars/2)).
atom_chars(A, Cs) :-
    '$variable'(A),
    '$skip_max_list'(_, _, Cs, Xs),
    '$variable'(Xs), !,
    throw(error(instantiation_error,atom_chars/2)).
atom_chars(_, Cs) :-
    '$skip_max_list'(_, _, Cs, Xs),
    '$nonvariable'(Xs),
    Xs \== [], !,
    throw(error(type_error(list,Cs),atom_chars/2)).
atom_chars(A, Cs) :-
    '$atom_chars'(A, Cs).

atom_concat(A, _, _) :-
    '$variable'(A), !,
    throw(error(instantiation_error,atom_concat/3)).
atom_concat(_, B, _) :-
    '$variable'(B), !,
    throw(error(instantiation_error,atom_concat/3)).
atom_concat(A, _, _) :-
    \+ atom(A), !,
    throw(error(type_error(atom,A),atom_concat/3)).
atom_concat(_, B, _) :-
    \+ atom(B), !,
    throw(error(type_error(atom,B),atom_concat/3)).
atom_concat(_, _, AB) :-
    '$nonvariable'(AB),
    \+ atom(AB), !,
    throw(error(type_error(atom,AB),atom_concat/3)).
atom_concat(A, B, AB) :-
    atom_chars(A, As),
    atom_chars(B, Bs),
    append(As, Bs, ABs),
    atom_chars(AB, ABs).

atom_length(A, N) :-
    '$variable'(A), !,
    throw(error(instantiation_error,atom_length/2)).
atom_length(A, _) :-
    \+ atom(A), !,
    throw(error(type_error(atom,A),atom_length/2)).
atom_length(_, N) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),atom_length/2)).
atom_length(A, N) :-
    '$atom_length'(A, N).

number_chars(N, Cs) :-
    '$variable'(N),
    '$variable'(Cs), !,
    throw(error(instantiation_error,number_chars/2)).
number_chars(N, _) :-
    '$nonvariable'(N),
    \+ number(N), !,
    throw(error(type_error(number,N),number_chars/2)).
number_chars(N, Cs) :-
    '$variable'(N),
    '$skip_max_list'(_, _, Cs, Xs),
    '$variable'(Xs), !,
    throw(error(instantiation_error,number_chars/2)).
number_chars(N, Cs) :-
    '$variable'(N),
    '$skip_max_list'(_, _, Cs, Xs),
    '$nonvariable'(Xs),
    Xs \= [], !,
    % \+ '$tcmp'(=, Xs, [], _, _), !,
    throw(error(type_error(list,Cs),number_chars/2)).
number_chars(N, Cs) :-
    '$nonvariable'(N),
    '$nonvariable'(Cs),
    '$skip_max_list'(_, _, Cs, Xs),
    '$nonvariable'(Xs),
    Xs \== [], !,
    throw(error(type_error(list,Cs),number_chars/2)).
number_chars(N, Cs) :-
    '$number_chars'(N, Cs).

term_variables(_, Vs) :-
    '$nonvariable'(Vs),
    '$skip_max_list'(_, _, Vs, Xs),
    '$nonvariable'(Xs),
    Xs \== [], !,
    throw(error(type_error(list,Vs),term_variales/2)).
term_variables(T, Vs) :-
    '$term_variables'(T, Vs).

subsumes_term_(General, Specific) :-
    term_variables(Specific, SVs0),
    General = Specific,
    term_variables(SVs0, SVs1),
    '$tcmp'(=, SVs0, SVs1, _, _).

subsumes_term(General, Specific) :-
   \+ \+ (
        % term_variables(Specific, SVs0),
        % General = Specific,
        % term_variables(SVs0, SVs1),
        % SVs0 == SVs1
        subsumes_term_(General, Specific)
   ).

repeat.
repeat :-
    repeat.

dif(X, Y) :-
    '$tcmp'(=, X, Y, _, _), !,
    false.
dif(X, Y) :-
    % \+ '$tcmp'(=, X, Y, _, _),
    '$dif'(X, Y).

'$dif'(X, Y) :-
    X \= Y, !.
'$dif'(_, _) :-
    throw(error(instantiation_error,dif/2)).



if_(If_1, Then_0, Else_0) :-
    call(If_1, T),
    '$cc'(T, Then_0, Else_0).

'$cc'(T, Then_0, Else_0) :-
    '$variable'(T), !,
    throw(error(instantiation_error,if_/2)).
'$cc'(true, Then_0, Else_0) :-
    !,
    call(Then_0).
'$cc'(false, Then_0, Else_0) :-
    !,
    call(Else_0).
'$cc'(T, Then_0, Else_0) :-
    throw(error(type_error(boolean,T),if_/2)).


=(X, Y, T) :-
    '$tcmp'(=, X, Y, _, _), !,
    T = true.
=(X, Y, T) :-
    X \= Y, !,
    T = false.
=(X, X, true).
=(X, Y, false) :-
    dif(X, Y).

dif(X, Y, T) :-
    '$tcmp'(=, X, Y, _, _), !,
    T = false.
dif(X, Y, T) :-
    X \= Y, !,
    T = true.
dif(X, X, false).
dif(X, Y, true) :-
    dif(X, Y).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Sequence.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

all(G_1, Es) :-
    relate(G_1, Es).

any(G_1, [E|_]) :-
    call(G_1, E).
any(G_1, [_|Es]) :-
    any(G_1, Es).

map(G_2, Es0, Es) :-
    relate(G_2, Es0, Es).

append([], []).
append([Es0|Ess], Es) :-
    append(Es0, Es1, Es),
    append(Ess, Es1).

append([], Es, Es).
append([E|Es], Bs, [E|Cs]) :-
    append(Es, Bs, Cs).

fold(G_2, S, S).
fold(G_2, S0, S) :-
    call(G_2, S0, S1),
    fold(G_2, S1, S).

foldl(_, [], S, S).
foldl(G_3, [E|Es], S0, S) :-
    call(G_3, E, S0, S1),
    foldl(G_3, Es, S1, S).

% foldr(G_3, Es, S0, S) :-
%     reverse(Es, Fs),
%     foldl(G_3, Fs, S0, S).

foldr(_, [], S, S).
foldr(G_3, [E|Es], S0, S) :-
    foldr(G_3, Es, S0, S1),
    call(G_3, E, S1, S).

chain_(R_2, E, S0, S) :-
    call(R_2, S0, E),
    S = E.

chain(R_2, []).
chain(R_2, [E|Es]) :-
    foldl(chain_(R_2), Es, E, _).

element([E|_], E).
element([_|Es], E) :-
    element(Es, E).

last([E0|Es], E) :-
    last(Es, E0, E).

last([], E, E).
last([E0|Es], _, E) :-
    last(Es, E0, E).

length(_, N) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),length/2)).
length(_, N) :-
    '$nonvariable'(N),
    integer(N),
    N @< 0, !,
    throw(error(domain_error(not_less_than_zero,N),length/2)).
length(Es, N) :-
    length_(Es, 0, N).
% length(Es, N) :-
%     '$skip_max_list'(Skip, N, Es, Xs),
%     length_(Skip, N, Es, Xs).

length_(Es, N0, N) :-
    '$nonvariable'(Es),
    Es = [], !,
    % '$tcmp'(=, Es, [], _, _), !,
    N0 = N.
length_(Es, N0, N) :-
    '$nonvariable'(N),
    N0 = N, !,
    % '$tcmp'(=, N0, N, _, _), !,
    Es = [].
length_([], N, N).
length_([_|Es], N0, N) :-
    '$number_add'(1, N0, N1),
    length_(Es, N1, N).

/*
length_(Skip, N, _Xs0, Xs) :-
    '$tcmp'(=, Xs, [], _, _), !,
    Skip = N.
length_(Skip, N, _Xs0, Xs) :-
    '$variable'(Xs), !,
    length_completion(Skip, N, Xs).
% length_(Skip, N, _Xs0, Xs) :-
%     '$variable'(N),
%     functor(Xs, '.', 2),
%     throw(error(resource_error(finite_memory),length/2)).
%     repeat, false.

length_completion(Skip, N, Xs) :-
    '$variable'(N), !,
    length_count_(Xs, Skip, N).
length_completion(Skip, N, Xs) :-
    Skip @=< N,
    length_count_(Xs, Skip, N), !.

length_count_([], N, N).
length_count_([_|Es], N0, N) :-
    '$number_add'(1, N0, N1),
    length_count_(Es, N1, N).
%*/

nth0(N, Es, E) :-
    nth0(N, Es, E, _).

nth0(N, Es0, E, Es) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),nth0/3)).
nth0(N, Es0, E, Es) :-
    '$nonvariable'(N),
    N @< 0, !,
    throw(error(domain_error(not_less_than_zero,N),nth0/3)).
nth0(N, Es0, E, Es) :-
    '$variable'(N), !,
    nth0_(E, 0, N, Es0, Es).
nth0(N, Es0, E, Es) :-
    '$skip_max_list'(N0, N, Es0, Es1),
    nth0_(E0, N0, N, Es1, Es2), !,
    E = E0,
    Es = Es2.

nth0_(E, N, N, [E|Es], Es).
nth0_(E, N0, N, [_|Es0], Es) :-
    '$number_add'(1, N0, N1),
    nth0_(E, N1, N, Es0, Es).

reverse(Es0, Es) :-
    same_length(Es0, Es),
    reverse(Es0, [], Es).

reverse([], Es, Es).
reverse([E|Es0], Es1, Es) :-
    reverse(Es0, [E|Es1], Es).

same_length([], []).
same_length([_|As], [_|Bs]) :-
    same_length(As, Bs).

select(E0, [E0|Es], Es).
select(E0, [E|Es0], [E|Es]) :-
    select(E0, Es0, Es).

subseq([], [], []).
subseq([A|As], Bs, [A|Cs]) :-
    subseq(As, Bs, Cs).
subseq([A|As], [A|Bs], Cs) :-
    subseq(As, Bs, Cs).

sort(Es0, _) :-
    '$skip_max_list'(_, _, Es0, Es),
    '$variable'(Es),
    throw(error(instantiation_error,sort/2)).
sort(Es0, _) :-
    '$skip_max_list'(_, _, Es0, Es),
    Es \= [], !,
    throw(error(type_error(list,Es0),sort/2)).
sort(_, Es0) :-
    '$skip_max_list'(_, _, Es0, Es),
    '$nonvariable'(Es),
    Es \= [], !,
    throw(error(type_error(list,Es0),sort/2)).
sort(Es0, Es) :-
    '$sort'(@<, Es0, Es),
    chain(@<, Es).

% relate/N, N>1.
relate(_, []).
relate(G_1, [E|Es]) :-
    call(G_1, E),
    relate(G_1, Es).

relate(_, [], []).
relate(G_2, [E0|Es0], [E|Es]) :-
    call(G_2, E0, E),
    relate(G_2, Es0, Es).

relate(_, [], [], []).
relate(G_3, [E0|Es0], [E1|Es1], [E|Es]) :-
    call(G_3, E0, E1, E),
    relate(G_3, Es0, Es1, Es).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Number.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

between(A, _B, _N) :-
    '$variable'(A),
    throw(error(instantiation_error,between/2)).
between(_A, B, _N) :-
    '$variable'(B),
    throw(error(instantiation_error,between/2)).
between(A, _B, _N) :-
    \+ integer(A),
    throw(error(type_error(integer,A),between/2)).
between(_A, B, _N) :-
    \+ integer(B),
    throw(error(type_error(integer,B),between/2)).
between(_A, _B, N) :-
    '$nonvariable'(N),
    \+ integer(N),
    throw(error(type_error(integer,N),between/2)).
between(A, B, N) :-
    '$nonvariable'(N), !,
    A @=< B,
    A @=< N,
    N @=< B.
between(A, B, N) :-
    A @< B,
    '$between'(A, B, N).
between(A, B, B) :-
    A @=< B.

'$between'(A, _, A).
'$between'(A0, B, N) :-
    '$number_add'(1, A0, A),
    A @< B,
    '$between'(A, B, N).

% intervalco(A, B, _N) :-
%     '$variable'(A), !,
%     throw(error(instantiation_error,intervalco/2)).
% intervalco(_A, B, _N) :-
%     '$variable'(B), !,
%     throw(error(instantiation_error,intervalco/2)).
% intervalco(A, _B, _N) :-
%     \+ integer(A), !
%     throw(error(type_error(integer,A),intervalco/2)).
% intervalco(_A, B, _N) :-
%     \+ integer(B), !,
%     throw(error(type_error(integer,B),intervalco/2)).
% intervalco(_A, _B, N) :-
%     '$nonvariable'(N),
%     \+ integer(N),
%     throw(error(type_error(integer,N),intervalco/2)).
% intervalco(A, B, N) :-
%     '$nonvariable'(N), !,
%     A @< B,
%     A @=< N,
%     N @< B.
% intervalco(A, B, N) :-
%     A @< B,
%     '$intervalco'(A, B, N).
% 
% '$intervalco'(A, _, A).
% '$intervalco'(A, B, N0) :-
%     '$number_add'(1, N0, N),
%     N @< B,
%     '$intervalco'(A, B, N).

succ(S0, S) :-
    '$variable'(S0),
    '$variable'(S),
    throw(error(instantiation_error,succ/2)).
succ(S0, S) :-
    element([S0,S], T),
    '$nonvariable'(T),
    \+ integer(T), !,
    throw(error(type_error(integer,T),succ/2)).
succ(S0, S) :-
    element([S0,S], T),
    '$nonvariable'(T),
    T @< 0, !,
    throw(error(domain_error(not_less_than_zero,T), succ/2)).
succ(S0, S) :-
    '$number_add'(1, S0, S),
    S0 @>= 0.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    charsio.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

char_code(Char, Code) :-
    '$variable'(Char),
    '$variable'(Code),
    throw(error(instantiation_error,char_code/2)).
char_code(Char, _) :-
    '$nonvariable'(Char),
    \+ atom(Char), !,
    throw(error(type_error(atom,Char),char_code/2)).
char_code(Char, _) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),char_code/2)).
char_code(_, Code) :-
    '$nonvariable'(Code),
    \+ integer(Code), !,
    throw(error(type_error(integer,Code),char_code/2)).
char_code(Char, Code) :-
    '$char_code'(Char, Code).

ctype(alnum).
ctype(alpha).
ctype(alphabetic).
ctype(alphanumeric).
ctype(ascii).
ctype(ascii_graphic).
ctype(ascii_punctuation).
ctype(binary_digit).
ctype(control).
ctype(decimal_digit).
ctype(exponent).
ctype(graphic).
ctype(graphic_token).
ctype(hexadecimal_digit).
ctype(layout).
ctype(lower).
ctype(meta).
ctype(numeric).
ctype(octal_digit).
ctype(octet).
ctype(prolog).
ctype(sign).
ctype(solo).
ctype(symbolic_control).
ctype(symbolic_hexadecimal).
ctype(upper).
ctype(whitespace).

char_type(Char, Type) :-
    '$variable'(Char),
    throw(error(instantiation_error,char_type/2)).
char_type(Char, Type) :-
    \+ atom(Char), !,
    throw(error(type_error(atom,Char),char_type/2)).
char_type(Char, Type) :-
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),char_type/2)).
char_type(Char, Type) :-
    ctype(Type),
    '$char_type'(Char, Type).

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
    integer(N), !,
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

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    findall/[3,4].
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$find_all_exit'(Index, E) :-
    '$istorage_deallocate'(Index),
    throw(E).

findall(Template, Goal, Instances, Tail) :-
    '$skip_max_list'(_, _, Instances, Zs),
    '$nonvariable'(Zs),
    Zs \= [], !,
    throw(error(type_error(list,Instances),findall/4)).
findall(Template, Goal, Instances, Tail) :-
    '$skip_max_list'(_, _, Tail, Zs),
    '$nonvariable'(Zs),
    Zs \= [], !,
    throw(error(type_error(list,Tail),findall/4)).
findall(Template, Goal, Instances, Tail) :-
    '$istorage_allocate'(Index),
    '$findall'(Template, Goal, Instances, Tail, Index).

'$findall'(Template, Goal, _Instances, _Tail, Index) :-
    % catch(Goal, E, ('$find_all_remove'(Index), throw(a))),
    catch(Goal, E, '$find_all_exit'(Index, E)),
    '$istorage_push'(Index, Template),
    false.
'$findall'(_Template, _Goal, Instances, Tail, Index) :-
    '$istorage_read'(forward, Index, Instances, Tail),
    '$istorage_deallocate'(Index).

findall(Template, Goal, Instances) :-
    findall(Template, Goal, Instances, []).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    prepare_execute_cleanup/3.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

prepare_execute_cleanup(S, G, C) :-
    once(S),
    execute_cleanup(G, C).

execute_cleanup(G, C) :-
    '$b'(B0),
    '$execute_cleanup'(G, C, B0).

'$execute_cleanup'(G, C, B0) :-
    '$b'(B1),
    catch(G, E, '$cleanup'(E, C)),
    '$b'(B),
    '$cleanup'(B1, B, C, B0).
'$execute_cleanup'(_, C, _) :-
    call(C), !,
    false.

'$cleanup'(E, C) :-
    catch(C, _, true),
    throw(E).
'$cleanup'(E, _) :-
    throw(E).

'$cleanup'(B, B, C, B0) :-
    call(C),
    '$b'(B0).
'$cleanup'(B, B, _, B0) :-
    '$b'(B0).
'$cleanup'(_, _, _, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Stream.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

open_stream_from_chars(Cs, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    reverse(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    element(Options, type(T)),
    element(Options, reposition(R)),
    element(Options, eof_action(EoS)),
    element(Options, alias(A)), !,
    '$open_stream_from_chars'(Cs, Modes, T, R, EoS, A, Stream).
    % catch(
    %     '$open_stream_from_chars'(Cs, Modes, T, R, EoS, A, Stream),
    %     error(E, _),
    %     throw(error(E,open_stream_from_chars/4))
    % ).

open_stream_from_file(Path, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    reverse(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    element(Options, type(T)),
    element(Options, reposition(R)),
    element(Options, eof_action(EoS)),
    element(Options, alias(A)), !,
    '$open_stream_from_file'(Path, Modes, T, R, EoS, A, Stream).
    % catch(
    %     '$open_stream_from_file'(Path, Modes, T, R, EoS, A, Stream),
    %     error(E, _),
    %     throw(error(E,open_stream_from_file/4))
    % ).

close_stream(Stream, Options0) :-
    reverse([force(false)|Options0], Options),
    element(Options, force(Force)), !,
    '$close_stream'(Stream, Force).
    % catch(
    %     '$close_stream'(Stream, Force),
    %     error(E, _),
    %     throw(error(E,close_stream/2))
    % ).

write_to_stream(Stream, Options0, Term) :-
    reverse(
        [variable_names([]),quoted(true),ops(false)|Options0],
        Options
    ),
    element(Options, variable_names(VNs0)),
    element(Options, quoted(Q)),
    element(Options, ops(I)), !,
        % TODO: in '$write_to_stream'/5
        '$term_variables'(Term, Vs),
        '$term_cycles'(VNs0+Term, Cs),
        extend_variable_list(fabricated, Vs, VNs0, VNs1),
        extend_variable_list(numeric, Cs, VNs1, VNs), !,
    '$write_to_stream'(Stream, VNs, Q, I, Term).
    % catch(
    %     '$write_to_stream'(Stream, VNs, Q, I, Term),
    %     error(E, _),
    %     throw(error(E,write_to_stream/3))
    % ).

write_to_chars(Options0, Term, Cs) :-
    reverse(
        [variable_names([]),quoted(true),ops(false)|Options0],
        Options
    ),
    element(Options, variable_names(VNs0)),
    element(Options, quoted(Q)),
    element(Options, ops(I)), !,
        % TODO: in '$write_to_stream'/5
        '$term_variables'(Term, Vs),
        '$term_cycles'(VNs0+Term, Ds),
        extend_variable_list(fabricated, Vs, VNs0, VNs1),
        extend_variable_list(numeric, Ds, VNs1, VNs), !,
    prepare_execute_cleanup(
        '$open_stream_from_chars'(
            "", [read,append], text, false, reset, _, Stream
        ),
        catch(
            '$write_to_chars'(Stream, VNs, Q, I, Term, Cs),
            error(E,_),
            throw(error(E,write_to_chars/3))
        ),
        '$close_stream'(Stream, false)
    ).

'$write_to_chars'(Stream, VNs, Q, I, Term, Cs) :-
    '$write_to_stream'(Stream, VNs, Q, I, Term),
    '$get_char'(Stream, end_of_file),
    '$get_chars'(Stream, _, Cs, []).

put_byte(Stream, Byte) :-
    '$variable'(Byte),
    throw(error(instantiation_error,put_byte/2)).
put_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ integer(Byte),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    element([Byte@<0,Byte@>=256], G_0),
    call(G_0),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(Stream, Byte) :-
    '$put_byte'(Stream, Byte).

put_char(Stream, Char) :-
    '$variable'(Char),
    throw(error(instantiation_error,put_char/2)).
put_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom(Char), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(Stream, Char) :-
    '$put_char'(Stream, Char).

write(A) :-
    '$write_atomic'(user_output, A).

writeq(A) :-
    write_to_stream(user_output, [ops(true)], A).

nl :-
    '$write_atomic'(user_output, '\n').

nl(Stream) :-
    '$write_atomic'(Stream, '\n').

flush_stream(Stream) :-
    '$flush_stream'(Stream).

peek_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ integer(Byte), !,
    throw(error(type_error(integer,Byte),peek_byte/2)).
peek_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    element([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),peek_byte/2)).
peek_byte(Stream, Byte) :-
    '$peek_byte'(Stream, Byte).

peek_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(Stream, Char) :-
    '$peek_char'(Stream, Char).

get_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ integer(Byte), !,
    throw(error(type_error(integer,Byte),get_byte/2)).
get_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    element([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),get_byte/2)).
get_byte(Stream, Byte) :-
    '$get_byte'(Stream, Byte).

get_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom(Char, 1), !,
    throw(error(type_error(character,Char),get_char/2)).
get_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),get_char/2)).
get_char(Stream, Char) :-
    '$get_char'(Stream, Char).

read_from_stream(Stream, Options0, Term) :-
    reverse(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    element(Options, variables(Vs)),
    element(Options, variable_names(VNs)),
    element(Options, singletons(Ss)), !,
    '$read_from_stream'(Stream, Term, Vs, VNs, Ss).
    % catch(
    %     '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
    %     error(E,_),
    %     throw(error(E,read_from_stream/3))
    % ).

read_from_chars(Cs, Options0, Term) :-
    reverse(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    element(Options, variables(Vs)),
    element(Options, variable_names(VNs)),
    element(Options, singletons(Ss)), !,
    prepare_execute_cleanup(
        '$open_stream_from_chars'(Cs, [read], text, false, eof_code, _, Stream),
        catch(
            '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
            error(E,read_from_stream/3),
            throw(error(E,read_from_chars/3))
        ),
        '$close_stream'(Stream, false)
    ).

stream_property(Stream, file_name(F)) :-
    '$stream_file_name'(Stream, F).
stream_property(Stream, modes(Modes)) :-
    '$stream_modes'(Stream, Modes).
stream_property(Stream, alias(Alias)) :-
    '$stream_alias'(Stream, Alias).
stream_property(Stream, end_of_stream(Eos)) :-
    '$stream_eos'(Stream, true, Eos).
stream_property(Stream, eof_action(EofA)) :-
    '$stream_eof_action'(Stream, EofA).
stream_property(Stream, reposition(Bool)) :-
    '$stream_reposition'(Stream, Bool).
stream_property(Stream, type(T)) :-
    '$stream_type'(Stream, T).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    consult/2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

consult(Path) :-
    '$variable'(Path),
    throw(error(instantiation_error,consult/1)).
consult(Path0) :-
    atom_chars(Path0, Path),
    consult_from_file(Path).

consult_from_file(Path) :-
    '$execute_directive'(include(Path), [], _, Ps, []),
    '$compile'(Ps).

consult_from_stream(Stream) :-
    '$consult_from_stream'(Stream, [], _, Ps, []),
    '$compile'(Ps).

'$consult_from_stream'(Stream, Paths0, Paths, Ps0, Ps) :-
    '$read_from_stream'(Stream, P, _, _, _),
    % read_from_stream(Stream, [], P), % Too slow.
    '$consult_from_stream'(Stream, P, Paths0, Paths, Ps0, Ps).

'$consult_from_stream'(Stream, P, _, _, _, _) :-
    '$variable'(P),
    throw(error(instantiation_error,consult_from_stream/1)).
'$consult_from_stream'(Stream, end_of_file, Paths, Paths, Ps, Ps) :- !.
'$consult_from_stream'(Stream, T, Paths0, Paths, Ps0, Ps) :-
    element([(:-D),(?-D)], T), !,
    '$execute_directive'(D, Paths0, Paths1, Ps0, Ps1),
    '$consult_from_stream'(Stream, Paths1, Paths, Ps1, Ps).
'$consult_from_stream'(Stream, P0, Paths0, Paths, [P0|Ps0], Ps) :-
    '$consult_from_stream'(Stream, Paths0, Paths, Ps0, Ps).

'$path'(Path, Path) :-
    append(_, ".pl", Path), !.
'$path'(Path0, Path) :-
    append(Path0, ".pl", Path).

'$execute_directive'(T, Paths, Paths, Ps, Ps) :-
    '$variable'(T),
    throw(error(instantiation_error,consult_from_stream/1)).
'$execute_directive'(T, Paths, Paths, Ps, Ps) :-
    \+ element([include(_),op(_,_,_)], T),
    % \+ subsumes_term(T, T0),
    throw(error(domain_error(directive,T),consult_from_stream/1)).
'$execute_directive'(include(Path0), Paths0, Paths, Ps0, Ps) :-
    ground(Path0),
    % must_be(chars, Path0, include/1),
    '$path'(Path0, Path),
    \+ element(Paths0, Path), !,
    Options = [type(text),reposition(false),eof_action(reset)],
    prepare_execute_cleanup(
        open_stream_from_file(Path, [read], Options, Stream),
        '$consult_from_stream'(Stream, [Path|Paths0], Paths, Ps0, Ps),
        close_stream(Stream, [force(true)])
    ).
'$execute_directive'(include(_), Paths, Paths, Ps, Ps).
'$execute_directive'(op(P, S, A), Paths, Paths, Ps, Ps) :-
    '$op'(P, S, A).

/*
compile_predicates_from_clauses(Ps) :-
    '$skip_max_list'(_, _, Ps, Ps0),
    compile_predicates_from_clauses_(Ps, Ps0).

compile_predicates_from_clauses_(_, Ps0) :-
    '$variable'(Ps0),
    throw(error(instantiation_error,compile_predicates_from_clauses/2)).
compile_predicates_from_clauses_(Ps, Ps0) :-
    Ps0 \= [],
    throw(error(type_error(list, Ps),compile_predicates_from_clauses/2)).
compile_predicates_from_clauses_(Ps, _) :-
    '$compile_predicates_from_clauses'(Ps).

% compile_predicates_from_clauses(Ps) :-
%     must_be(list, Ps),
%     % TODO: Validate the content.
%     '$compile_predicates_from_clauses'(Ps).
%*/

expand_terms([], []).
expand_terms([T0|Ts0], Ts1) :-
    catch(findall(T, expand_term(T0, T), Ts1, Ts), _, false),
    \+ '$tcmp'(=, Ts1, Ts, _, _), !,
    expand_terms(Ts0, Ts).
expand_terms([T0|Ts0], [T0|Ts]) :-
    expand_terms(Ts0, Ts).

expand_term(T0, T) :-
    findall(S, term_expansion(T0, S), Ts),
    Ts \= [], !,
    element(Ts, T1),
    expand_term(T1, T).
expand_term(T, T).

'$compile'([]).
'$compile'([P|Ps0]) :-
    append(Ps1, [T|Ps], [P|Ps0]),
    '$check_term_expansion'(T), !,
    '$load_term_expansion'(T),
    expand_terms(Ps1, Qs),
    '$compile_predicates_from_clauses'(Qs),
    '$compile'(Ps).
'$compile'([P|Ps0]) :-
    expand_terms([P|Ps0], Qs),
    '$compile_predicates_from_clauses'(Qs).

% '$check_term_expansion'(T) :-
%     '$variable'(T),
%     throw(error(instantiation_error,'$check_term_expansion'/1)).
'$check_term_expansion'(term_expansion(_,_)).
'$check_term_expansion'((term_expansion(_,_):-_)).

% '$process_term_expansion'((H:-B0), (H:-catch(B0,_,false))) :- !.
% '$process_term_expansion'(T, T).
%     % \+ subsumes_term((_:-_), T0).

% '$load_term_expansion'(T) :-
%     '$variable'(T),
%     throw(error(instantiation_error,'$load_term_expansion'/1)).
'$load_term_expansion'(T) :-
    % '$process_term_expansion'(T0, T),
    '$istorage_push'(0, T),
    '$istorage_read'(forward, 0, Ts, []),
    '$compile_predicates_from_clauses'(Ts).

?- /*'$istorage_deallocate'(0), */'$istorage_allocate'(Index), Index \= 0,
    '$write_atomic'(stream(2), 'system_error(loader).\n'),
    '$flush_stream'(stream(2)),
    'halt'(1).
?- '$load_term_expansion'((term_expansion(_,_):-false)).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Temporary.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

quoted(Cs0, _) :-
    '$variable'(Cs0),
    throw(error(instantiation_error,quoted/2)).
quoted(Cs0, Cs) :-
    quoted_(Cs0, Cs), !.

quoted_(Cs, Cs) :-
    element(["[]","{}","!",";"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C), \+ '$char_type'(C, graphic_token),
    % Handle single quote, layout, escape character.
    map('$char_chars', Cs0, Css),
    append(Css, Cs1),
    Cs0 \= Cs1,
    append(["'",Cs1,"'"], Cs).
quoted_(Cs0, Cs) :-
    Cs0 = [C|_],
    element([numeric,upper], T),
    '$char_type'(C, T),
    append(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    element([".",""], Cs0),
    append(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    element([['_'|_],[/,*|_]], Cs0),
    append(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C),
    element([solo,layout], T),
    '$char_type'(C, T),
    append(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C),
    element(",\"%`", C),
    append(["'",Cs0,"'"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C0),
    '$char_type'(C0, alphanumeric),
    element(Cs0, C1),
    '$char_type'(C1, graphic_token),
    append(["'",Cs0,"'"], Cs).
quoted_(Cs, Cs).

% `write_canonical_to_chars/3`?
write_term_to_chars0(Term, Settings, Cs) :-
    write_term_to_chars0(Term, [], Settings, Cs).

write_term_to_chars0(Term, _Visited, Settings, Cs) :-
    '$variable'(Term), !,
    element(Settings, variable_names(VNs)),
    element(VNs, A=V),
    '$tcmp'(=, V, Term, _, _),
    atom_chars(A, Cs), !.
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    number(Term), !,
    number_chars(Term, Cs).
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    atom(Term), !,
    atom_chars(Term, Cs0),
    quoted(Cs0, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    element(Visited, Term0), '$tcmp'(=, Term0, Term, _, _),
    element(Settings, variable_names(VNs)),
    element(VNs, A=V), '$tcmp'(=, V, Term, _, _), !,
    atom_chars(A, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    compound(Term), !,
    Term =.. [A|Args],
    write_term_to_chars0(A, Settings, Cs0),
    write_args_to_chars0(Args, [Term|Visited], Settings, Cs2),
    append([Cs0,"(",Cs2,")"], Cs).

write_args_to_chars0([A|As], Visited, Settings, Cs) :-
    write_args_to_chars0(As, A, Visited, Settings, Cs).

write_args_to_chars0([], A0, Visited, Settings, Cs) :-
    write_term_to_chars0(A0, Visited, Settings, Cs).
write_args_to_chars0([A|As], A0, Visited, Settings, Cs) :-
    write_term_to_chars0(A0, Visited, Settings, Cs0),
    write_args_to_chars0(As, A, Visited, Settings, Cs1),
    append([Cs0,",",Cs1], Cs).

extend_variable_list(Type, Vs, VNs0, VNs) :-
    reverse(VNs0, RevVNs0),
    once(extend_variable_list_(Type, Vs, 0, RevVNs0, RevVNs)),
    reverse(RevVNs, VNs).

extend_variable_list_(_, [], _, VNs, VNs).
extend_variable_list_(Type, [V|Vs], N, VNs0, VNs) :-
    element(VNs0, _=V0), '$tcmp'(=, V0, V, _, _), !,
    extend_variable_list_(Type, Vs, N, VNs0, VNs).
extend_variable_list_(Type, [V|Vs], N0, VNs0, VNs) :-
    variable_name(Type, VNs0, N0, N, A),
    extend_variable_list_(Type, Vs, N, [A=V|VNs0], VNs).

variable_name(fabricated, VNs, N0, N, A) :-
    '$nvariable'(fabricated, N0, A),
    unique_name(VNs, A), !,
    '$number_add'(1, N0, N).
variable_name(numeric, VNs, N0, N, A) :-
    number_chars(N0, Cs),
    atom_chars(A, ['_'|Cs]),
    unique_name(VNs, A), !,
    '$number_add'(1, N0, N).
variable_name(Type, VNs, N0, N, VN) :-
    '$number_add'(1, N0, N1),
    variable_name(Type, VNs, N1, N, VN).

unique_name(VNs, A) :-
    element(VNs, A0=_),
    A0 = A, !,
    false.
unique_name(_, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Debugger.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$reset_input'(S) :-
    '$stream_eos'(S, false, at),
    '$get_char'(S, _),
    false.
'$reset_input'(_).

'$output_newline'(Si, So) :-
    \+ '$stream_eos'(Si, true, not),
    '$write_atomic'(So, '\n'),
    '$flush_stream'(So),
    false.
'$output_newline'(_, _).

'$read_execute_print'(Si, So) :-
    '$write_atomic'(So, '?- '),
    '$flush_stream'(So),
    '$reset_input'(Si),
    read_from_stream(Si, [variables(Vs), variable_names(VNs)], Term),
    '$output_newline'(Si, So),
    '$execute_print'(Si, So, Term, Vs, VNs).

'$execute_print'(Si, So, Term, _, _) :-
    '$variable'(Term), !,
    throw(error(instantiation_error,call/1)).
'$execute_print'(Si, So, end_of_file, _, _) :-
    halt.
'$execute_print'(Si, So, [User], _, _) :-
    '$tcmp'(=, User, user, _, _),
    !,
    consult_from_stream(Si),
    nl(So).
'$execute_print'(Si, So, [Path], _, _) :-
    !,
    % '$execute_print'(all(consult, Paths), [], []).
    '$execute_print'(Si, So, consult(Path), [], []).
'$execute_print'(Si, So, Term, Vs0, VNs0) :-
    State = s(false, _),
    prepare_execute_cleanup(
        true,
        '$execute'(Term, E, Succeed),
        '$post_execute'(So, E, Succeed, Last)
    ),
    '$terms_equations'(E, VNs0, Terms, VNs),
    '$print_terms'(So, Terms, VNs, Cs),
    \+ '$read_key'(Si, So, State, Last, Cs),
    !.

'$execute'(Goal, E, true) :-
    catch('$call'(Goal), E, true).

'$call'(Goal) :-
    '$trace',
    call(Goal).

'$post_execute'(So, E, Succeed, true) :-
    '$variable'(E),
    '$variable'(Succeed),
    '$write_atomic'(So, '   false.\n'),
    '$flush_stream'(So).
'$post_execute'(_, _, _, true).

'$terms_equations'(E, VNs0, Terms, VNs) :-
    '$variable'(E), !,
    % Include new variables of interest, possibly some anonymous variables.
    '$term_variables'(VNs0, InterestVs),

    % Remake equations.
    relate('$remake_equation', VNs0, Terms0, VNs1),

    % Cyclic terms.
    '$term_cycles'(VNs0, Cs),

    % Extend.
    % extend_variable_list(InterestVs, VNs0, VNs2),
    %% append(InterestVs, Cs, Ts),
    %% extend_variable_list(Ts, VNs0, VNs2),
    %% append(VNs1, VNs2, VNs),
    extend_variable_list(fabricated, InterestVs, VNs0, VNs2),
    append(VNs0, VNs2, VNs3),
    extend_variable_list(numeric, Cs, VNs3, VNs4),
    append(VNs3, VNs5, VNs4),
    relate('$remake_equation', VNs5, Terms1, VNs6),
    append([VNs1, VNs2, VNs5, VNs6], VNs),

    % Remove duplicated and uninteresting variables.
    append(Terms0, Terms1, Terms2),
    reverse(Terms2, RevTerms),
    seen(RevTerms, [], Terms).
'$terms_equations'(E, _, Terms, VNs) :-
    '$term_variables'(E, Vs),
    '$term_cycles'(E, Cs),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Cs, [], VNs1),
    % Remake equations.
    relate('$remake_equation', VNs1, Terms0, VNs2),
    append([VNs0, VNs1, VNs2], VNs),
    append(Terms0, [throw(E)], Terms).

'$remake_equation'(A=T, V=T, A=V).

/*
print_terms(Terms, VNs, Cs) :-
    print_goal(Terms, VNs, Cs),
    '$write_atomic'(user_output, '   '),
    all('$write_atomic'(user_output), Cs),
    '$flush_stream'(user_output).

print_goal([], _VNs, "true").
print_goal([Term|Terms], VNs, Cs) :-
    map(print_goal_(VNs, ", "), [Term|Terms], Css),
    append(Css, Cs0),
    append(Cs, ", ", Cs0).

print_goal_(VNs, Append, Term, Cs) :-
    Settings = [variable_names(VNs)],
    once(write_term_to_chars0(Term, Settings, Cs0)),
    % phrase(print_(Term, Settings, [], _, _), Cs0),
    append(Cs0, Append, Cs).
% */

% /*
'$print_terms'(So, Terms, VNs, [C]) :-
    open_stream_from_chars(
        "   ",
        [read, append],
        [type(text), reposition(false), eof_action(reset)],
        Stream
    ),
    '$print_goal'(Terms, VNs, Stream),
    '$get_char'(Stream, end_of_file), % Reset stream.
    '$get_last'(Stream, C),
    '$transfer'(Stream, So),
    '$flush_stream'(So),
    '$close_stream'(Stream, false).

% print_terms_(Stream, Terms, VNs, [C]) :-
%     print_goal(Terms, VNs, Stream),
%     '$get_char'(Stream, end_of_file), % Reset stream.
%     get_last(Stream, C),
%     transfer(Stream, user_output),
%     '$flush_stream'(user_output).

'$print_goal'([], _, S) :-
    '$write_atomic'(S, true).
'$print_goal'([Term|Terms], VNs, S) :-
    '$print_goal_'(Terms, Term, VNs, S).

'$print_goal_'([], Term, VNs, S) :-
    write_to_stream(S, [variable_names(VNs),quoted(true),ops(true)], Term).
'$print_goal_'([Term|Terms], Term0, VNs, S) :-
    write_to_stream(S, [variable_names(VNs),quoted(true),ops(true)], Term0),
    '$write_atomic'(S, ', '),
    '$print_goal_'(Terms, Term, VNs, S).

'$get_last'(S, C) :-
    '$get_char'(S, C0),
    '$get_last'(S, C0, C0, C), !.

'$get_last'(S, C, end_of_file, C).
'$get_last'(S, _, C0, C) :-
    '$get_char'(S, C1),
    '$get_last'(S, C0, C1, C).

% Transfer chars within stream.
'$transfer'(S0, S) :-
    '$get_char'(S0, C),
    '$transfer'(C, S0, S), !.

'$transfer'(end_of_file, S0, S).
'$transfer'(C0, S0, S) :-
    '$write_atomic'(S, C0),
    '$get_char'(S0, C),
    '$transfer'(C, S0, S).

% '$transfer'(S0, S) :-
%     repeat,
%     '$get_char'(S0, C),
%     '$write_'(S, C),
%     !.
% 
% '$write_'(_, end_of_file).
% '$write_'(S, C) :-
%     '$write_atomic'(S, C),
%     false.
% */

/*
 * This predicate removes the first equations like `'A'=A` and permutes the
 * second equation if it's the second occurrence of the variable `A`.
 */
% FIXME: Find a better name.
seen([], Eqs, Eqs).
seen([Eq0|Eqs0], Eqs1, Eqs) :-
    seen_helper(Eq0, Eqs0, Eqs1, Eqs2),
    seen(Eqs0, Eqs2, Eqs).

seen_helper(A=V, Eqs0, Eqs1, Eqs) :-
    '$variable'(V),
    occurrences(is_eq(V), Eqs0, N0), !,
    seen_helper2(N0, V, A, Eqs0, Eqs1, Eqs), !.
seen_helper(Eq0, _Eqs0, Eqs1, [Eq0|Eqs1]).

seen_helper2(0, _, _, _, Eqs, Eqs).
seen_helper2(1, V, A, Eqs0, Eqs1, [V=A|Eqs1]) :-
    map('$term_variables', Eqs0, Vss),
    append(Vss, Vs),
    occurrences(seen_eq(=,V), Vs, N1),
    N1 == 1.
seen_helper2(_, V, A, _, Eqs1, [A=V|Eqs1]).

seen_eq(Rel, T0, T) :-
    '$tcmp'(Rel, T0, T, _, _).

is_eq(V0, _=V) :-
    '$tcmp'(=, V0, V, _, _).

occurrences(G, Ls, N) :-
    occurrences_(G, Ls, 0, N).

occurrences_(_, [], N, N).
occurrences_(G, [Eq|Eqs], N0, N) :-
    call(G, Eq), !,
    '$number_add'(1, N0, N1),
    occurrences_(G, Eqs, N1, N).
occurrences_(G, [_|Eqs], N0, N) :-
    occurrences_(G, Eqs, N0, N).

'$read_key'(Si, So, State, Last, Cs) :-
    '$tcmp'(=, Last, true, _, _), !,
    '$decision0'(So, Cs),
    '$write_atomic'(So, '.\n'),
    '$flush_stream'(So).
'$read_key'(Si, So, State, _, _) :-
    '$arg'(unify, 0, State, true), !,
    '$write_atomic'(So, '\n;\n'),
    '$flush_stream'(So).
'$read_key'(Si, So, State, Last, Cs) :-
    catch('$get_char'(Si, C), E, '$nl_throw'(So, E)),
    '$decision'(Si, So, State, C).

'$nl_throw'(So, E) :-
    nl(So),
    '$flush_stream'(So),
    throw(E).

% Print space if needed to form a valid query.
'$decision0'(So, Cs) :-
    last(Cs, C),
    '$char_type'(C, graphic_token),
    '$write_atomic'(So, ' '), !.
'$decision0'(_, _).

'$decision'(Si, So, State, a) :-
    '$arg'(set, 0, State, true), !,
    '$write_atomic'(So, '\n;\n'),
    '$flush_stream'(So).
'$decision'(Si, So, _, C) :-
    element([;,' ',n], C), !,
    '$write_atomic'(So, '\n;\n'),
    '$flush_stream'(So).
'$decision'(Si, So, _, C) :-
    element([.,end_of_file], C), !,
    '$write_atomic'(So, '\n;  ... .\n'),
    '$flush_stream'(So),
    false.
'$decision'(Si, So, State, _) :-
    catch('$get_char'(Si, C), E, '$nl_throw'(So, E)),
    '$decision'(Si, So, State, C).


'$repl_error'(S, E) :-
    '$term_variables'(E, Vs),
    '$term_cycles'(E, Ds),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Ds, [], VNs1),
    append(VNs0, VNs1, VNs),
    write_term_to_chars0(E, [variable_names(VNs)], Cs),
    '$write_atomic'(S, 'caught: '),
    '$flush_stream'(S),
    all('$write_atomic'(S), Cs), nl(S),
    '$flush_stream'(S).

'$repl'(Si, So, Se) :-
    catch('$read_execute_print'(Si, So), E, '$repl_error'(Se, E)),
    false.
'$repl'(Si, So, Se) :-
    '$repl'(Si, So, Se).


'$modules_goals_debugger'([], Ms, Ms, Gs, Gs, Ds, Ds).
'$modules_goals_debugger'(["--"|_], Ms0, Ms, Gs0, Gs, Ds0, Ds) :-
    '$modules_goals_debugger'([], Ms0, Ms, Gs0, Gs, Ds0, Ds).
'$modules_goals_debugger'(["-g",Cs0|Args], Ms0, Ms, [G|Gs0], Gs, Ds0, Ds) :-
    append(Cs0, " .", Cs),
    read_from_chars(Cs, [], G),
    '$modules_goals_debugger'(Args, Ms0, Ms, Gs0, Gs, Ds0, Ds).
'$modules_goals_debugger'(["-t",Cs0|Args], Ms0, Ms, Gs0, Gs, [D|Ds0], Ds) :-
    append(Cs0, " .", Cs),
    read_from_chars(Cs, [], D),
    '$modules_goals_debugger'(Args, Ms0, Ms, Gs0, Gs, Ds0, Ds).
'$modules_goals_debugger'([Cs|Args], [consult(A)|Ms0], Ms, Gs0, Gs, Ds0, Ds) :-
    atom_chars(A, Cs),
    '$modules_goals_debugger'(Args, Ms0, Ms, Gs0, Gs, Ds0, Ds).

'$execute_goal'(S, G) :-
    catch('$call'(G), E, '$print_error'(S, G, E)), !.
'$execute_goal'(_, _).

'$print_error'(S, G, E) :-
    '$print_terms'(S, [G+E], [], Cs),
    '$decision0'(S, Cs),
    % write_to_stream(S, [quoted(true),ops(true)], G+E),
    '$write_atomic'(S, '.\n'),
        % '$write_atomic'(S, 'The goal '''),
        % write_to_stream(S, [quoted(true),ops(true)], G),
        % '$write_atomic'(S, ''' throws '''),
        % write_to_stream(S, [quoted(true),ops(true)], E),
        % '$write_atomic'(S, '''.\n'),
    '$flush_stream'(S).

'$start' :-
    % Settings.
    _ = "The quick brown fox jumps over the lazy dog. ",
    false.
'$start' :-
    '$stream_alias'(Si, user_input),
    '$stream_alias'(So, user_output),
    '$stream_alias'(Se, user_error),
    '$args'([_|Args]),
    '$modules_goals_debugger'(Args, Goals, Goals0, Goals0, [], Debuggers, []),
    all('$execute_goal'(Se), Goals),
    append(Debuggers, ['$repl'(Si,So,Se)], [Debugger|_]), !,
    prepare_execute_cleanup(true, '$call'(Debugger), '$halt'(1)).

?- '$start'.

% If this can be printed then you are in luck.
?- '$write_atomic'(stream(2), 'system_error.\n').
