:- use_module(library(debug)).
:- use_module(library(between)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).
:- use_module(library(pairs)).
:- use_module(library(reif)).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    List
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% list_last([L0|Ls], L) :-
%     list_last_(Ls, L0, L).
% 
% list_last_([], L, L).
% list_last_([L0|Ls], _, L) :-
%     list_last_(Ls, L0, L).
% 
% list_count(G, Ls, N) :-
%     list_count_(G, Ls, 0, N).
% 
% list_count_(_, [], N, N).
% list_count_(G, [L|Ls], N0, N) :-
%     call(G, L), !,
%     N1 is N0 + 1,
%     list_count_(G, Ls, N1, N).
% list_count_(G, [_|Ls], N0, N) :-
%     list_count_(G, Ls, N0, N).

% list_fold(G, [L|Ls], A) :-
%     list_fold_(G, Ls, L, A).
% 
% list_fold_(_, [], A, A).
% list_fold_(G, [L|Ls], A0, A).
%     call(G, A0, L, A1),
%     list_fold_(G, Ls, A1, A).

% list_dedup_consecutively([]) --> [].
% list_dedup_consecutively([A0, A1|As]) --> [A0], { A0 == A1 }, !,
%     list_dedup_consecutively(As).
% list_dedup_consecutively([A0|As]) --> [A0],
%     list_dedup_consecutively(As).

list_ascending(Ls, As) :-
    \+ ground(Ls),
    permutation(Ls, As).
list_ascending(Ls, As) :-
    same_length(Ls, As),
    list_ascending_(Ls, As).

list_ascending_([], []).
list_ascending_([L0|Ls], [L|As]) :-
    select(L, [L0|Ls], Ls0),
    smallest(L, Ls0), !,
    list_ascending_(Ls0, As).

smallest(L, Ls) :-
    member(L0, Ls),
    compare(<, L0, L), !,
    false.
smallest(_, _).


list_filter(_, [], []).
list_filter(G, [L|Ls0], Ls) :-
    call(G, L), !,
    Ls = [L|Ls1],
    list_filter(G, Ls0, Ls1).
list_filter(G, [_|Ls0], Ls) :-
    list_filter(G, Ls0, Ls).

not(G, L) :-
    call(G, L), !,
    false.
not(_, _).

ar(N, G, L) :-
    arg(N, L, A),
    call(G, A).

in([L|_], M) :-
    L == M.
in([_|Ls], L) :-
    in(Ls, L).

any(Lss, L) :-
    member(Ls, Lss),
    member(L0, Ls),
    L0 == L.


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Tools
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

permutation(As, Bs) :-
    same_length(As, Bs),
    permutation_(Bs, As).

permutation_([], []).
permutation_([B|Bs], As) :-
    select(B, As, Cs),
    permutation_(Bs, Cs).


