is(_, V) :-
    var(V), !,
    throw(error(instantiation_error, (is)/2)).
is(A, A) :-
    number(A), !.
is(3.141592653589793, pi) :- !.
is(2.718281828459045, e) :- !.
is(C, A0+B0) :- !,
    is(A, A0),
    is(B, B0),
    '$add'(A, B, C).
is(C, A0-B0) :- !,
    is(A, A0),
    is(B, B0),
    '$sub'(A, B, C).
is(C, A0*B0) :- !,
    is(A, A0),
    is(B, B0),
    '$mul'(A, B, C).
is(C, A0//B0) :- !,
    is(A, A0),
    is(B, B0),
    '$div_rem_floor'(A, B, C, _).
is(C, A0/B0) :- !,
    is(A, A0),
    is(B, B0),
    '$div'(A, B, C).
is(C, A0 rem B0) :- !,
    is(A, A0),
    is(B, B0),
    '$rem'(A, B, C).
is(C, A0 mod B0) :- !,
    is(A, A0),
    is(B, B0),
    '$div_rem_floor'(A, B, _, C).
is(B, -A0) :- !,
    is(A, A0),
    '$neg'(A, B).
is(A, abs(A0)) :- !,
    is(A1, A0),
    '$sign'(A1, A2),
    '$mul'(A1, A2, A).
is(A, sign(A0)) :- !,
    is(A1, A0),
    '$sign'(A1, A).
% is(B, float_integer_part(A0)) :- !,
%     is(A, A0),
%     '$float_integer_part'(A, B).
% is(B, float_fractional_part(A0)) :- !,
%     is(A, A0),
%     '$float_fractional_part'(A, B).
is(B, float(A0)) :- !,
    is(A, A0),
    '$float'(A, B).
is(B, floor(A0)) :- !,
    is(A, A0),
    '$floor'(A, B).
is(B, truncate(A0)) :- !,
    is(A, A0),
    '$truncate'(A, B).
is(B, round(A0)) :- !,
    is(A, A0 + 0.5),
    '$floor'(A, B).
is(B, ceiling(A0)) :- !,
    is(A, A0),
    '$ceil'(A, B).
is(C, A0 ^ B0) :- !,
    is(A, A0),
    is(B, B0),
    '$powi'(A, B, C).
% Other operations.
is(C, A0 ** B0) :- !,
    is(A, A0),
    is(B, B0),
    '$powf'(A, B, C).
is(B, sin(A0)) :- !,
    is(A, A0),
    '$sin'(A, B).
is(B, cos(A0)) :- !,
    is(A, A0),
    '$cos'(A, B).
is(B, atan(A0)) :- !,
    is(A, A0),
    '$atan'(A, B).
is(B, exp(A0)) :- !,
    is(A, A0),
    '$exp'(A, B).
is(A, log(A0)) :- !,
    is(A1, A0),
    '$log2'(A1, A2),
    '$log2'(10.0, A3),
    is(A, A2/A3).
is(B, sqrt(A0)) :- !,
    is(A, A0),
    '$sqrt'(A, B).
% Bitwise operations.
is(C, A0 >> B0) :- !,
    is(A, A0),
    is(B, B0),
    '$rshift'(A, B, C).
is(C, A0 << B0) :- !,
    is(A, A0),
    is(B, B0),
    '$lshift'(A, B, C).
is(C, A0 /\ B0) :- !,
    is(A, A0),
    is(B, B0),
    '$bit_and'(A, B, C).
is(C, A0 \/ B0) :- !,
    is(A, A0),
    is(B, B0),
    '$bit_or'(A, B, C).
is(C, \A0) :- !,
    is(A, A0),
    '$bit_complement'(A, B, C).

is(_, F) :-
    '$functor'(F, A, N),
    throw(error(type_error(evaluable, A/N), (is)/2)).

validate(Context, err(E), _) :-
    throw(error(evaluation_error(E, Context))).
validate(_, A, A) :-
    number(A).

=:=(_, A) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (=:=)/2)).
=:=(A, _) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (=:=)/2)).
=:=(A0, B0) :-
    is(A, A0),
    is(B, B0),
    '$ncompare'(=, A, B).

=\=(_, A) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (=\=)/2)).
=\=(A, _) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (=\=)/2)).
=\=(A0, B0) :-
    is(A, A0),
    is(B, B0),
    '$ncompare'(=, A, B), !,
    false.
=\=(_, _).

<(_, A) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (<)/2)).
<(A, _) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (<)/2)).
<(A0, B0) :-
    is(A, A0),
    is(B, B0),
    '$ncompare'(<, A, B).

=<(_, A) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (=<)/2)).
=<(A, _) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (=<)/2)).
=<(A0, B0) :-
    is(A, A0),
    is(B, B0),
    '$ncompare'(>, A, B), !,
    false.
=<(_, _).

>(_, A) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (>)/2)).
>(A, _) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (>)/2)).
>(A0, B0) :-
    is(A, A0),
    is(B, B0),
    '$ncompare'(>, A, B).

>=(_, A) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (>=)/2)).
>=(A, _) :-
    \+ ground(A), !,
    throw(error(instantiation_error, (>=)/2)).
>=(A0, B0) :-
    is(A, A0),
    is(B, B0),
    '$ncompare'(<, A, B), !,
    false.
>=(_, _).

ncompare(<, A, B, A, B).
ncompare(=, A, B, A, B).
ncompare(>, A, B, B, A).
