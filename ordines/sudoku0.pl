member(E, Es) :-
    element(Es, E).

member_of([L0|_], L) :-
    '$tcmp'(=, L0, L, _, _).
    % L0 == L.
member_of([_|Ls], L) :-
    member_of(Ls, L).

any(Lss, L) :-
    member(Ls, Lss),
    member(L0, Ls),
    '$tcmp'(=, L0, L, _, _).
    % L0 == L.

not(G, L) :-
    call(G, L), !,
    false.
not(_, _).

list_filter(_, [], []).
list_filter(G, [L|Ls0], Ls) :-
    call(G, L), !,
    Ls = [L|Ls1],
    list_filter(G, Ls0, Ls1).
list_filter(G, [_|Ls0], Ls) :-
    list_filter(G, Ls0, Ls).
% list_filter(G, Ls0, Ls) :-
%     list_partition(G, Ls0, Ls, _).

list_partition(_, [], [], []).
list_partition(G, [L|Ls0], Ls, Ls2) :-
    call(G, L), !,
    Ls = [L|Ls1],
    list_partition(G, Ls0, Ls1, Ls2).
list_partition(G, [L|Ls0], Ls1, [L|Ls2]) :-
    list_partition(G, Ls0, Ls1, Ls2).



group_by_key_merge_list([], []).
group_by_key_merge_list([K-V|KVs0], [K-Ls|KVs]) :-
    same_key(K, KVs0, Vs, KVs1),
    append([V|Vs], Ls0),
    '$sort'(@<, Ls0, Ls),
    group_by_key_merge_list(KVs1, KVs).

same_key(K, [K0-V|KVs0], [V|Vs], KVs) :-
    '$tcmp'(=, K0, K, _, _), !,
    % K0 == K, !,
    same_key(K, KVs0, Vs, KVs).
same_key(_, KVs, [], KVs).


list_member([], _, false).
list_member([L0|_], L, T) :-
    '$tcmp'(=, L0, L, _, _), !,
    % L0 == L, !,
    T = true.
% list_member([L|_], L, true).
list_member([_|Ls], L, T) :-
    % dif(L0, L),
    list_member(Ls, L, T).

list_vcount(Ls, N) :-
    list_vcount_(Ls, 0, N).

list_vcount_([], N, N).
list_vcount_([L|Ls], N0, N) :-
    vcounter(L, N0, N1),
    list_vcount_(Ls, N1, N).

vcounter(L, N, N) :-
    '$nonvariable'(L), !.
vcounter(_, N0, N) :-
    N is N0 + 1.

same_length2_(_, []).
same_length2_(Ms, [Ls|Lss]) :-
    same_length(Ms, Ls),
    same_length2_(Ms, Lss).

list_transpose([Ls|Lss], Tss) :-
    transpose_(Lss, Ls, Tss).

transpose_([], [L|Ls], Tss0) :-
    % transposer([L|Ls], Tss0, Tss),
    % relate(=([]), Tss).
    transposer([L|Ls], Tss0).
    % relate(make, [L|Ls], Tss0).
transpose_([Ls|Lss], [L|Ls0], Tss0) :-
    transposer([L|Ls0], Tss0, Tss),
    % relate(make, [L|Ls0], Tss0, Tss),
    transpose_(Lss, Ls, Tss).

transposer([], []).
transposer([L|Ls], [[L]|Tss]) :-
    transposer(Ls, Tss).

transposer([], [], []).
transposer([L|Ls], [[L|Ts]|Tss0], [Ts|Tss]) :-
    transposer(Ls, Tss0, Tss).

make(A, [A]).
make(A, [A|As], As).

lists_group([], []).
lists_group([Ms|Mss], Ls0) :-
    lists_group_(Ms, Ls0, Ls),
    lists_group(Mss, Ls).

lists_group_([], Ls, Ls).
lists_group_([M|Ms], [M|Ls0], Ls) :-
    lists_group_(Ms, Ls0, Ls).