unfold(_, []) --> [].
unfold(_, [G|_]) -->
    { var(G), throw(error(instantiation_error, unfold//2)) }.
unfold(F, [G|Gs]) -->
    {   F = A/N,
        functor(G, A, N),
        G =.. [_|Gs0]
    }, !,
    unfold(F, Gs0),
    unfold(F, Gs).
unfold(F, [G|Gs]) --> [G], unfold(F, Gs).


% Must be instantiated.
without_consecutive_cut([], []).
without_consecutive_cut([!, !|Gs0], Gs) :-
    !, without_consecutive_cut([!|Gs0], Gs).
without_consecutive_cut([G|Gs0], [G|Gs]) :-
    without_consecutive_cut(Gs0, Gs).


wrap_goal(!, cut) :- !.
wrap_goal(G, goal(G)).

term_pi_args(Head, A/N, Args) :-
    functor(Head, A, N),
    Head =.. [_|Args].

term_body(Body, Goals) :-
    phrase(unfold((',')/2, [Body]), Goals0),
    without_consecutive_cut(Goals0, Goals1),
    maplist(wrap_goal, Goals1, Goals).


term_clause0((Head :- Body), A/N, rule(Head, Goals)) :- !,
    functor(Head, A, N),
    term_body(Body, Goals).
term_clause0(Head, A/N, fact(Head)) :-
    functor(Head, A, N).

terms_predicate0(Ts, predicate0(PI, Clauses)) :-
    same_length(Ts, PIs),
    same_length(Ts, Clauses),
    maplist(=(PI), PIs),
    maplist(term_clause0, Ts, PIs, Clauses).


predicate01([]) --> [].
predicate01([P|Ps]) --> predicate01_(P), predicate01(Ps).

predicate01_(rule(Head, Goals0)) --> [rule(Args, Goals)],
    {   Head =.. [_|Args],
        phrase(goals0(Goals0), Goals)
    }.
predicate01_(fact(Head)) --> [fact(Args)], { Head =.. [_|Args] }.

goals0([]) --> [].
goals0([G|Gs]) --> goals0_(G), goals0(Gs).

goals0_(cut) --> [cut].
goals0_(goal(G)) --> [goal(Args, PI)], { term_pi_args(G, PI, Args) }.

term_clause((Head :- Body), A/N, clause(rule(Args, Goals))) :- !,
    term_pi_args(Head, A/N, Args),
    term_body(Body, Goals).
term_clause(Head, A/N, clause(fact(Args))) :-
    term_pi_args(Head, A/N, Args).


% Template: term(X, Id)
% Template: (term(X, Id), Arity)
% Template: fact(term(X0, Id), Arity)
% Template: rule(term(X0, Id), Arity, [term(X, Id)|_])

% Template: predicate(A/N, [Clause|_])
% Template: clause(Ty, [Term-Vn|TVs])
% Template: fact(Args)
% Template: rule(Args, [goal(Args0, PI)|_])

% Template: goal(Args, A/N), cut(V)

% Template: term(reference(X), N)
% Template: term(structure(A/N), N)
% Template: term(constant(X), 0)


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Experimental
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */


compiler(T, _, _, _) :-
    var(T),
    throw(error(instantiation_error, compiler/2)).
compiler(Ts, PI, Is0, Is) :-
    terms_predicate0(Ts, P0),
    % format("predicate: ~q\n", [P0]),
    predicate0(PI, Cs0) = P0,
    phrase(heads(Cs0), Hs),
    phrase(predicate01(Cs0), Cs1),
    % P = predicate(PI, Cs1),
    % format("predicate: ~q\n", [P]),
    % phrase(indexing(Cs1), Js),
    phrase(clause_instr(Cs1), Iss0),
    phrase(choice_instr(Iss0), Iss1),
    phrase(seqq(Iss1), Is0),
    phrase(indexing_instr(Hs, Iss0), Iss2),
    phrase(seqq(Iss2), Is),
    * format("Is: ~q\n", [Is]).

pcompiler(Ts, PI, Is, VVss) :-
    terms_predicate0(Ts, P0),
    predicate0(PI, Cs0) = P0,
    phrase(predicate01(Cs0), Cs1),
    phrase(pclause_instr_(Cs1), Iss0),
    maplist(instr_graph_, Iss0, VVss),
    maplist(arg(1), Iss0, Iss1),
    phrase(choice_instr(Iss1), Iss2),
    phrase(seqq(Iss2), Is).

pclause_instr_([]) --> [].
pclause_instr_([C0|Cs]) -->
    {   phrase(clause_instr_(C0), [C1]), !, % The cut is recommended.
        phrase(void_instr_(C1), [C2]),
        phrase(local_instr_(C2), [C3]),
        * format("C3: ~q\n", [C3]),
        % * phrase(allocate_xregisters(C3), Is0),
        phrase(pallocate_xregisters(C3), Is)
        % phrase(nop_instr(Is0), Is)
    },
    seq(Is),
    pclause_instr_(Cs).

pallocate_xregisters(rule(Is0/_, [Is1/N|Iss])) -->
    { append(Is0, Is1, Is) },
    [Is/N], seq(Iss).
pallocate_xregisters(fact(Is/_)) -->
    [Is/0].

label_graph(_, []).
label_graph(N, [V-Vs|VVs]) :-
    between(0, N, V),
    \+ (member(V0, Vs), V0 == V),
    label_graph(N, VVs).

color_graph(VVs, Vs) :-
    term_variables(VVs, Vs),
    maplist(color_graph_, VVs).
    % pairs_keys_values(VVs, Ks, Ws),
    % maplist(maplist(clpz: (#\=), Ks), Ws).
color_graph_(K-Vs) :-
    maplist(clpz: #\=(K), Vs).


instr_graph_(Is/N, VVs) :-
    once(phrase(instr_registers(Is), Vs)),
    maplist(nonvar, Vs),
    check_instr(Is),
    graph_([], [], Is, N, [], RevVVs),
    reverse(RevVVs, VVs0),
    expand_graph(VVs0, VVs1),
    list_filter(ar(1, var), VVs1, VVs).

expand_graph(VVs0, VVs) :-
    maplist(expand_graph_, VVs0, VVss),
    append(VVss, VVs1),
    sort(VVs1, VVs2),
    group_pairs_by_key(VVs2, VVs3),
    pairs_keys_values(VVs3, Ks, Vs0),
    maplist(append, Vs0, Vs1),
    maplist(sort, Vs1, Vs),
    once(pairs_keys_values(VVs, Ks, Vs)).

expand_graph_(K-Vs, [K-Vs|KVs]) :-
    %% same_length(Vs, KVs),
    %% maplist(copy_term(_-_), KVs),
    %% pairs_keys_values(KVs, Vs, Vs0),
    %% maplist(=([K]), Vs0),
    % maplist(=..[-, [K]], Vs, KVs).
    maplist(m(K), Vs, KVs).

m(K, V, V-[K]).

extract_registers([], _) --> [].
extract_registers([I|Is], V) -->
    % {   phrase(instr_register(I), Vs0),
    %     list_filter(copy_term(x(_)), Vs0, Xs0),
    %     member(X0, Xs), V == X0, !,
    {   phrase(instr_registers([I|Is]), Vs),
        list_filter(copy_term(x(_)), Vs, Xs), % Not really needed.
        \+ (member(X, Xs), V == X)
    }, !.
extract_registers([I|Is], V) --> extract_register(I, V), extract_registers(Is, V).

extract_register(put(value(V0), _), V) --> { V == V0 }, !.
extract_register(I, _) --> instr_register(I), !.

graph_(_Visited, _As, [], _N, VVs, VVs).
graph_(Visited, As0, [I|Is], N, VVs0, VVs) :-
    term_variables(I, [V]),
    \+ (member(V0, Visited), V == V0), !,
    occupied_registers(I, x(N), As0, As),
    maplist(arg(1), As0, As1),

    phrase(extract_registers(Is, x(V)), Xs0),
    list_filter(\==(x(V)), Xs0, Xs),
    maplist(arg(1), Xs, Vs3),

    list_filter(copy_term(get(_, _)), Is, Is0),
    maplist(arg(2), Is0, As2),
    list_filter(ground, As2, As3),
    maplist(arg(1), As3, As4),
    append([Vs3, As1, As4], Vs4),
    % Vs = Vs4,
    sort(Vs4, Vs),

    graph_([V|Visited], As, Is, N, [V-Vs|VVs0], VVs).
graph_(Visited, As0, [I|Is], N, VVs0, VVs) :-
    occupied_registers(I, x(N), As0, As),
    graph_(Visited, As, Is, N, VVs0, VVs).


% Check if the instructions are well-formed.
check_instr([]).
check_instr([I|Is]) :-
    term_variables(I, Ns),
    length(Ns, N),
    N < 2,
    check_instr(Is).


/*
instr_graph_(Is, Ns, VVs) :-
    phrase(instr_registers(Is), Vs),
    maplist(nonvar, Vs),
    list_filter(copy_term(x(_)), Vs, Xs),
    maplist(arg(1), Xs, Ns),
    graph_([], Ns, [], RevVVs),
    reverse(RevVVs, VVs).

graph_(_Visited, [], VVs, VVs).
graph_(Visited, [V|Vs0], VVs0, VVs) :-
    var(V),
    \+ (member(V0, Visited), V == V0), !,
    append(Vs, [V0|Vs1], Vs0), V == V0,
    \+ (member(V1, Vs1), V == V1),
    graph_([V|Visited], Vs0, [V-Vs|VVs0], VVs).
graph_(Visited, [_|Vs], VVs0, VVs) :-
    graph_(Visited, Vs, VVs0, VVs).
% */


heads([]) --> [].
heads([C|Cs]) --> head(C), heads(Cs).

head(fact(H0)) --> { copy_term(H0, H) }, [H].
head(rule(H0, _)) --> { copy_term(H0, H) }, [H].

indexing_instr([H|_], Iss) -->
    { \+ catch(arg(1, H, _), _, false) }, !, choice_instr(Iss).
indexing_instr(Hs, Iss0) -->
    {   first_instantiated_argument_index(Hs, first(N1)),
        maplist(arg(N1), Hs, As),
        N is N1 - 1,
        once(phrase(sequence(Ss), As)),
        % $maplist(ty, Ss, Ss1),
        phrase(index_sequences(Ss), Ss0),
        phrase(indexing_sequences(Ss0), Sss),
        % $maplist(indexing_first_level(N), Sss, Iss0),
        phrase(seq_instr(Ss, Iss0), SIss),
        $phrase(indexing_first_level(N, Sss, SIss), Iss)
    }, !,
    choice_instr(Iss).
indexing_instr(_, Iss) --> choice_instr(Iss).

indexing_first_level(_, [], []) --> [].
indexing_first_level(N, [Ss|Sss], SIss0) -->
    indexing_first_level_(N, Ss, SIss0, SIss),
    indexing_first_level(N, Sss, SIss).

indexing_first_level_(_, [], [SIs|SIss], SIss) --> [SIs].
% indexing_first_level_(_, [_], [SIs|SIss], SIss) --> !, [SIs], { format("here\n", []) }.
indexing_first_level_(N, [S|Ss], [SIs|SIss], SIss) -->
    {   phrase(choice_instr(SIs), Iss),
        maplist(length, Iss, Ns0),
        phrase(accumulate(Ns0, 0), Ns),
        phrase(index(Ns), NNs),
        phrase(indexing_first_level(N, [S|Ss]), Is0),
        reverse(Is0, RevIs0),
        % phrase(index([_, _|RevIs0]), [_, _|RevIs1]),
        phrase(index([_|RevIs0]), [_|RevIs1]),
        reverse(RevIs1, Is1),
        phrase(fix_indexing(Is1, NNs), Is2),
        append([Is2|Iss], Is)
    },
    [Is].

accumulate([], _) --> [].
accumulate([N|Ns], A0) --> [A0], { A is A0 + N }, accumulate(Ns, A).

fix_indexing([], _) --> [].
fix_indexing([M-I|Is], NNs) -->
    fix_indexing_(I, M, NNs), fix_indexing(Is, NNs).

fix_indexing_(indexing(switch_on_term(N, V0, C0, L0, F0)), M, NNs) --> !,
    {   As0 = [V0, C0, L0, F0],
        maplist(fixing_indexing(M, NNs), As0, As1),
        maplist(jump_out, As1, As),
        As = [V, C, L, F]
    },
    [indexing(switch_on_term(N, V, C, L, F))].
fix_indexing_(indexing(switch_on_constant(N, Cs0)), M, NNs) --> !,
    {   pairs_keys_values(Cs0, Ks, Vs0),
        maplist(fixing_indexing(M, NNs), Vs0, Vs1),
        maplist(jump_out, Vs1, Vs),
        once(pairs_keys_values(Cs, Ks, Vs))
    },
    [indexing(switch_on_constant(N, Cs))].
fix_indexing_(indexing(switch_on_structure(N, Fs0)), M, NNs) --> !,
    {   pairs_keys_values(Fs0, Ks, Vs0),
        maplist(fixing_indexing(M, NNs), Vs0, Vs1),
        maplist(jump_out, Vs1, Vs),
        once(pairs_keys_values(Fs, Ks, Vs))
    },
    [indexing(switch_on_structure(N, Fs))].
fix_indexing_(choice(try(N0)), M, NNs) --> !,
    { fixing_indexing(M, NNs, ex1(N0), jump(N)) },
    [choice(try(N))].
fix_indexing_(choice(retry(N0)), M, NNs) --> !,
    { fixing_indexing(M, NNs, ex1(N0), jump(N)) },
    [choice(retry(N))].
fix_indexing_(choice(trust(N0)), M, NNs) --> !,
    { fixing_indexing(M, NNs, ex1(N0), jump(N)) },
    [choice(trust(N))].


jump_out(jump(N), N).
jump_out(fail, 0).

fixing_indexing(M, NNs, ex0(N0), jump(N)) :-
    member(N0-N1, NNs), !, N is M + N1.
fixing_indexing(M, NNs, ex1(N0), jump(N)) :-
    $ (member(N0-N1, NNs), !, N is M + N1 + 1).
fixing_indexing(_, _, in(N), jump(N)).
fixing_indexing(_, _, fail, fail).

indexing_first_level(N, Ss, Is) :-
    phrase(indexing_first_level(N, Ss), Is).

first_instantiated_argument_index([H|Hs], M) :-
    functor(H, _, N),
    first_instantiated_argument_index_([H|Hs], N, 1, M).

first_instantiated_argument_index_([], _, M, M).
first_instantiated_argument_index_([H|Hs], N0, M0, M) :-
    head_first(H, N0, M1),
    compare(_, M0, M1, _, M2),
    first_limit(M2, N0, N),
    first_instantiated_argument_index_(Hs, N, M2, M).

head_first(H, N, M) :-
    compare(O, 1, N),
    head_first_(O, H, N, 1, none, M).

head_first_(_, _, _, _, first(M), first(M)) :- !.
head_first_(<, H, N, M0, none, M) :-
    arg(M0, H, T),
    first(T, M0, F),
    M1 is M0 + 1,
    compare(O, M1, N),
    head_first_(O, H, N, M1, F, M).
head_first_(=, H, _, M0, none, M) :-
    arg(M0, H, T),
    first(T, M0, M).

first(T, _, none) :- var(T), !.
first(T, N, first(N)) :- nonvar(T), !.

first_limit(none, M, M).
first_limit(first(M0), M1, M) :- compare(_, M0, M1, _, M).

compare(<, A, B, A, B) :- compare(<, A, B), !.
compare(=, A, B, A, B) :- compare(=, A, B), !.
compare(>, A, B, B, A) :- compare(>, A, B), !.

argument(0, [A|_], A) :- !.
argument(N, [_|As], A) :-
    N > 0,
    N0 is N - 1,
    argument(N0, As, A).

clause_argument_pi(N, fact(As), A) :-
    argument(N, As, A).
clause_argument_pi(N, rule(As, _), A) :-
    argument(N, As, A).

ty(T, con(T)) :-
    atomic(T), !.
ty(T, Ty) :-
    functor(T, A, N),
    ty_(A, N, Ty).

ty_(., 2, list) :- !.
ty_(A, N, fn(A/N)).

sequence([]) --> [].
sequence([Ss]) --> seq(Ss0), { maplist(nonvar, Ss0), maplist(ty, Ss0, Ss) }.
sequence([[]|Sss]) --> [V], { var(V) }, !, sequence(Sss).
sequence([Ss, []|Sss]) -->
    seq(Ss0), [V],
    { var(V), maplist(nonvar, Ss0), maplist(ty, Ss0, Ss) }, !,
    sequence(Sss).

indexing_s(Cs, Ss, N, Ss2) :-
    phrase(indexing_(Cs), Ss0),
    sort(Ss0, Ss1), % Linear scan to find the one.
    once(member(N-non_variable(_), Ss1)),
    maplist(clause_argument_pi(N), Cs, As),
    once(phrase(sequence(Ss2), As)),
    phrase(index_sequences(Ss2), Ss3),
    phrase(indexing_sequences(Ss3), Ss),
    * format("Ss: ~q ~q ~q ~q\n", [Ss1, N, As, Ss]).

index_sequences([]) --> [].
index_sequences([Ss0|Sss]) -->
    [Ss],
    {   phrase(index(Ss0), Ss1),
        pairs_keys_values(Ss1, Ns, Ss2),
        pairs_keys_values(Ss, Ss2, Ns)
    }, !,
    index_sequences(Sss).

indexing_([]) --> [].
indexing_([C|Cs]) -->
    { indexing_clause(C, Nv), phrase(index(Nv), NNv) },
    seq(NNv),
    indexing_(Cs).

indexing_clause(fact(Args), Nvs) :-
    maplist(nvar, Args, Nvs).
indexing_clause(rule(Args, _), Nvs) :-
    maplist(nvar, Args, Nvs).

nvar(V, variable) :- var(V), !.
nvar(T, non_variable(A/N)) :- functor(T, A, N).

% indexing(Cs, Iss) :-
indexing_sequence(Ss, SAs/Sn) :-
    same_length(Ss, As),
    length(Ss, Sn),
    once(pairs_keys_values(SAs0, Ss, As)),
    unordered_group_pairs_by_key(SAs0, SAs).

xregister(x(_)).
yregister(y(_)).

con_(con(_)).
fn_(fn(_)).
list_(list).

pair_key(G, K-_) :-
    call(G, K).

fn(T0, T) :-
    functor(T0, A, N),
    functor(T, A, N).

level([]) --> [].
level([K-[N|Ns]|KNs]) --> level_(K, N, Ns), level(KNs).

level_(K, N, []) --> [K-second(N)].
level_(K, N0, [N|Ns]) -->
    { phrase(level_choice_(N, Ns), Is) }, [K-third([choice(try(N0))|Is])].

level_choice([N0, N|Ns]) --> [choice(try(N0))], level_choice_(N, Ns).

level_choice_(N, []) --> [choice(trust(N))].
level_choice_(N0, [N|Ns]) --> [choice(retry(N0))], level_choice_(N, Ns).

indexing_sequences([]) --> [].
indexing_sequences([Ss|Sss]) -->
    indexing_sequence(Ss), indexing_sequences(Sss).

indexing_sequence(Ss0) --> [Ss],
    {   list_ascending(Ss0, Ss1),
        group_pairs_by_key(Ss1, Ss2),
        phrase(level(Ss2), Ss)
    }.

indexing_first_level(N, Ss) -->
    [indexing(switch_on_term(N, ex0(0), C, L, F))],
    indexing_second_level(N, Ss, C, L, F).

indexing_second_level(N, Ss, C, L, F) -->
    {   list_filter(pair_key(con_), Ss, Cs0),
        list_filter(pair_key(list_), Ss, Ls0),
        list_filter(pair_key(fn_), Ss, Fs0),
        phrase(indexing_terms(Cs0, Cs, C, 1, A0), Is0),
        phrase(indexing_terms(Ls0, _, L, A0, A1), Is1),
        phrase(indexing_terms(Fs0, Fs, F, A1, _), Is2),

        phrase(indexing_constants(N, Cs), Is, Js),
        phrase(seq(Is0), Js, Js0),
        % phrase(indexing_list(Ls), Js0, Js1),
        phrase(seq(Is1), Js0, Js1),
        phrase(indexing_structures(N, Fs), Js1, Js2),
        phrase(seq(Is2), Js2)
    },
    seq(Is).
    % indexing_constants(Cs),
    % seq(Is0),
    % % indexing_list(Ls),
    % seq(Is1),
    % indexing_structures(Cs),
    % seq(Is2).

    % indexing_constants(Cs, C, Ns),
    % indexing_lists(Ls, L, Ns),
    % indexing_structures(Fs, F, Ns),
    % indexing_third_level(Iss).


indexing_terms([], [], fail, S, S) --> [].
indexing_terms([T|Ts0], Ts, A, S0, S) --> indexing_terms(Ts0, T, Ts, A, S0, S).

indexing_terms([], _-second(A), [], ex1(A), S, S) --> [].
% indexing_terms([], list-third(_), [], ex0(0), S, S) --> [].
indexing_terms([], K-third(Is), Ts, in(S0), S0, S) -->
% indexing_terms([], K-third(Is), [K-ex1(0)], in(S0), S0, S) -->
%     { S is S0 + 1 }.
    % { length(Is, N), S is S0 + N },
    {   phrase(third_instr([K-third(Is)], Iss, 1, _), Ts),
        S is S0 + 1
    },
    indexing_third_level(Iss).
indexing_terms([T1|Ts0], T0, Ts, in(S0), S0, S) -->
    {   Ts1 = [T0, T1|Ts0],
        % third_instr(Ts1, Ts, N, Iss),
        phrase(third_instr(Ts1, Iss, 1, _), Ts),
        S is S0 + 1
    },
    indexing_third_level(Iss).

indexing_constants(_, []) --> [].
indexing_constants(N, [C|Cs]) --> [indexing(switch_on_constant(N, [C|Cs]))].

indexing_structures(_, []) --> [].
indexing_structures(N, [F|Fs]) --> [indexing(switch_on_structure(N, [F|Fs]))].

indexing_third_level([]) --> [].
indexing_third_level([As|Ass]) --> seq(As), indexing_third_level(Ass).


third_instr([], [], N, N) --> [].
third_instr([T0|Ts0], Iss0, N0, N) -->
    third_instr_(T0, Iss0, Iss1, N0, N1),
    third_instr(Ts0, Iss1, N1, N).

third_instr_(list-second(A), Iss, Iss, N, N) --> !,
    [list-ex1(A)].
third_instr_(list-third(Is), [Is|Iss], Iss, N0, N) --> !,
    { length(Is, In), N is N0 + In }, [list-in(N0)].
third_instr_(K0-second(A), Iss, Iss, N, N) --> !,
    { K0 =.. [_, K] }, [K-ex1(A)].
third_instr_(K0-third(Is), [Is|Iss], Iss, N0, N) --> !,
    { K0 =.. [_, K], length(Is, In), N is N0 + In }, [K-in(N0)].

third_instr(Ts0, Ts, N, Iss) :-
    Ts1 = [_-third(_)|_],
    append(Ts2, Ts1, Ts0), !,
    % list_filter(copy_term(_-third(_)), Ts0, Ts),
    maplist(third_choice, Ts1, Iss),
    maplist(length, Iss, Ns),
    next_third(Ts1, 0, Ns, Ts3),
    list_sum(Ns, N),
    append(Ts2, Ts3, Ts).
third_instr(Ts, Ts, 0, []).

next_third([], []).
next_third([K-third(_)|KVs0], N0, [N|Ns], [K-in(N0)|KVs]) :-
    N1 is N0 + N,
    next_third(KVs0, N1, Ns, KVs).

third_choice(_-third(Is), Is).

seq_instr([], []) --> [].
seq_instr([Ss|Sss], Iss0) -->
    seq_instr_(Ss, Iss0, Iss), seq_instr(Sss, Iss).

seq_instr_([], [Is|Iss], Iss) --> [Is].
seq_instr_([S|Ss], Iss0, Iss) --> [Iss1],
    {   same_length([S|Ss], Iss1),
        append(Iss1, Iss, Iss0)
    }.


unordered_group_pairs_by_key([], []).
unordered_group_pairs_by_key([K-V|KVs0], [K-[V|Vs]|KVs]) :-
    same_key(K, KVs0, Vs, KVs1),
    unordered_group_pairs_by_key(KVs1, KVs).

same_key(K, KVs0, [V|Vs], KVs) :-
    select(K0-V, KVs0, KVs1), K0 == K, !,
    same_key(K, KVs1, Vs, KVs).
same_key(_, _, KVs, [], KVs).


choice_instr([]) --> [].
choice_instr([Is|Iss]) --> choice_instr(Is, Iss).

choice_instr(Is, []) --> [Is].
choice_instr(Is0, [Is1|Iss]) -->
    [[choice(try_me_else(N))|Is0]],
    { length(Is0, N0), N is N0 + 1 },
    choice_instr_(Is1, Iss).

choice_instr_(Is, []) --> [[choice(trust_me)|Is]].
choice_instr_(Is0, [Is1|Iss]) -->
    [[choice(retry_me_else(N))|Is0]],
    { length(Is0, N0), N is N0 + 1 },
    choice_instr_(Is1, Iss).


permanent_([], []).
permanent_([Vs0|Vss0], [Vs|Vss]) :-
    list_filter(any(Vss0), Vs0, Vs),
    permanent_(Vss0, Vss).

set_registers(fact(Is/_)) :-
    term_variables(Is, Vs),
    maplist(copy_term(x(_)), Vs).
set_registers(rule(Is0/_, [Is1/_|Iss])) :-
    length(Iss, 0), !,
    term_variables([Is0, Is1], Vs),
    maplist(copy_term(x(_)), Vs).
set_registers(rule(Is0/_, [Is1/_|Iss])) :-
    append(Is0, Is1, Is),
    maplist(term_variables, [Is/_|Iss], Vss),
    reverse(Vss, RevVss),
    maplist(reverse, RevVss, Wss),
    permanent_(Wss, Yss),
    append(Yss, Ys0),
    term_variables(Ys0, Ys),
    % ys_index_(Ys, 0, N),
    ys_index(Ys, N),
    % (member(control(allocate(N)), Is1), ! ; true),
    member(control(allocate(N)), Is0), !,
    term_variables(Wss, Xs),
    maplist(copy_term(x(_)), Xs).

instr_registers([]) --> [].
instr_registers([I|Is]) --> instr_register(I), instr_registers(Is).

instr_register(V) --> [V],
    { var(V), throw(error(instantiation_error, instr_register//1)) }.
instr_register(put(variable(V), A)) --> [V, A].
instr_register(put(value(V), A)) --> [V, A].
instr_register(put(unsafe_value(V), A)) --> [V, A].
instr_register(put(structure(_), A)) --> [A].
instr_register(put(list, A)) --> [A].
instr_register(put(constant(_), A)) --> [A].

instr_register(set(variable(V))) --> [V].
instr_register(set(value(V))) --> [V].
instr_register(set(void(_))) --> [].
instr_register(set(local_value(V))) --> [V].
instr_register(set(constant(_))) --> [].

instr_register(get(variable(V), A)) --> [A, V]. % Permute?
instr_register(get(value(V), A)) --> [A, V]. % Permute?
instr_register(get(structure(_), A)) --> [A].
instr_register(get(list, A)) --> [A].
instr_register(get(constant(_), A)) --> [A].

instr_register(unify(variable(V))) --> [V].
instr_register(unify(value(V))) --> [V].
instr_register(unify(void(_))) --> [].
instr_register(unify(local_value(V))) --> [V].
instr_register(unify(constant(_))) --> [].

instr_register(control(_)) --> [].
instr_register(choice(_)) --> [].

% instr_register(indexing(_)) --> [].

instr_register(cut(block)) --> [].
instr_register(cut(neck)) --> [].
instr_register(cut(get_level(V))) --> [V].
instr_register(cut(set_level(V))) --> [V].
instr_register(cut(cut(V))) --> [V].
% instr_register(I) --> { format("bad ~q\n", [I]) }.


% FIXME: `q(_) :- p(f(X), h(Y, f(a)), Y)`
void_instr_(rule(Is0/N0, [Is1/N1|Iss0])) -->
% void_instr_(rule([I0|Is0]/N0, [[I1|Is1]/N1|Iss0])) -->
    % {   append([I0|Is0], [I1|Is1], Is),
    %     phrase(instr_registers(Is), Vs),
    %     phrase(void_instr(Is0, I0, Vs), Is2),
    %     phrase(void_instr(Is1, I1, Vs), Is3),
    %     maplist(void_instr_, Iss0, Iss)
    %     maplist(void_instr_, [Is0/N0|Iss0], [Is/N0|Iss])
    % },
    {   append(Is0, Is1, Is2),
        once(phrase(instr_registers(Is2), Vs)),
        maplist(void_instr2_(Vs), [Is0/N0, Is1/N1], [Is3/N0, Is4/N1]),
        maplist(void_instr_, Iss0, Iss)
    },
    % [rule(Is2/N0, [Is3/N1|Iss])].
    [rule(Is3/N0, [Is4/N1|Iss])].
void_instr_(fact(Is0/N)) -->
    % {   phrase(instr_registers([I|Is0]), Vs),
    %     phrase(void_instr(Is0, I, Vs), Is)
    % },
    { void_instr_(Is0/N, Is/N) },
    [fact(Is/N)].

void_instr_([]/N, []/N).
void_instr_([I|Is0]/N, Is/N) :-
    phrase(instr_registers([I|Is0]), Vs),
    phrase(void_instr(Is0, I, Vs), Is).

void_instr2_(_, []/N, []/N).
void_instr2_(Vs, [I|Is0]/N, Is/N) :-
    % phrase(instr_registers([I|Is0]), Vs),
    phrase(void_instr(Is0, I, Vs), Is).

void_instr([], put(variable(V), A), Vs) -->
    { V = x(_), list_filter(in([V]), Vs, [_]) }, !,
    [put(variable(A), A)].
void_instr([], get(variable(V), _), Vs) -->
    { V = x(_), list_filter(in([V]), Vs, [_]) }, !.
void_instr([], set(variable(V)), Vs) -->
    {   V = x(_),
        list_filter(in([V]), Vs, [_])
    }, !,
    [set(void(1))].
void_instr([], unify(variable(V)), Vs) -->
    {   V = x(_),
        list_filter(in([V]), Vs, [_])
    }, !,
    [unify(void(1))].
void_instr([], I, _) --> [I].
% Must not remove like `get`
void_instr([I|Is], put(variable(V), A), Vs) -->
    { V = x(_), list_filter(in([V]), Vs, [_]) }, !,
    [put(variable(A), A)],
    void_instr(Is, I, Vs).
void_instr([I|Is], get(variable(V), _), Vs) -->
    { V = x(_), list_filter(in([V]), Vs, [_]) }, !,
    void_instr(Is, I, Vs).
void_instr([I|Is], set(variable(V)), Vs) -->
    {   V = x(_),
        list_filter(in([V]), Vs, [_])
    }, !,
    void_instr([I|Is], set(void(1)), Vs).
void_instr([I|Is], set(void(N0)), Vs) -->
    {   set(variable(V)) = I,
        V = x(_),
        list_filter(in([V]), Vs, [_]),
        N is N0 + 1
    }, !,
    void_instr(Is, set(void(N)), Vs).
void_instr([I|Is], unify(variable(V)), Vs) -->
    {   V = x(_),
        list_filter(in([V]), Vs, [_])
    }, !,
    void_instr([I|Is], unify(void(1)), Vs).
void_instr([I|Is], unify(void(N0)), Vs) -->
    {   unify(variable(V)) = I,
        V = x(_),
        list_filter(in([V]), Vs, [_]),
        N is N0 + 1
    }, !,
    void_instr(Is, unify(void(N)), Vs).
void_instr([I|Is], I0, Vs) --> [I0], void_instr(Is, I, Vs).

local_key(A/N, F-_) :-
    nonvar(F),
    functor(F, A, N).

local_instr_(rule(Is0/N, [Is1/N1|Iss0])) -->
    {   phrase(local_instr(Is0, false, [], Vs), Is),
        phrase(local_instr(Iss0, Is1/N1, Vs), Iss)
    },
    [rule(Is/N, Iss)].
local_instr_(fact(Is0/N)) -->
    { phrase(local_instr([], Is0/N, []), [Is/N]) },
    [fact(Is/N)].

local_instr([], Is0/N, Vs) -->
    { phrase(local_instr(Is0, true, Vs, _), Is) },
    [Is/N].
local_instr([IsN|Iss], Is0/N, Vs0) -->
    {   phrase(local_instr(Is0, false, Vs0, Vs1), Is),
        % list_filter(local_key(y/1), Vs1, Vs)
        list_filter(ground, Vs1, Vs) % Permanent variable must be ground.
    },
    [Is/N],
    local_instr(Iss, IsN, Vs).

local_instr([], _, Vs, Vs) --> [].
local_instr([put(variable(V), A)|Is], Last, Vs0, Vs) -->
    { \+ (member(V0-_, Vs0), V == V0) }, !,
    [put(variable(V), A)],
    local_instr(Is, Last, [V-heap|Vs0], Vs).
local_instr([put(variable(y(N)), A)|Is], true, Vs0, Vs) -->
    { select(y(N0)-stack, Vs0, Vs1), N == N0 }, !,
    [put(unsafe_value(y(N)), A)],
    local_instr(Is, true, [y(N)-heap|Vs1], Vs).
local_instr([put(variable(V), A)|Is], Last, Vs0, Vs) -->
    [put(value(V), A)], !,
    local_instr(Is, Last, Vs0, Vs).
local_instr([put(V, A)|Is], Last, Vs0, Vs) -->
    [put(V, A)], !,
    local_instr(Is, Last, [A-heap|Vs0], Vs).
local_instr([get(variable(V), A)|Is], Last, Vs0, Vs) -->
    { \+ (member(V0-_, Vs0), V == V0) }, !,
    [get(variable(V), A)],
    local_instr(Is, Last, [V-stack|Vs0], Vs).
local_instr([get(variable(V), A)|Is], Last, Vs0, Vs) -->
    [get(value(V), A)], !,
    local_instr(Is, Last, Vs0, Vs).
local_instr([get(V, A)|Is], Last, Vs0, Vs) -->
    [get(V, A)], !,
    local_instr(Is, Last, [A-heap|Vs0], Vs).
local_instr([set(variable(V))|Is], Last, Vs0, Vs) -->
    { \+ (member(V0-_, Vs0), V == V0) }, !,
    [set(variable(V))],
    local_instr(Is, Last, [V-heap|Vs0], Vs).
local_instr([set(variable(V))|Is], Last, Vs0, Vs) -->
    { select(V0-stack, Vs0, Vs1), V0 == V }, !,
    [set(local_value(V))],
    local_instr(Is, Last, [V-heap|Vs1], Vs).
local_instr([set(variable(V))|Is], Last, Vs0, Vs) -->
    [set(value(V))], !,
    local_instr(Is, Last, Vs0, Vs).
local_instr([set(value(V))|Is], Last, Vs0, Vs) -->
    [set(value(V))], !,
    local_instr(Is, Last, Vs0, Vs).
local_instr([unify(variable(V))|Is], Last, Vs0, Vs) -->
    { \+ (member(V0-_, Vs0), V == V0) }, !,
    [unify(variable(V))],
    local_instr(Is, Last, [V-heap|Vs0], Vs).
local_instr([unify(variable(V))|Is], Last, Vs0, Vs) -->
    { select(V0-stack, Vs0, Vs1), V0 == V }, !,
    [unify(local_value(V))],
    local_instr(Is, Last, [V-heap|Vs1], Vs).
local_instr([unify(variable(V))|Is], Last, Vs0, Vs) -->
    [unify(value(V))], !,
    local_instr(Is, Last, Vs0, Vs).
local_instr([I|Is], Last, Vs0, Vs) --> [I], local_instr(Is, Last, Vs0, Vs).

allocate_xregisters(rule(Is0/N0, [Is1/N1|Iss])) -->
    {   append(Is0, Is1, Is),
        N is max(N0, N1) % Not nice.
    },
    allocate_xregisters_([Is/N|Iss]).
allocate_xregisters(fact(Is/N)) -->
    allocate_xregisters_([Is/N]).

allocate_xregisters_([]) --> [].
allocate_xregisters_([Is/N|Iss]) -->
    {   % term_variables(Is, Vs), length(Vs, Vn), Vn1 is Vn + 1,
        % list_max([N, Vn1], M),
        between(1, 31, M),
        copy_term(Is, Is0),
        phrase(allocate_xregisters(Is0, M, N, []), _), !,
        * format("Color: ~q\n", [M])
    },
    allocate_xregisters(Is, M, N, []),
    allocate_xregisters_(Iss).

allocate_xregisters([], _, _, _) --> [].
allocate_xregisters([I|Is], M, N, Xs0) -->
    [I],
    {   % phrase(instr_register(I), Vs),
        % list_filter(copy_term(x(_)), Vs, _),
        term_variables(I, [N0])
    }, !,
    { occupied_registers(I, x(N), Xs0, Xs) },
    {   between(0, M, M0),
        % Can not use already placed argument registers.
        \+ member(x(M0), Xs0),
        % Will read from A thus can not write to it.
        \+ (
            member(get(_, A), Is), A == x(M0)
        ),
        % Will read from V thus can not write to it.
        \+ (
            member(I0, [put(value(V), _), get(value(V), _)]),
            member(I0, Is), V == x(M0)
        ),
        % Will read from it thus can not write to it.
        \+ (
            member(K, [value(V), local_value(V)]),
            member(I0, [set(K), unify(K)]),
            member(I0, Is), V == x(M0)
        ),
        % Can not write to A since it will be overwritten.
        \+ (
            append(_, [put(K, A)|Is0], Is), A == x(M0),
            K \== value(x(N0)),
            term_variables(Is0, Ns),
            member(N1, Ns), N1 == N0
        ),
        N0 = M0
    },
    allocate_xregisters(Is, M, N, Xs).
allocate_xregisters([I|Is], M, N, Xs0) -->
    [I],
    { occupied_registers(I, x(N), Xs0, Xs) },
    allocate_xregisters(Is, M, N, Xs).

occupied_registers(put(_, X0), X, Xs0, Xs) :-
    ground(X0),
    compare(<, X0, X), !,
    Xs = [X0|Xs0].
occupied_registers(_, _, Xs, Xs).

nop_instr([]) --> [].
nop_instr([I|Is]) -->
    { member(I, [get(variable(V), A), put(value(V), A)]), V == A }, !,
    nop_instr(Is).
nop_instr([I|Is]) --> [I], nop_instr(Is).

ys_index(Ys, N) :-
    ys_index_(Ys, 0, N).

ys_index_([], N, N).
ys_index_([y(N0)|Ys], N0, N) :-
    N1 is N0 + 1,
    ys_index_(Ys, N1, N).

% ?- phrase(
%         clause_instr_(
%             rule(
%                 [f(A), A],
%                 [cut, goal([g(A), B, C], r/3), goal([g(C), B, B], r/3)]
%             )
%         ),
%         [rule(Is0/_, [Is1/_|Iss])]
%     ),
%     append(Is0, Is1, Is),
%     maplist(term_variables, [Is/_|Iss], Vss),
%     reverse(Vss, RevVss),
%     maplist(reverse, RevVss, Wss),
%     permanent_(Wss, Yss),
%     append(Yss, Ys).

index(As) --> index(0, As).

index(_, []) --> [].
index(N0, [A|As]) --> [N0-A], { N is N0 + 1 }, index(N, As).

clause_instr([]) --> [].
clause_instr([C0|Cs]) -->
    {   findall(
            N-Is,
            (   phrase(clause_instr_(C0), [C1]), !, % The cut is recommended.
                phrase(void_instr_(C1), [C2]),
                phrase(local_instr_(C2), [C3]),
                format("C3: ~q\n", [C3]),
                phrase(allocate_xregisters(C3), Is0),
                * format("Is0: ~q\n", [Is0]),
                phrase(nop_instr(Is0), Is),
                length(Is, N)
            ),
            NIs0
        ),
        sort(NIs0, NIs),
        * length(NIs0, N0),
        * length(NIs, N1),
        * format("~q ~q\n", [N0, N1]),
        [_-Is|_] = NIs,
        * findall(_, member(N-Is0, NIs), maplist(portray_clause, Is0), _)
    },
    [Is],
    clause_instr(Cs).

clause_instr_(rule(Args, [Goal|Goals])) -->
    {   length(Args, N),
        terms_variables(Args, TVs0, [], Visited),
        phrase(index(TVs0), NTVs0),
        permutation(NTVs0, NTVs),
        * format("NTVs: ~q\n", [NTVs]),
        * phrase(get_arg_instr(NTVs, Ts), Is0, Is),
        * format("TVs: ~q\n", [Ts]),
        * phrase(get_instr(Ts), Is),
        * format("Is: ~q\n", [Is0]),
        phrase(get_arg_instr(NTVs, TVs), Is0, Is),
        phrase(get_instr(TVs), Is),
        phrase(goals_instr0(Goal, Goals, _Cut, Visited), Iss), !,
        fix_clause(rule(Is0/N, Iss), C),
        set_registers(C)
    },
    [C].

clause_instr_(fact(Args)) -->
    {   length(Args, N),
        terms_variables(Args, TVs0),
        phrase(index(TVs0), NTVs0),
        permutation(NTVs0, NTVs), !,
        * format("NTVs: ~q\n", [NTVs]),
        * phrase(get_arg_instr(NTVs, Ts), Is0, Is),
        * format("TVs: ~q\n", [Ts]),
        * phrase(get_instr(Ts), Is),
        * format("Is: ~q\n", [Is0]),
        phrase(get_arg_instr(NTVs, TVs), Is0, Is),
        phrase(get_instr(TVs), Is, [control(proceed)]),
        C = fact(Is0/N),
        set_registers(C)
    },
    [C].

fix_clause(
    rule(Is0/N0, [[cut(neck)]/_, [control(allocate(M))|Is1]/_, Is2/N|Iss]),
    rule([control(allocate(M))|Is0]/N0, [Is/N|Iss])
) :- !,
    append([cut(neck)|Is1], Is2, Is).
fix_clause(
    rule(Is0/N, [[cut(neck)]/_, [control(proceed)]/_]),
    fact(Is/N)
) :- !,
    append(Is0, [cut(neck), control(proceed)], Is).
fix_clause(
    rule(IsN, [[cut(neck)]/_, Is/N|Iss]),
    rule(IsN, [[cut(neck)|Is]/N|Iss])
).
fix_clause(
    rule(Is0/N0, [[control(allocate(M))|Is1]/_, Is2/N|Iss]),
    rule([control(allocate(M))|Is0]/N0, [Is/N|Iss])
) :- !,
    append(Is1, Is2, Is).
fix_clause(A, A).

goals_instr0(cut, Goals, Cut, Visited) -->
    [[cut(neck)]/_],
    goals_instr1(Goals, Cut, Visited).
goals_instr0(goal(As, PI), Goals, Cut, Visited) -->
    goals_instr1([goal(As, PI)|Goals], Cut, Visited).

goals_instr1([], _Cut, _Visited) -->
    [[control(proceed)]/_].
goals_instr1([Goal|Goals], Cut, Visited) -->
    { member(cut, Goals) }, !,
    [[control(allocate(_)), cut(get_level(Cut))]/_],
    goals_instr(Goal, Goals, [control(deallocate)], Cut, Visited).
goals_instr1([Goal|Goals], Cut, Visited) -->
    { Goals = [_|_] }, !,
    [[control(allocate(_))]/_],
    goals_instr(Goal, Goals, [control(deallocate)], Cut, Visited).
goals_instr1([Goal|Goals], Cut, Visited) -->
    goals_instr(Goal, Goals, [], Cut, Visited).

goals_instr(Goal, [], Deallocate, Cut, Visited) -->
    goal_instr(Goal, true, Deallocate, Cut, Visited, _).
goals_instr(Goal0, [Goal1|Goals], Deallocate, Cut, Visited0) -->
    goal_instr(Goal0, false, [], Cut, Visited0, Visited),
    goals_instr(Goal1, Goals, Deallocate, Cut, Visited).


goal_instr(cut, true, _Deallocate, V, Visited, Visited) --> !,
    [[cut(cut(V)), control(deallocate), control(proceed)]/_].
goal_instr(cut, false, _Deallocate, V, Visited, Visited) --> !,
    [[cut(cut(V))]/_].
goal_instr(goal(Args, PI), true, Deallocate, _, Visited0, Visited) --> !,
    {   _/N = PI,
        terms_variables(Args, TVs0, Visited0, Visited),
        phrase(index(TVs0), NTVs0),
        permutation(NTVs0, NTVs),
        phrase(put_arg_instr(NTVs), Is0, Is),
        phrase(seq(Deallocate), Is, [control(execute(PI))])
    },
    % put_arg_instr(NTVs),
    % seq(Deallocate),
    % [control(execute(PI))].
    [Is0/N].
goal_instr(goal(Args, PI), false, _Deallocate, _, Visited0, Visited) --> !,
    {   _/N = PI,
        terms_variables(Args, TVs0, Visited0, Visited),
        phrase(index(TVs0), NTVs0),
        permutation(NTVs0, NTVs),
        phrase(put_arg_instr(NTVs), Is, [control(call(PI))])
    },
    % put_arg_instr(NTVs),
    % [control(call(PI))].
    [Is/N].

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Code generator
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

str_walk([]) --> [].
str_walk([T|Ts]) --> { var(T) }, !, str_walk(Ts).
str_walk([T|Ts]) --> { atomic(T) }, !, str_walk(Ts).
str_walk([T|Ts]) --> { compound(T), term_pi_args(T, PI, As) }, !,
    str_walk(As),
    [PI],
    seq(As),
    str_walk(Ts).

pre_order_walk([]) --> [].
pre_order_walk([T|Ts]) --> [T], { var(T) }, !, pre_order_walk(Ts).
pre_order_walk([T|Ts]) --> [T], { atomic(T) }, !, pre_order_walk(Ts).
pre_order_walk([T|Ts]) --> [T], { compound(T), T =.. [_|As] }, !,
    pre_order_walk(As),
    pre_order_walk(Ts).

% post_order_walk([]) --> [].
% post_order_walk([T|Ts]) --> [T], { var(T) }, !, post_order_walk(Ts).
% post_order_walk([T|Ts]) --> [T], { atomic(T) }, !, post_order_walk(Ts).
% post_order_walk([T|Ts]) --> { compound(T), T =.. [_|As] }, !,
%     post_order_walk(As),
%     [T],
%     post_order_walk(Ts).

breadth_walk([]) --> [].
breadth_walk([T|Ts]) --> [T], { var(T) }, !, breadth_walk(Ts).
breadth_walk([T|Ts]) --> [T], { atomic(T) }, !, breadth_walk(Ts).
breadth_walk([T|Ts]) --> [T], { compound(T), T =.. [_|As] }, !,
    breadth_walk(Ts),
    breadth_walk(As).

terms_variables(Ts, TVs) :-
    terms_variables(Ts, TVs, [], _).

terms_variables(Ts, TVs, Visited0, Visited) :-
    maplist(term_, Ts, TVs),
    unify_variables(TVs, Visited0, Visited).

term_variable(T, TV) :-
    term_(T, TV),
    unify_variables([TV], [], _).

unify_variables([], Visited, Visited).
unify_variables([term(T, V)|Ts], Visited0, Visited) :-
    var(T),
    member(term(T0, V), Visited0), T == T0, !,
    unify_variables(Ts, Visited0, Visited).
unify_variables([term(T, V)|Ts], Visited0, Visited) :-
    var(T), !,
    phrase((Visited0, [term(T, V)]), Visited1),
    % append(Visited0, [term(T, V)], Visited1),
    unify_variables(Ts, Visited1, Visited).
unify_variables([term(T, _)|Ts], Visited0, Visited) :-
    atomic(T), !,
    unify_variables(Ts, Visited0, Visited).
unify_variables([term(T, _)|Ts0], Visited0, Visited) :-
    compound(T), !,
    T =.. [_|Ts1],
    append(Ts0, Ts1, Ts),
    unify_variables(Ts, Visited0, Visited).
    % unify_variables(Ts0, Visited0, Visited1),
    % unify_variables(Ts1, Visited1, Visited).

term_(T, term(T, _)) :-
    var(T), !.
term_(T, term(T, _)) :-
    atomic(T), !.
term_(T0, term(T, _)) :-
    compound(T0), !,
    T0 =.. [F|Ts0],
    maplist(term_, Ts0, Ts),
    T =.. [F|Ts].

is_var(term(T, _)) :- var(T).

put_str((.)/2, A) --> !, [put(list, A)].
put_str(PI, A) --> [put(structure(PI), A)].

put_arg_instr([]) --> [].
put_arg_instr([N-term(T, V)|Ts]) -->
    { var(T) }, !,
    [put(variable(V), x(N))],
    put_arg_instr(Ts).
put_arg_instr([N-term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [put(constant(T), x(N))],
    put_arg_instr(Ts).
put_arg_instr([N0-term(T, _)|Ts]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts0],
        functor(T, A, N)
    },
    put_instr(Ts0),
    put_str(A/N, x(N0)), % Always on X.
    set_instr(Ts0),
    put_arg_instr(Ts).

put_instr([]) --> [].
put_instr([term(T, _)|Ts]) -->
    { var(T) }, !,
    put_instr(Ts).
put_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    put_instr(Ts).
put_instr([term(T, V)|Ts]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts0],
        functor(T, A, N)
    },
    put_instr(Ts0),
    put_str(A/N, V), % Always on X.
    set_instr(Ts0),
    put_instr(Ts).

set_instr([]) --> [].
set_instr([term(T, V)|Ts]) -->
    { var(T) }, !,
    [set(variable(V))],
    set_instr(Ts).
set_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [set(constant(T))],
    set_instr(Ts).
set_instr([term(T, V)|Ts]) -->
    [set(value(V))],
    % [set(variable(V))],
    { compound(T) }, !,
    set_instr(Ts).


get_str((.)/2, A) --> !, [get(list, A)].
get_str(PI, A) --> [get(structure(PI), A)].

get_arg_instr([], []) --> [].
get_arg_instr([N-term(A, V)|As], Ts) -->
    { var(A) }, !,
    [get(variable(V), x(N))],
    get_arg_instr(As, Ts).
get_arg_instr([N-term(A, _)|As], Ts) -->
    { atomic(A) }, !,
    [get(constant(A), x(N))],
    get_arg_instr(As, Ts).
get_arg_instr([N0-term(A0, _)|As], Ts0) -->
    { compound(A0) }, !,
    {   A0 =.. [_|Ts1],
        functor(A0, A, N),
        phrase(Ts1, Ts0, Ts)
    },
    get_str(A/N, x(N0)), % Always on X.
    unify_instr(Ts1), % Arguments.
    get_arg_instr(As, Ts).

get_instr([]) --> [].
get_instr([term(T, _)|Ts]) -->
    { var(T) }, !,
    get_instr(Ts).
get_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    get_instr(Ts).
get_instr([term(T, V)|Ts0]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts1],
        functor(T, A, N),
        append(Ts0, Ts1, Ts)
    },
    get_str(A/N, V), % Always on X.
    unify_instr(Ts1), % Arguments.
    get_instr(Ts).

unify_instr([]) --> [].
unify_instr([term(T, V)|Ts]) -->
    { var(T) }, !,
    [unify(variable(V))],
    unify_instr(Ts).
unify_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [unify(constant(T))],
    unify_instr(Ts).
unify_instr([term(T, V)|Ts]) -->
    { compound(T) }, !,
    [unify(variable(V))],
    unify_instr(Ts).

