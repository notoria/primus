write_to_stream(Stream, Options0, Term) :-
    /*
    catch(
        list_lasts(
            [variable_names([]), quoted(true), ignore_ops(true)|Options0],
            Options
        ),
        error(E, _),
        throw(error(E, write_to_stream/3))
    ),
    maplist(in_([variable_names(VNs0), quoted(Q), ignore_ops(I)]), Options),
    % */
    reverse(
        [variable_names([]), quoted(true), ignore_ops(true)|Options0],
        Options
    ),
    member(variable_names(VNs0), Options),
    member(quoted(Q), Options),
    member(ignore_ops(I), Options), !,

    '$term_variables'(Term, Vs),
    '$term_cycles'(Term, Cs),
    extend_variable_list(fabricated, Vs, VNs0, VNs1),
    extend_variable_list(numeric, Cs, VNs1, VNs), !,
    '$write_to_stream'(Stream, VNs, Q, I, Term).
