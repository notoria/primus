:- use_module(library(clpz)).
:- use_module(library(lists), [append/2,foldl/4,length/2,maplist/2,maplist/3,same_length/2]).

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

box([], _).
box([Es|Ess], Fs) :-
    same_length(Es, Fs),
    maplist(box(Ess), Fs).

square(N, Rowss, SqrRowss) :-
    length(Lssss, N),
    Lssss = [_|_],
    box([Lssss,Lssss,Lssss,Lssss], Lssss),
    maplist(transpose, Lssss, Mssss),

    append(Lssss, Rowss),
    append(Mssss, SqrRowss).

square(N, Rows, Cols, SqrsR, SqrsC) :-
    length(Lssss, N),
    Lssss = [_|_],
    box([Lssss,Lssss,Lssss,Lssss], Lssss),

    append(Lssss, Lsss),
    maplist(append, Lsss, Rows),
    transpose(Rows, Cols),

    maplist(transpose, Lssss, Mssss),

    append(Mssss, Msss),
    maplist(append, Msss, SqrsR),

    maplist(transpose, Msss, Nsss),
    maplist(append, Nsss, SqrsC).

sudoku(N, BigRows) :-
    N2 #= N*N,

    square(N, Rowss, SqrRowss),
    maplist(append, Rowss, BigRows),
    append(BigRows, Vs),
    Vs ins 1..N2,
    transpose(BigRows, BigCols),
    maplist(all_distinct, BigRows),
    maplist(all_distinct, BigCols),
    maplist(append, SqrRowss, BigSqrRows),
    maplist(all_distinct, BigSqrRows).

    % square(N, Rows, Cols, Sqrs, _),
    % append(Rows, Vs),
    % Vs ins 1..N2,
    % maplist(all_distinct, Rows),
    % maplist(all_distinct, Cols),
    % maplist(all_distinct, Sqrs).

inequalities_sudoku(N, BigRss, BigCss, BigRows) :-
    N2 #= N*N,

    square(N, Rowss, SqrRowss),
    maplist(append, Rowss, BigRows),
    append(BigRows, Vs),
    Vs ins 1..N2,
    transpose(BigRows, BigCols),
    maplist(all_distinct, BigRows),
    maplist(all_distinct, BigCols),
    maplist(append, SqrRowss, BigSqrRows),
    maplist(all_distinct, BigSqrRows),

    maplist(transpose, SqrRowss, SqrColss),
    [[SqrRow|_]|_] = SqrRowss,
    same_length(SqrRow, [_|Rs]),

    same_length(SqrRowss, Rsss),
    maplist(same_length, SqrRowss, Rsss),
    maplist(maplist(same_length(Rs)), Rsss),
    maplist(append, Rsss, BigRss),
    maplist(maplist(inequalities), SqrRowss, Rsss),

    same_length(SqrColss, Csss),
    maplist(same_length, SqrColss, Csss),
    maplist(maplist(same_length(Rs)), Csss),
    maplist(append, Csss, BigCss),
    maplist(maplist(inequalities), SqrColss, Csss).

inequalities_sudoku(Rss, Css, Rows) :-
    N #= 3,
    N2 #= N*N,
    square(N, Rows, Cols, SqrsR, SqrsC),
    append(Rows, Vs),
    Vs ins 1..N2,
    maplist(all_distinct, Rows),
    maplist(all_distinct, Cols),
    maplist(all_distinct, SqrsR),

    maplist(relate, Rss, SqrsR),
    maplist(relate, Css, SqrsC).

inequalities(Line, Rs) :-
    foldl(chain_inequality, Rs, Line, _).

chain_inequality(R, [N0,N|Ns], [N|Ns]) :-
    relation(R),
    call(R, N0, N).

relation(#<).
relation(#>).

relate([], []).
relate([R0,R1|Rs], [N0,N1,N2|Ns]) :-
    relation(R0),
    call(R0, N0, N1),
    relation(R1),
    call(R1, N1, N2),
    relate(Rs, Ns).


% Source: https://www.metalevel.at/sudoku/sudoku.pl
problem(1, P) :- % shokyuu
        P = [[1,_,_,8,_,4,_,_,_],
             [_,2,_,_,_,_,4,5,6],
             [_,_,3,2,_,5,_,_,_],
             [_,_,_,4,_,_,8,_,5],
             [7,8,9,_,5,_,_,_,_],
             [_,_,_,_,_,6,2,_,3],
             [8,_,1,_,_,_,7,_,_],
             [_,_,_,1,2,3,_,8,_],
             [2,_,5,_,_,_,_,_,9]].

problem(2, P) :-  % shokyuu
        P = [[_,_,2,_,3,_,1,_,_],
             [_,4,_,_,_,_,_,3,_],
             [1,_,5,_,_,_,_,8,2],
             [_,_,_,2,_,_,6,5,_],
             [9,_,_,_,8,7,_,_,3],
             [_,_,_,_,4,_,_,_,_],
             [8,_,_,_,7,_,_,_,4],
             [_,9,3,1,_,_,_,6,_],
             [_,_,7,_,6,_,5,_,_]].

problem(3, P) :-
        P = [[1,_,_,_,_,_,_,_,_],
             [_,_,2,7,4,_,_,_,_],
             [_,_,_,5,_,_,_,_,4],
             [_,3,_,_,_,_,_,_,_],
             [7,5,_,_,_,_,_,_,_],
             [_,_,_,_,_,9,6,_,_],
             [_,4,_,_,_,6,_,_,_],
             [_,_,_,_,_,_,_,7,1],
             [_,_,_,_,_,1,_,3,_]].


:- use_module(library(format)).
:- use_module(library(time)).

test :-
    problem(N, Rows0),
    writeq(N), nl,
    inequalities_sudoku(3, Rss, Css, Rows0),
    inequalities_sudoku(3, Rss, Css, Rows),
    append(Rows, Vs),
    labeling([ff], Vs),
    maplist(portray_clause, [Rss,Css]),
    maplist(portray_clause, Rows), nl,
    false.
test :-
    problem(N, Rows),
    writeq(N), nl,
    time(sudoku(3, Rows)),
    maplist(portray_clause, Rows),
    false.
