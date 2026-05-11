quoted2(Cs0, Cs) :-
    quoted_(Cs0, Cs), !.

quoted_(Cs, Cs) :-
    member(Cs, ["[]", "{}", "!", ";"]).
quoted_(Cs0, Cs) :-
    maplist('$char_chars', Cs0, Css),
    append(Css, Cs1),
    Cs0 \= Cs1,
    append(["'", Cs1, "'"], Cs).
quoted_(Cs0, Cs) :-
    Cs0 = [C|_],
    member(T, [numeric, upper]),
    char_type(C, T),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(Cs0, [".", ""]),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(Cs0, [['_'|_], [/, *|_]]),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(C, Cs0),
    char_type(C, solo),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(C, Cs0),
    member(C, ",\"%`"),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs, Cs).

quoted(true, A, A).
quoted(false, A0, A) :-
    atom_chars(A0, Cs0),
    quoted(Cs0, Cs),
    atom_chars(A, Cs).

write_to_stream(Stream, Options0, Term) :-
    catch(
        list_lasts([variable_names([]), quoted(true), ignore_ops(true)|Options0], Options),
        error(E, _),
        throw(error(E, write_to_stream/3))
    ),
    maplist(in_([variable_names(VNs0), quoted(Q), ignore_ops(I)]), Options),
    '$term_variables'(Term, Vs0),
    '$term_cycles'(Term, Cs),
    %?- X = f(X), write_to_stream(user_output, [], _=X).
    extend_variable_list(fabricated, Vs0, VNs0, VNs1),
    extend_variable_list(numeric, Cs, VNs1, VNs),
    % append(Vs0, Cs, Vs),
    % extend_variable_list(Vs, VNs0, VNs), !,
    !,
    write_to_stream([], Stream, VNs, Q, I, 1200, Term).

write_to_stream(Visited, Stream, VNs, Q, I, P, Term) :-
    var(Term), !,
    member(A=V, VNs), V == Term, !,
    '$write_atomic'(Stream, A).
write_to_stream(Visited, Stream, VNs, Q, I, P, Term) :-
    number(Term), !,
    '$write_atomic'(Stream, Term).
write_to_stream(Visited, Stream, VNs, Q, I, P, Term) :-
    atom(Term), !,
    quoted(Q, Term, A),
    '$write_atomic'(Stream, A).
write_to_stream(Visited, Stream, VNs, Q, I, P, Term) :-
    member(T0, Visited), T0 == Term, !,
    member(A=T, VNs), T == Term, !,
    '$write_atomic'(Stream, A).
write_to_stream(Visited, Stream, VNs, Q, I, P, Term) :-
    compound(Term), !,
    write_operationally(Visited, Stream, VNs, Q, I, P, Term).
    % Term =.. [A0|As],
    % write_to_stream_args([Term|Visited], Stream, VNs, Q, I, P, As).

write_operationally(Visited, Stream, VNs, Q, false, P, Term) :-
    functor(Term, A0, N),
    spec_arity(S, N),
    current_op(P0, S, A0), !,
    '$compare'(O, P0, P, _, _),
    parenthesis_open(O, Stream),
    parenthesis_close(O, Stream).
write_operationally(Visited, Stream, VNs, Q, true, P, Term) :-
    '$write_term_to_stream'(Stream, VNs, Q, false, true, Term).

parenthesis_open(<, Stream).
parenthesis_open(=, _).
parenthesis_open(>, _) :-
    '$write_atomic'(Stream, '(').

parenthesis_close(<, Stream).
parenthesis_close(=, _).
parenthesis_close(>, _) :-
    '$write_atomic'(Stream, ')').

spec_arity(xfx, 2).
spec_arity(yfx, 2).
spec_arity(xfy, 2).
spec_arity(fx, 1).
spec_arity(fy, 1).
spec_arity(yf, 1).
spec_arity(xf, 1).

current_op(P, S, O) :-
    '$current_ops'(Ops),
    member(op(P, S, O), Ops).
