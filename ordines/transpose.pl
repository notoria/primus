transpose([Ls|Lss], Tss) :-
    Ls = [_|_],
    transpose_(Ls, [Ls|Lss], Tss).

transpose_([], Lss0, []) :-
    column_(Lss0).
transpose_([_|Ls], Lss0, [Ts|Tss]) :-
    column_(Lss0, Ts, Lss),
    transpose_(Ls, Lss, Tss).

column_([]).
column_([[]|Es]) :-
    column_(Es).

column_([], [], []).
column_([[L|Ls]|Lss0], [L|Ts], [Ls|Lss]) :-
    column_(Lss0, Ts, Lss).

/*
transpose([Ls|Lss], Tss) :-
    Ls = [_|_],
    transpose_([Ls|Lss], Tss).

transpose_([], Tss) :-
    column_(Tss).
transpose_([Ls|Lss], Tss0) :-
    column_(Ls, Tss0, Tss),
    transpose_(Lss, Tss).

column_([]).
column_([[]|Es]) :-
    column_(Es).

column_([], [], []).
column_([L|Ls], [[L|Ts]|Tss0], [Ts|Tss]) :-
    column_(Ls, Tss0, Tss).
% */