different(_, []).
different(L0, [L|Ls]) :-
    \+ '$tcmp'(=, L0, L, _, _),
    % L0 \== L,
    different(L0, Ls).

% all_different([]).
% all_different([L|Ls]) :-
%     different(L, Ls),
%     all_different(Ls).

list_same1([], []).
list_same1([_|Ls], [_|Ms]) :-
    list_same1(Ls, Ms).

list_same2(Ls, Mss) :-
    list_same1(Ls, Mss),
    list_same2_(Ls, Mss).

list_same2_(_, []).
list_same2_(Ls, [Ms|Mss]) :-
    list_same1(Ls, Ms),
    list_same2_(Ls, Mss).

list_same3(Ls, Msss) :-
    list_same1(Ls, Msss),
    list_same3_(Ls, Msss).

list_same3_(_, []).
list_same3_(Ls, [Mss|Msss]) :-
    list_same2(Ls, Mss),
    list_same3_(Ls, Msss).

list_same4(Ls, Mssss) :-
    list_same1(Ls, Mssss),
    list_same4_(Ls, Mssss).

list_same4_(_, []).
list_same4_(Ls, [Msss|Mssss]) :-
    list_same3(Ls, Msss),
    list_same4_(Ls, Mssss).

box([], _).
box([Es|Ess], Fs) :-
    same_length(Es, Fs),
    all(box(Ess), Fs).

square(N, Rows, Cols, Sqrs) :-
    length(Mssss, N),
    Mssss = [_|_],
    box([Mssss,Mssss,Mssss,Mssss], Mssss),
    % list_same1(Mssss, [_|_]),
    % list_same2_(Mssss, Mssss),
    % list_same3_(Mssss, Mssss),
    % list_same4_(Mssss, Mssss),

    lists_group(Mssss, Msss),
    lists_groups(Msss, Rows),
    list_transpose(Rows, Cols),

    lists_transpose(Mssss, Nssss),
    lists_group(Nssss, Nsss),
    lists_groups(Nsss, Sqrs).

lists_transpose([], []).
lists_transpose([Msss|Mssss], [Nsss|Nssss]) :-
    list_transpose(Msss, Nsss),
    lists_transpose(Mssss, Nssss).

lists_groups([], []).
lists_groups([Mss|Msss], [Ls|Lss]) :-
    lists_group(Mss, Ls),
    lists_groups(Msss, Lss).

sudoku_clpz(N, Rows) :-
    % N2 #= N * N,
    #=(N2, N * N),
    square(N, Rows, Cols, Sqrs),
    term_variables(Rows, Vs),
    % Vs ins 1..N2,
    ins(Vs, ..(1, N2)),
    relate(all_distinct, Rows),
    relate(all_distinct, Cols),
    relate(all_distinct, Sqrs).

sudoku(N, Rows) :-
    square(N, Rows, Cols, Sqrs),
    N2 is N * N,
    solve(N2, Rows, Cols, Sqrs).

solve(N, Rows, Cols, Sqrs) :-
    pairs_(Rows, VVss0),
    pairs_(Cols, VVss1),
    pairs_(Sqrs, VVss2),
    append(VVss0, VVs0),
    append(VVss1, VVs1),
    append(VVss2, VVs2),
    append([VVs0, VVs1, VVs2], VVs3),
    % format("VVs3 ~q\n", [VVs3]),
    '$sort'(@<, VVs3, VVs4),
    % group_by_key_merge_list(VVs4, VVs5),
    group_pairs_by_key(VVs4, VVss4),
    pairs_keys_values(VVss4, Ks, Vss),
    relate(append, Vss, Vs0),
    relate('$sort'(@<), Vs0, Vs1),
    pairs_keys_values(VVs5, Ks, Vs1),
    % format("group ~q\n ~q\n", [VVs4, VVs5]),
    list_filter(ar(1, '$variable'), VVs5, VVs), !,
    solve1(N, VVs).


