/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Sequence.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

all(G_1, Es) :-
    relate(G_1, Es).

any(G_1, [E|_]) :-
    call(G_1, E).
any(G_1, [_|Es]) :-
    any(G_1, Es).

map(G_2, Es0, Es) :-
    relate(G_2, Es0, Es).

append([], []).
append([Es0|Ess], Es) :-
    append(Es0, Es1, Es),
    append(Ess, Es1).

append([], Es, Es).
append([E|Es], Bs, [E|Cs]) :-
    append(Es, Bs, Cs).

fold(G_2, S, S).
fold(G_2, S0, S) :-
    call(G_2, S0, S1),
    fold(G_2, S1, S).

foldl(_, [], S, S).
foldl(G_3, [E|Es], S0, S) :-
    call(G_3, E, S0, S1),
    foldl(G_3, Es, S1, S).

% foldr(G_3, Es, S0, S) :-
%     reverse(Es, Fs),
%     foldl(G_3, Fs, S0, S).

foldr(_, [], S, S).
foldr(G_3, [E|Es], S0, S) :-
    foldr(G_3, Es, S0, S1),
    call(G_3, E, S1, S).

chain_(R_2, E, S0, S) :-
    call(R_2, S0, E),
    S = E.

chain(R_2, []).
chain(R_2, [E|Es]) :-
    foldl(chain_(R_2), Es, E, _).

element([E|_], E).
element([_|Es], E) :-
    element(Es, E).

last([E0|Es], E) :-
    last(Es, E0, E).

last([], E, E).
last([E0|Es], _, E) :-
    last(Es, E0, E).

length(_, N) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),length/2)).
length(_, N) :-
    '$nonvariable'(N),
    integer(N),
    N @< 0, !,
    throw(error(domain_error(not_less_than_zero,N),length/2)).
length(Es, N) :-
    length_(Es, 0, N).
% length(Es, N) :-
%     '$skip_max_list'(Skip, N, Es, Xs),
%     length_(Skip, N, Es, Xs).

length_(Es, N0, N) :-
    '$nonvariable'(Es),
    Es = [], !,
    % '$tcmp'(=, Es, [], _, _), !,
    N0 = N.
length_(Es, N0, N) :-
    '$nonvariable'(N),
    N0 = N, !,
    % '$tcmp'(=, N0, N, _, _), !,
    Es = [].
length_([], N, N).
length_([_|Es], N0, N) :-
    '$number_add'(1, N0, N1),
    length_(Es, N1, N).

/*
length_(Skip, N, _Xs0, Xs) :-
    '$tcmp'(=, Xs, [], _, _), !,
    Skip = N.
length_(Skip, N, _Xs0, Xs) :-
    '$variable'(Xs), !,
    length_completion(Skip, N, Xs).
% length_(Skip, N, _Xs0, Xs) :-
%     '$variable'(N),
%     functor(Xs, '.', 2),
%     throw(error(resource_error(finite_memory),length/2)).
%     repeat, false.

length_completion(Skip, N, Xs) :-
    '$variable'(N), !,
    length_count_(Xs, Skip, N).
length_completion(Skip, N, Xs) :-
    Skip @=< N,
    length_count_(Xs, Skip, N), !.

length_count_([], N, N).
length_count_([_|Es], N0, N) :-
    '$number_add'(1, N0, N1),
    length_count_(Es, N1, N).
%*/

nth0(N, Es, E) :-
    nth0(N, Es, E, _).

nth0(N, Es0, E, Es) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),nth0/3)).
nth0(N, Es0, E, Es) :-
    '$nonvariable'(N),
    N @< 0, !,
    throw(error(domain_error(not_less_than_zero,N),nth0/3)).
nth0(N, Es0, E, Es) :-
    '$variable'(N), !,
    nth0_(E, 0, N, Es0, Es).
nth0(N, Es0, E, Es) :-
    '$skip_max_list'(N0, N, Es0, Es1),
    nth0_(E0, N0, N, Es1, Es2), !,
    E = E0,
    Es = Es2.

nth0_(E, N, N, [E|Es], Es).
nth0_(E, N0, N, [_|Es0], Es) :-
    '$number_add'(1, N0, N1),
    nth0_(E, N1, N, Es0, Es).

reverse(Es0, Es) :-
    same_length(Es0, Es),
    reverse(Es0, [], Es).

reverse([], Es, Es).
reverse([E|Es0], Es1, Es) :-
    reverse(Es0, [E|Es1], Es).

same_length([], []).
same_length([_|As], [_|Bs]) :-
    same_length(As, Bs).

select(E0, [E0|Es], Es).
select(E0, [E|Es0], [E|Es]) :-
    select(E0, Es0, Es).

subsequence([], [], []).
subsequence([A|As], Bs, [A|Cs]) :-
    subsequence(As, Bs, Cs).
subsequence([A|As], [A|Bs], Cs) :-
    subsequence(As, Bs, Cs).

sort(Es0, _) :-
    '$skip_max_list'(_, _, Es0, Es),
    '$variable'(Es),
    throw(error(instantiation_error,sort/2)).
sort(Es0, _) :-
    '$skip_max_list'(_, _, Es0, Es),
    Es \= [], !,
    throw(error(type_error(list,Es0),sort/2)).
sort(_, Es0) :-
    '$skip_max_list'(_, _, Es0, Es),
    '$nonvariable'(Es),
    Es \= [], !,
    throw(error(type_error(list,Es0),sort/2)).
sort(Es0, Es) :-
    '$terms_sorted'(@<, Es0, Es),
    chain(@<, Es).

% relate/N, N>1.
relate(_, []).
relate(G_1, [E|Es]) :-
    call(G_1, E),
    relate(G_1, Es).

relate(_, [], []).
relate(G_2, [E0|Es0], [E|Es]) :-
    call(G_2, E0, E),
    relate(G_2, Es0, Es).

relate(_, [], [], []).
relate(G_3, [E0|Es0], [E1|Es1], [E|Es]) :-
    call(G_3, E0, E1, E),
    relate(G_3, Es0, Es1, Es).
