:- include("succ").

length(Ls, N) :-
    nonvar(N),
    \+ integer(N),
    throw(error(type_error(integer,N),length/2)).
length(Ls, N) :-
    nonvar(N),
    integer(N),
    N @< 0,
    throw(error(domain_error(not_less_than_zero,N),length/2)).
length(Ls, N) :-
    length_(Ls, 0, N).

length_(Ls, N0, N) :-
    Ls == [], !,
    N0 = N.
length_(Ls, N0, N) :-
    N0 == N, !,
    Ls = [].
length_([], N, N).
length_([_|Ls], N0, N) :-
    succ(N0, N1),
    length_(Ls, N1, N).
