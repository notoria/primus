expand_term(Term, Expansion) :-
    var(Term), !,
    Expansion = Term.
expand_term(Term0, Expansion) :-
    term_expansion(Term0, Term),
    expand_term_(Term0, Term, Expansion).

expand_term_(T0, T1, T) :-
    T0 \== T1, !,
    term_expansion(T1, T2),
    expand_term_(T1, T2, T).
expand_term_(T, T, T).
