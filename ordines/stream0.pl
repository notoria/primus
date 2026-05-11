write_to_stream(Stream, Options0, Term) :-
    reverse(
        [variable_names([]), quoted(true), ops(false)|Options0],
        Options
    ),
    member(variable_names(VNs0), Options),
    member(quoted(Q), Options),
    member(ops(I), Options), !,
    '$term_variables'(Term, Vs),
    '$term_cycles'(Term, Cs),
    extend_variable_list(fabricated, Vs, VNs0, VNs1),
    extend_variable_list(numeric, Cs, VNs1, VNs), !,
    catch(
        '$write_to_stream'(Stream, VNs, Q, I, Term),
        error(E, _),
        throw(error(E, write_to_stream/3))
    ).

get_single_char(S, C) :-
    nonvar(C),
    \+ atom_length(C, 1),
    throw(error(type_error(character, C), get_single_char/2)).
get_single_char(S, C) :-
    '$get_single_char'(S, C).

