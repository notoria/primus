% Make a long chain of reference.

q(N) :-
    length(As0, N),
    reverse(As0, As),
    foldl(chain_(=), As, A0, A),
    % !,
    '$trace',
    repeat,
    A0 = A,
    false,
    A0 = A.

r(N) :-
    length(As0, N),
    reverse(As0, As),
    element(['$trace','$trace'], G_0),
    foldl(chain_(=), As, A0, A),
    call(G_0),
    false,
    A0 = A.

chain(N, A0, A) :-
    length(As0, N),
    reverse(As0, As),
    foldl(chain_(=), As, A, A0).

chain_(R_2, E, S0, S) :-
    call(R_2, S0, E),
    S = E.

chain(R_2, []).
chain(R_2, [A|As]) :-
    foldl(chain_(R_2), As, A, _).

fold(G_2, S, S).
fold(G_2, S0, S) :- call(G_2, S0, S1), fold(G_2, S1, S).
