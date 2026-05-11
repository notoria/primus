read_from_stream(Stream, Options0, Term) :-
    reverse(
        [variables(_), variable_names(_), singletons(_)|Options0],
        Options
    ),
    member(variables(Vs), Options),
    member(variable_names(VNs), Options),
    member(singletons(Ss), Options), !,

    catch(
        '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
        error(E, _),
        throw(error(E, read_from_stream/3))
    ).
