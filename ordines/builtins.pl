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
    As @\= [], !,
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
    Xs @\= [], !,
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
    Xs @\= [], !,
    throw(error(type_error(list,Cs),number_chars/2)).
number_chars(N, Cs) :-
    '$number_chars'(N, Cs).

term_variables(_, Vs) :-
    '$nonvariable'(Vs),
    '$skip_max_list'(_, _, Vs, Xs),
    '$nonvariable'(Xs),
    Xs @\= [], !,
    throw(error(type_error(list,Vs),term_variales/2)).
term_variables(T, Vs) :-
    '$term_variables'(T, Vs).

subsumes_term_(General, Specific) :-
    term_variables(Specific, SVs0),
    General = Specific,
    term_variables(SVs0, SVs1),
    SVs0 == SVs1.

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