solve0(_, []).
solve0(N, [VV0|VVs0]) :-
    VVs1 = [VV0|VVs0],

    pairs_keys_values(VVs1, _, Vss1),
    % relate(list_vcount, Vss1, Cs),
    relate(list_ncount, Vss1, Cs),
    once(pairs_keys_values(CVVs0, Cs, VVs1)),
    '$sort'(@<, CVVs0, [_-(V-Vs)|CVVs]),

    pairs_keys_values(CVVs, _, VVs2),
    pairs_keys_values(VVs2, Ks, Vss2),
    relate('$sort'(@<), Vss2, Vss3),
    once(pairs_keys_values(VVs, Ks, Vss3)),

    between(1, N, V0),
    list_member(Vs, V0, false),
    % format("V0 ~q V ~q Vs ~q\nVVs ~q\n", [V0, V, Vs, VVs]),
    V = V0,
    % * (relate(portray_clause, Rows), nl),
    solve0(N, VVs).

list_ncount(Ls0, M) :-
    '$sort'(@<, Ls0, Ls),
    list_ncount_(Ls, 0, N0),
    list_vcount(Ls, N1),
    N2 is -N0,
    N3 is -N1,
    M = :(N2, N3).

list_ncount_([], N, N).
list_ncount_([L|Ls], N0, N) :-
    '$nonvariable'(L), !,
    N1 is N0 + 1,
    list_ncount_(Ls, N1, N).
list_ncount_([_|Ls], N0, N) :-
    list_ncount_(Ls, N0, N).

solve1(N, VVs) :-
    relate(variable(N), VVs, Vs1),
    % relate(update_variable_(Ws), Vs0, Vs1),
    relate(stat_variable, Vs1, Ms, Ns),
    once(pairs_keys_values(Ps, Ms, Ns)),
    once(pairs_keys_values(PVs0, Ps, Vs1)),
    '$sort'(@<, PVs0, PVs),
    pairs_keys_values(PVs, _, Vs),
    % show(Vs, Rows),
    solve1_(Vs).

solve1_([]).
solve1_([v(V, Dom, Ws)|Vs0]) :-
    % show(Vs0, Rows),
    member(V, Dom),
    % relate(update_variable(Vs0), Vs0, Vs1),
    % update_variables(Vs0, Vs1),
    relate(update_variable_(Ws), Vs0, Vs1),
    relate(stat_variable, Vs1, Ms, Ns),
    once(pairs_keys_values(Ps, Ms, Ns)),
    once(pairs_keys_values(PVs0, Ps, Vs1)),
    '$sort'(@<, PVs0, PVs),
    pairs_keys_values(PVs, _, Vs),
    solve1_(Vs).


variable_dif(V0, V) :-
    \+ '$tcmp'(=, V0, V, _, _).

variable(N, V-Vs0, v(V, Ns, Vs)) :-
    '$variable'(V), !,
    n(1, N, Ns0),
    list_partition('$variable', Vs0, Vs1, Ns1),
    list_filter(variable_dif(V), Vs1, Vs),
    % list_filter(\==(V), Vs1, Vs),
    list_filter(not(member_of(Ns1)), Ns0, Ns),
    % format("~q\\~q ~q\n", [Ns0, Ns1, Ns]),
    true.

n(N0, N, Ns) :-
    compare(O, N0, N),
    n_(O, N0, N, Ns).

n_(<, N0, N, [N0|Ns]) :-
    N1 is N0 + 1,
    compare(O, N1, N),
    n_(O, N1, N, Ns).
n_(=, N, N, [N]).

update_variable_(Ws, v(V, Dom0, Vs0), v(V, Dom, Vs)) :-
    member(W, Ws),
    '$tcmp'(=, V, W, _, _),
    % V == W,
    !,
    list_partition('$variable', Vs0, Vs, Ns),
    list_filter(not(member_of(Ns)), Dom0, Dom).
