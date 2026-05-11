toc([G0_0|As], G_0) :-
    toc_(As, G0_0, G_0).

toc_([], G_0, G_0).
toc_([A|As], G0_0, G_0) :-
    G1_0 =.. [A,G0_0],
    toc_(As, G1_0, G_0).

toc(N0, D, G0, G) :-
    '$compare'(R, 0, D, _, _),
    '$number_add'(2, N0, N),
    length(As, N),
    once(append(As0, [V], As)),
    maplist(=(call), As0),
    H =.. As,
    toc_(R, D, N, H-V, G0, G).

toc_(=, _, _, _, G, G).
toc_(<, D0, N, H-V, G0, G) :-
    succ(D, D0),
    '$compare'(R, 0, D, _, _),
    % length(As, N),
    % once(append(As0, [G0], As)),
    % maplist(=(call), As0),
    % G1 =.. As,
    copy_term(H-V, G1-G0),
    toc_(R, D, N, H-V, G1, G).
