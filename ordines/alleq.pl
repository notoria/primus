alleq([]).
alleq([A|As]) :-
    subseq_eq(A, As, Bs),
    % subseq(As, Bs, Cs),
    % map(=(A), Cs),
    alleq(Bs).

subseq([], [], []).
subseq([A|As], Bs, [A|Cs]) :-
    subseq(As, Bs, Cs).
subseq([A|As], [A|Bs], Cs) :-
    subseq(As, Bs, Cs).

subseq_eq(_, [], []).
subseq_eq(Z, [Z|As], Bs) :-
    subseq_eq(Z, As, Bs).
subseq_eq(Z, [A|As], [A|Bs]) :-
    subseq_eq(Z, As, Bs).
