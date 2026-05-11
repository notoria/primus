% https://comp.lang.prolog.narkive.com/WN2zQHyw/implementing-bagof-in-my-wam

f(a, b, c).
f(a, b, d).
f(b, c, e).
f(b, c, f).
f(c, c, g).

ignore(G0, Vs0, Vs, G) :-
    nonvar(G0),
    G0 = X ^ G1, !,
    ignore(G1, [X|Vs0], Vs, G).
ignore(G, Vs, Vs, G).

list_partition(_, [], [], []).
list_partition(G, [L|Ls0], Ls, Ls2) :-
    call(G, L), !,
    Ls = [L|Ls1],
    list_partition(G, Ls0, Ls1, Ls2).
list_partition(G, [L|Ls0], Ls1, [L|Ls2]) :-
    list_partition(G, Ls0, Ls1, Ls2).

any(Lss, L) :-
    member(Ls, Lss),
    member(L0, Ls),
    L0 == L.

in([A|_], B) :-
    A == B.
in([_|As], B) :-
    in(As, B).

% pair_key_value(K-V, K, V).
% 
% pairs_keys_values(KVs, Ks, Vs) :-
%     maplist(pair_key_value, KVs, Ks, Vs).

pairs_keys_values([], [], []).
pairs_keys_values([K-V|KVs], [K|Ks], [V|Vs]) :-
    pairs_keys_values(KVs, Ks, Vs).

group_pairs_by_key([], []).
group_pairs_by_key([K-V|KVs0], [K-[V|Vs]|KVs]) :-
    same_key(K, KVs0, Vs, KVs1),
    group_pairs_by_key(KVs1, KVs).

same_key(K, [K0-V|KVs0], [V|Vs], KVs) :-
    K == K0, !,
    same_key(K, KVs0, Vs, KVs).
same_key(_, KVs, [], KVs).

m([], A, A).
m([_|_], A, A).
m([A0|As], _, A) :-
    m(As, A0, A).

bagof(T, G0, B) :-
    term_variables(T, Vs0),
    ignore(G0, Vs0, Vs1, G),
    term_variables(G, Vs),
    list_partition(in(Vs1), Vs, _, Vs2),
    findall(Vs2-T, G, B0),
    write_to_stream(user_output, [ops(true)], B0), nl,
    member(Vs2-B, B0).
    % '$sort'(B0, B1),
    % pairs_keys_values(B0, VWs, Ts),
    % pairs_keys_values(VWs, Vs, _),
    % pairs_keys_values(Ps0, Vs, Ts),
    % group_pairs_by_key(Ps0, Ps),
    % member(Vs2-B, Ps).