update_variable_(_, V, V).

update_variable(Vs0, v(V, Dom1, Vs1), v(V, Dom, Vs)) :-
    list_partition('$variable', Vs1, Vs, Ns),
    list_filter(v(Vs1), Vs0, Vs2),
    relate(arg(2), Vs2, Doms),
    list_filter(not(member_of(Ns)), Dom1, Dom2),
    list_filter(any(Doms), Dom2, Dom).
    % Dom = [_|_],
    % format("Dom ~q\n", [Dom]).

ar(N, G, L) :-
    arg(N, L, A),
    call(G, A).

wfilter(Vs, v(_, D0, Ws), Ds) :-
    list_filter(v(Ws), Vs, Vs0),
    relate(arg(2), Vs0, Ds0),
    % list_filter(not(member_of(D1), D0, D),
    relate(list_filter(member_of(D0)), Ds0, Ds).

show(Vs, Rows) :-
    relate(wfilter(Vs), Vs, Dss),
    pairs_keys_values(Ps, Vs, Dss),
    format("Rows ~q\n\n~q\n\n", [Rows, Ps]).

update_variables(Vs0, Vs) :-
    once(update_variables_([], Vs0, Vs)).

update_variables_(Vs, Vs, Vs).
update_variables_(Vs0, Vs1, Vs) :-
    \+ '$tcmp'(=, Vs0, Vs1, _, _),
    % Vs0 \== Vs1,
    relate(update_variable(Vs1), Vs1, Vs2),
    update_variables_(Vs1, Vs2, Vs).

v(Vs0, v(V, _, _)) :-
    member(V0, Vs0),
    '$tcmp'(=, V, V0, _, _).
    % V == V0.

stat_variable(v(_, Dom, Vs), M, N) :-
    length(Dom, M0),
    length(Vs, N0),
    M is M0,
    N is -N0.

vselect(<, A, _, A).
vselect(=, A, _, A).
vselect(>, _, A, A).

% Accumulative member -> seq//1.
% Accumulative select -> ?.

/*
% ss([A|As0]) --> ss(A, As0, Bs, _).
ss(As) --> ss(As, Bs, Bs).
ss([], _, _) --> [].
ss([A0|As0], Bs0, Bs) -->
    [A0-Bs0],
    {   copy_term(Bs0-Bs, Cs0-Cs1),
        unify(Bs0, Cs0, Bs, Cs1),
        Bs = As0,
        Cs1 = [A0|Cs]
    },
    ss(As0, Cs0, Cs).

unify(Bs0, Cs0, Bs, Cs) :- Bs0 == Bs, Cs0 == Cs, !.
unify([B|Bs0], [B|Cs0], Bs, Cs) :-
    unify(Bs0, Cs0, Bs, Cs).

unify_except(Zs, A, B) :-
    member(Z, Zs),
    member(C, [A, B]),
    Z == C, !.
unify_except(_, A, B) :-
    ground(A),
    ground(B), !,
    A = B.
unify_except(Zs, A, B) :-
    compound(A),
    compound(B), !,
    A =.. [F|Ts0],
    B =.. [F|Ts1],
    relate(unify_except(Zs), Ts0, Ts1).
unify_except(_, A, A).
% */

pairs_([], []).
pairs_([Ls|Lss], [Ps|Pss]) :-
    pair_(Ls, Ls, Ps),
    pairs_(Lss, Pss).

pair_(_, [], []).
pair_(Vs0, [V|Vs], [V-Vs0|VVs]) :-
    pair_(Vs0, Vs, VVs).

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

:- include("time").

print(T) :-
    writeq(T), nl.

test :-
    problem(N, P),
    writeq(N), nl,
    '$flush_stream'(user_output),
    time(sudoku(3, P)),
    all(print, P),
    '$flush_stream'(user_output),
    false.
