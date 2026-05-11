copy_term(T0, T) :-
    copy_term_([], [T0], [T]).

copy_term_(_Visited, [], []).
copy_term_(Visited, [T0|Ts0], [T|Ts]) :-
    member(T1-T, Visited), T0 == T1, !,
    copy_term_(Visited, Ts0, Ts).
copy_term_(Visited, [T0|Ts0], [T|Ts]) :-
    var(T0), !,
    copy_term_([T0-T|Visited], Ts0, Ts).
% copy_term_(Visited, [T|Ts0], [T|Ts]) :-
%     atomic(T), !,
%     copy_term_(Visited, Ts0, Ts).
copy_term_(Visited, [T|Ts0], [T|Ts]) :-
    ground(T), !,
    copy_term_(Visited, Ts0, Ts).
% copy_term_(Visited, [T|Ts0], [T|Ts]) :-
%     compound(T), ground(T), !,
%     copy_term_(Visited, Ts0, Ts).
copy_term_(Visited, [T0|Ts0], [T|Ts]) :-
    compound(T0), !,
    T0 =.. [A|As0],
    same_length(As0, As),
    T =.. [A|As],
    append(Ts0, As0, Us0),
    append(Ts, As, Us),
    copy_term_([T0-T|Visited], Us0, Us).

phrase(V, As0, As) :- var(V), throw(error(instantiation_error, phrase/3)).
phrase((G0, G1), As0, As) :-
    phrase(G0, As0, As1),
    phrase(G1, As1, As).
phrase([], As, As).
phrase([A|As0], [A|As1], As) :-
    phrase(As0, As1, As).

/*
copy_term(T0, T) :-
    copy_term_([T0], [], T).

copy_term_([], _, T).
copy_term_([T0|Ts], Visited, T) :-
    (   var(T0) ->
        '$copy_variable'(T0, T)
    ;   atomic(T0) ->
        T = T0
    ;   compound(T0) ->
    ).
// */
