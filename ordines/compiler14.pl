:- use_module(library(debug)).
:- use_module(library(between)).
:- use_module(library(dcgs)).
:- use_module(library(format)).
:- use_module(library(lists)).
:- use_module(library(reif)).

% seq([]) --> [].
% seq([S|Ss]) --> [S], seq(Ss).


% To compile a rule or fact, use `compiler/2`. There is likely some bugs that
% remains, use with caution. Compiling a predicate with `indexing` shouldn't be
% too hard.
%


list_last([L0|Ls], L) :-
    list_last_(Ls, L0, L).

list_last_([], L, L).
list_last_([L0|Ls], _, L) :-
    list_last_(Ls, L0, L).

list_count(G, Ls, N) :-
    list_count_(G, Ls, 0, N).

list_count_(_, [], N, N).
list_count_(G, [L|Ls], N0, N) :-
    call(G, L), !,
    N1 is N0 + 1,
    list_count_(G, Ls, N1, N).
list_count_(G, [_|Ls], N0, N) :-
    list_count_(G, Ls, N0, N).

list_filter(_, [], []).
list_filter(G, [L|Ls0], [L|Ls]) :-
    call(G, L), !,
    list_filter(G, Ls0, Ls).
list_filter(G, [_|Ls0], Ls) :-
    list_filter(G, Ls0, Ls).

not(G, L) :-
    call(G, L), !,
    false.
not(_, _).

in([L|_], M) :-
    L == M.
in([_|Ls], L) :-
    in(Ls, L).

% in(Ls, L) :-
%     member(L0, Ls),
%     L0 == L.

/*
diff(Ls0, Ls1, L) :-
    member(L0, Ls0),
    L0 == L,
    maplist(\==(L), Ls1).

both(Ls0, Ls1, L) :-
    member(L0, Ls0),
    L0 == L,
    member(L1, Ls1),
    L1 == L.

either(Ls0, _Ls1, L) :-
    member(L0, Ls0),
    L0 == L.
either(_Ls0, Ls1, L) :-
    member(L1, Ls1),
    L1 == L.

list_any(G, [L|_]) :-
    call(G, L).
list_any(G, [_|Ls]) :-
    list_any(G, Ls).

list_unique(Ls0, Ls) :-
    list_unique_(Ls0, [], RevLs),
    reverse(RevLs, Ls).

list_unique_([], Ls, Ls).
list_unique_([L0|Ls0], Ls1, Ls) :-
    member(L1, Ls1),
    L0 == L1, !,
    list_unique(Ls0, Ls1, Ls).
list_unique_([L|Ls0], [L|Ls1], Ls) :-
    list_unique(Ls0, Ls1, Ls).

check(L, [L0|_]) :-
    L0 == L.
check(L, [_|Ls]) :-
    check(L, Ls).

% check(L, Ls) :-
%     member(L0, Ls),
%     L0 == L.

all([], _).
all([Ls|Lss], L) :-
    in(Ls, L),
    all(Lss, L).

% all(Lss, L) :-
%     % maplist(list_any(==(L)), Lss).
%     maplist(check(L), Lss).
% */

any(Lss, L) :-
    member(Ls, Lss),
    member(L0, Ls),
    L0 == L.

permanent_variables((H :- B), Vs) :-
    !,
    term_variables(H, Vs0),
    phrase(unfold((',')/2, [B]), Bs),
    maplist(term_variables, Bs, [Vs1|Vss1]),
    append(Vs0, Vs1, Vs2),
    permanent_([Vs2|Vss1], Vss),
    append(Vss, Vs).
permanent_variables(B, Vs) :-
    phrase(unfold((',')/2, [B]), Bs),
    maplist(term_variables, Bs, Vss0),
    permanent_(Vss0, Vss),
    append(Vss, Vs).

permanent_([], []).
permanent_([Vs0|Vss0], [Vs|Vss]) :-
    list_filter(any(Vss0), Vs0, Vs),
    permanent_(Vss0, Vss).

% ?- (p(X, Y, Z) :- true, q(U, V, W), r(Y, Z, U), s(U, W), t(X, V)) = (H :- B), term_variables(H, Vs0), phrase(unfold((',')/2, [B]), Bs0), maplist(term_variables, Bs0, [Vs1|Vss1]), either(Vs0, Vs1, Vs2), p_v([Vs2|Vss1], Vss), any(Vss, Vs).


% get(V, A) -> A is available, V is occupied.
% put(V, A) -> V is available, A is occupied until last reference unless A < x(N).
% unify(V) -> available if V is the last and V >= x(N).
% unify(variable(V)) -> V must be unoccupied
% unify(value(V))|unify(local_value(V)) -> V must be occupied (redundant)
% set(V) -> available if V is the last and V >= x(N).
% set(variable(V)) -> V must be unoccupied
% set(value(V))|set(local_value(V)) -> V must be occupied (redundant)

permanent_variable([]) --> [].
permanent_variable([R|Rs]) --> [R], { var(R) }, !,
    permanent_variable(Rs).
permanent_variable([R|Rs]) --> [R], { nonvar(R), R = y(_) }, !,
    permanent_variable(Rs).
permanent_variable([R|Rs]) --> { nonvar(R) }, !,
    permanent_variable(Rs).

group_registers([Rs]) -->
    seq(Is),
    ([control(execute(_))]|[control(proceed)]),
    {   \+ member(control(call(_)), Is),
        phrase(instr_registers(Is), Rs)
    }.
group_registers([Rs|Rss]) -->
    seq(Is),
    [control(call(_))],
    {   \+ member(control(call(_)), Is),
        phrase(instr_registers(Is), Rs)
    },
    group_registers(Rss).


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
instr_register(set(local_value(V))) --> [V].
instr_register(set(constant(_))) --> [].

instr_register(get(variable(V), A)) --> [V, A].
instr_register(get(value(V), A)) --> [V, A].
instr_register(get(structure(_), A)) --> [A].
instr_register(get(list, A)) --> [A].
instr_register(get(constant(_), A)) --> [A].

instr_register(unify(variable(V))) --> [V].
instr_register(unify(value(V))) --> [V].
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

p_v(Rs0, Rs) :-
    phrase(permanent_variable(Rs0), Rs).

fix_registers(Is) :-
    phrase(group_registers(Rss0), Is),
    maplist(p_v, Rss0, Rss), !,
    reverse(Rss, RevRss0),
    maplist(reverse, RevRss0, RevRss), % Is this really needed?
    permanent_(RevRss, Yss),
    % append(RevRss, Ys),
    % The allocation is correct but it, hs_instr//1 can't handle it.
    % Nice but it isn't valid since on backtracking the value is already lost.
    % permanent_allocate(Ys, 0, N),
    append(Yss, Ys),
    ys_index_(Ys, 0, N),
    (member(control(allocate(N)), Is), ! ; true),
    append(Rss, Rs),
    list_filter(not(in(Ys)), Rs, Xs),
    maplist(copy_term(x(_)), Xs).

permanent_allocate([], S, S).
permanent_allocate([y(M)|Ys], N0, S) :-
    var(M),
    between(0, N0, M0),
    \+ (member(Y0, Ys), Y0 == y(M0)), !,
    (   M0 < N0 ->
        N = N0
    ;   N is N0 + 1
    ),
    M = M0,
    permanent_allocate(Ys, N, S).
permanent_allocate([_|Ys], N, S) :-
    permanent_allocate(Ys, N, S).

permanent_registers --> seq(Is),
    {   phrase(group_register(Vss0), Is),
        reverse(Vss0, RevVss0),
        maplist(reverse, RevVss0, RevVss), % Is this really needed?
        permanent_(RevVss, Yss),
        append(Yss, Ys),
        ys_index_(Ys, 0, N),
        member(control(allocate(N)), Is)
    }.

ys_index(Ys, N) :-
    reverse(Ys, RevYs),
    ys_index_(RevYs, 0, N).

ys_index_([], N, N).
ys_index_([y(N0)|Ys], N0, N) :-
    N1 is N0 + 1,
    ys_index_(Ys, N1, N).

singletons([I|Is]) -->
    { phrase(instr_registers([I|Is]), Rs) },
    singletons(I, Is, Rs).

singletons(I, [], _) --> [I].
% Must not remove like `get`
singletons(put(variable(V), A), [I|Is], Rs) -->
    { findall(_, (member(R, Rs), R == V), [_]) }, !,
    [put(variable(A), A)],
    singletons(I, Is, Rs).
singletons(get(variable(V), _), [I|Is], Rs) -->
    { findall(_, (member(R, Rs), R == V), [_]) }, !,
    singletons(I, Is, Rs).
singletons(set(variable(V)), [I|Is], Rs) -->
    {   V = x(_),
        findall(_, (member(R, Rs), R == V), [_])
    }, !,
    singletons(set(void(1)), [I|Is], Rs).
singletons(set(void(N0)), [I|Is], Rs) -->
    {   set(variable(V)) = I,
        V = x(_),
        findall(_, (member(R, Rs), R == V), [_]),
        N is N0 + 1
    }, !,
    singletons(set(void(N)), Is, Rs).
singletons(unify(variable(V)), [I|Is], Rs) -->
    {   V = x(_),
        findall(_, (member(R, Rs), R == V), [_])
    }, !,
    singletons(unify(void(1)), [I|Is], Rs).
singletons(unify(void(N0)), [I|Is], Rs) -->
    {   unify(variable(V)) = I,
        V = x(_),
        findall(_, (member(R, Rs), R == V), [_]),
        N is N0 + 1
    }, !,
    singletons(unify(void(N)), Is, Rs).
singletons(I0, [I|Is], Rs) -->
    [I0],
    singletons(I, Is, Rs).

% ?- phrase(
%     clause_instr(
%         (p(X, A, f(Y), Y, g(_, _, _)) :- true(_, X, h(_, _, _)), true(Z, Z))),
%         Is0
%     ),
%     phrase(permanent_registers, Is0),
%     phrase(singletons(Is0), Is),
%     maplist(portray_clause, Is), nl,
%     phrase(instr_registers(Is0), Rs).

group_instr([Is]) -->
    seq(Is),
    { \+ member(control(call(_)), Is) },
    { list_last(Is, L), member(L, [control(execute(_)), control(proceed)]) }, !.
group_instr([Is|Iss]) -->
    seq(Is),
    { list_last(Is, control(call(_))) }, !,
    % { \+ member(control(call(_)), Is0), append(Is0, [control(call(PI))], Is) },
    group_instr(Iss).

temporary_registers(Is) -->
    { phrase(group_instr(Iss), Is) },
    temporary_registers_(Iss).

temporary_registers_([]) --> [].
temporary_registers_([Is|Iss]) -->
    % { format("here\n", []), maplist(portray_clause, Is), nl },
    {   (   findall(
                N, (member(get(_, x(N0)), Is), nonvar(N0), N is N0 + 1), Ns0
            ),
            Ns0 \== [], !
        ;   Ns0 = [0]
        ),
        * (   findall(
                N,
                (   S = structure(_/N),
                    member(I, [get(S, _), put(S, _)]),
                    member(I, Is)
                ),
                Ns1
            ),
            Ns1 \== [], !
        ;   Ns1 = [0]
        ),
        * (   member(_, [get(list, _), put(list, _)]), Ns2 = [2]
        ;   Ns2 = [0]
        ),
        Ns2 = [0],
        % The rule `q :- p(f(A, B, C, D), g(A, B, C, D)).` requires the +1.
        term_variables(Is, Vs), length(Vs, Vn), Vn1 is Vn + 1, Ns1 = [Vn1],
        (   member(I, [call(_/N0), execute(_/N0)]),
            member(control(I), Is), !
        ;   list_max(Ns0, N0)
        ),
        append([Ns0, Ns1, Ns2], Ns),
        list_max(Ns, M0)
    }, !,
    temporary_registers(Is, M0, N0, []),
    temporary_registers_(Iss).

temporary_registers([], _, _, _) --> [].
temporary_registers([I|Is], M0, N0, Rs0) -->
    [I],
    { term_variables(I, [M]) }, !,
    {   between(0, M0, N),
        \+ member(x(N), Rs0),
        \+ (
            member(get(_, A), Is), A == x(N)
        ),
        \+ (
            member(put(value(V), _), Is), V == x(N)
        ),
        \+ (
            member(X, [value(x(N)), local_value(x(N))]),
            member(I1, [set(X), unify(X)]),
            member(I2, Is), I1 == I2
        ),
        \+ (
            append(_, [put(_, A)|Is0], Is), A == x(N),
            term_variables(Is0, Vs),
            member(V0, Vs), V0 == M
        ),
        M = N,
        % write(I), nl,
        (   I = put(_, x(N)), N < N0 ->
            Rs = [x(N)|Rs0]
        ;   Rs = Rs0
        )
    },
    % { format("var\n", []) },
    temporary_registers(Is, M0, N0, Rs).
temporary_registers([I|Is], M0, N0, Rs0) -->
    [I],
    {   (   I = put(_, x(N)), N < N0 ->
            Rs = [x(N)|Rs0]
        ;   Rs = Rs0
        )
    },
    % { format("nonvar: ~q ~q ~q\n", [I, Rs, N0]) },
    temporary_registers(Is, M0, N0, Rs).

% ?- T = (g(f(A), A, B) :- p(A, B)),
%     phrase(clause_instr(T), Is0),
%     fix_registers(Is0),
%     phrase(singletons(Is0), Is1),
%     phrase(hs_instr(Is1), Is2),
%     phrase(temporary_registers(Is2), Is3),
%     phrase(clean_instr(Is3), Is),
%     maplist(portray_clause, Is), nl, false.

compiler_(T, Is) :-
    phrase(clause_instr(T), Is0),
    fix_registers(Is0),
    phrase(singletons(Is0), Is1),
    phrase(hs_instr(Is1), Is2),
    phrase(temporary_registers(Is2), Is3),
    phrase(clean_instr(Is3), Is).

compiler(T, _) :-
    var(T),
    throw(error(instantiation_error, compiler/2)).
compiler(T, Iss) :-
    findall(N-Is, (compiler_(T, Is), length(Is, N)), Iss0),
    sort(Iss0, Iss1),
    [N-_|_] = Iss1,
    findall(Is, member(N-Is, Iss1), Iss).

% Template: term(X, Id)
% Template: (term(X, Id), Arity)
% Template: fact(term(X0, Id), Arity)
% Template: rule(term(X0, Id), Arity, [term(X, Id)|_])

% Template: predicate(A/N, [Clause|_])
% Template: clause(Ty, [Term-Vn|TVs])
% Template: fact(Args)
% Template: rule(Args, [goal(PI, Args0)|_])

% Template: goal(A/N, Args), cut(V)

% Template: term(reference(X), N)
% Template: term(structure(A/N), N)
% Template: term(constant(X), 0)

clean_instr([]) --> [].
clean_instr([I|Is]) -->
    { member(I, [get(variable(A), A), put(value(A), A)]) }, !,
    clean_instr(Is).
clean_instr([I|Is]) --> [I], clean_instr(Is).


hs_instr(Is0) -->
    { phrase(group_instr([Is|Iss]), Is0) },
    hs_instr(Is, Iss, []).

hs_instr([], [], _) --> [].
hs_instr([], [Is|Iss], Rs0) -->
    { findall(V-W, (member(V-W, Rs0), V = y(_)), Rs) },
    hs_instr(Is, Iss, Rs).
hs_instr([put(variable(V), A)|Is], Iss, Rs) -->
    { \+ (member(V0-_, Rs), V == V0) }, !,
    [put(variable(V), A)],
    hs_instr(Is, Iss, [V-stack|Rs]).
hs_instr([put(variable(y(N)), A)|Is], [], Rs0) -->
    { select(y(N0)-stack, Rs0, Rs), N == N0 }, !,
    [put(unsafe_value(y(N)), A)],
    hs_instr(Is, [], [y(N)-heap|Rs]).
hs_instr([put(variable(V), A)|Is], Iss, Rs) -->
    [put(value(V), A)], !,
    hs_instr(Is, Iss, Rs).
hs_instr([put(V, A)|Is], Iss, Rs) -->
    [put(V, A)], !,
    hs_instr(Is, Iss, [A-heap|Rs]).
hs_instr([get(variable(V), A)|Is], Iss, Rs) -->
    { \+ (member(V0-_, Rs), V == V0) }, !,
    [get(variable(V), A)],
    hs_instr(Is, Iss, [V-stack|Rs]).
hs_instr([get(variable(V), A)|Is], Iss, Rs) -->
    [get(value(V), A)], !,
    hs_instr(Is, Iss, Rs).
hs_instr([get(V, A)|Is], Iss, Rs) -->
    [get(V, A)], !,
    hs_instr(Is, Iss, [A-heap|Rs]).
hs_instr([set(variable(V))|Is], Iss, Rs) -->
    { \+ (member(V0-_, Rs), V == V0) }, !,
    [set(variable(V))],
    hs_instr(Is, Iss, [V-heap|Rs]).
hs_instr([set(variable(V))|Is], Iss, Rs0) -->
    { select(V0-stack, Rs0, Rs), V0 == V }, !,
    [set(local_value(V))],
    hs_instr(Is, Iss, [V-heap|Rs]).
hs_instr([set(variable(V))|Is], Iss, Rs) -->
    [set(value(V))], !,
    hs_instr(Is, Iss, Rs).
hs_instr([unify(variable(V))|Is], Iss, Rs) -->
    { \+ (member(V0-_, Rs), V == V0) }, !,
    [unify(variable(V))],
    hs_instr(Is, Iss, [V-heap|Rs]).
hs_instr([unify(variable(V))|Is], Iss, Rs0) -->
    { select(V-stack, Rs0, Rs) }, !,
    [unify(local_value(V))],
    hs_instr(Is, Iss, [V-heap|Rs]).
hs_instr([unify(variable(V))|Is], Iss, Rs) -->
    [unify(value(V))], !,
    hs_instr(Is, Iss, Rs).
hs_instr([I|Is], Iss, Rs) --> [I], hs_instr(Is, Iss, Rs).


term_(T, term(T, _)) :-
    var(T), !.
term_(T, term(T, _)) :-
    atomic(T), !.
term_(T0, term(T, _)) :-
    compound(T0), !,
    T0 =.. [F|Ts0],
    maplist(term_, Ts0, Ts),
    T =.. [F|Ts].

index(T) :-
    index_([], [T]).

index_(_, []).
index_(Vs, [term(T, R)|Ts]) :-
    var(T),
    member(term(T0, R), Vs),
    T == T0, !,
    index_(Vs, Ts).
index_(Vs0, [term(T, R)|Ts]) :-
    var(T), !,
    phrase((Vs0, [term(T, R)]), Vs),
    index_(Vs, Ts).
index_(Vs, [term(T, _)|Ts]) :-
    atomic(T), !,
    index_(Vs, Ts).
index_(Vs, [term(T, _)|Ts0]) :-
    compound(T), !,
    T =.. [_|Ts1],
    append(Ts0, Ts1, Ts),
    index_(Vs, Ts).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Code generator
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
predicate_instr([]) --> [].
predicate_instr([C]) -->
    !,
    % [cut(block)],
    clause_instr(C).
predicate_instr([C0, C1|Cs]) -->
    % [cut(block)],
    [choice(try_me(_))],
    clause_instr(C0),
    predicate_instr(C1, Cs).

predicate_instr(C0, []) -->
    [choice(trust_me)],
    clause_instr(C0).
predicate_instr(C0, [C|Cs]) -->
    [choice(retry_me(_))],
    clause_instr(C0),
    predicate_instr(C, Cs).

clause_instr((H :- B)) -->
    !,
    rule_instr((H :- B)).
clause_instr(T) -->
    fact_instr(T).

% fact_instr(T) --> { var(T), throw(error(instantiation_error, fact_instr//1)) }.
fact_instr(T0) -->
    {   term_(T0, T),
        index(T)
    },
    head_instr(T),
    [control(proceed)].

rule_instr((H0 :- B0)) -->
    {   term_((H0 :- B0), T1),
        index(T1),
        T1 = term(T, _),
        T =.. [:-, H, B]
    },
    head_instr(H),
    query_instr((?- B)).

query_instr((?- B)) -->
    {   phrase(unfold_term((',')/2, [B]), Bs0),
        without_consecutive_cut(Bs0, Bs1)
    },
    neck_cut_instr(Bs1, Bs2),
    (   { Bs2 = [] } ->
        []
    ;   { Bs2 = [B1] } ->
        % body_instr(B1),
        % { B1 = term(T, _), functor(T, A, N) },
        % [control(execute(A/N))]
        control_instr(B1, [], false, _)
    ;   { Bs2 = [B1, B2|Bs] } ->
        [control(allocate(_))],
        (   { member(term(C, _), Bs2), C == ! } ->
            { Y0 = y(_) },
            [cut(get_level(Y0))]
        ;   []
        ),
        control_instr(B1, [B2|Bs], true, Y0)
    ).

neck_cut_instr([B|Bs], Bs) -->
    { B = term(T, _), T == ! }, !,
    [cut(neck)].
neck_cut_instr(Bs, Bs) --> [].

without_consecutive_cut([], []).
without_consecutive_cut([term(T0, _), B1|Bs0], Bs) :-
    B1 = term(T1, _),
    T0 == !,
    T1 == !, !,
    without_consecutive_cut([B1|Bs0], Bs).
without_consecutive_cut([B|Bs0], [B|Bs]) :-
    without_consecutive_cut(Bs0, Bs).

control_instr(B, [], false, _) -->
    % This is wrong.
    { B = term(T, _), T == ! }, !.
control_instr(B, [], true, Y0) -->
    { B = term(T, _), T == ! }, !,
    [cut(cut(Y0)), control(deallocate), control(proceed)].
control_instr(B, [], Allocated, _) -->
    body_instr(B),
    { B = term(T, _), functor(T, A, N) },
    (   { Allocated == true } ->
        [control(deallocate)]
    ;   []
    ),
    [control(execute(A/N))].
control_instr(B0, [B1|Bs], false, _) -->
    % Unlikely.
    { B0 = term(T, _), T == ! }, !,
    control_instr(B1, Bs, false).
control_instr(B0, [B1|Bs], true, Y0) -->
    { B0 = term(T, _), T == ! }, !,
    [cut(cut(Y0))],
    control_instr(B1, Bs, true, Y0).
control_instr(B0, [B1|Bs], _Allocated, Y0) -->
    body_instr(B0),
    { B0 = term(T, _), functor(T, A, N) },
    [control(call(A/N))],
    control_instr(B1, Bs, true, Y0).

unfold(_, []) --> [].
unfold(F, [B|Bs]) -->
    {   compound(B),
        F = A/N,
        functor(B, A, N),
        B =.. [_|Bs0]
    }, !,
    unfold(F, Bs0),
    unfold(F, Bs).
unfold(F, [B|Bs]) --> [B], unfold(F, Bs).

unfold_term(_, []) --> [].
unfold_term(F, [term(B, _)|Bs]) -->
    {   compound(B),
        F = A/N,
        functor(B, A, N),
        B =.. [_|Bs0]
    }, !,
    unfold_term(F, Bs0),
    unfold_term(F, Bs).
unfold_term(F, [B|Bs]) --> [B], unfold_term(F, Bs).

% head_instr(T) --> { var(T), throw(error(instantiation_error, head_instr//1)) }.
head_instr(T0) -->
    { T0 = term(T, _), T =.. [_|As] },
    get_arg_instr(As, 0, Ts),
    get_instr(Ts).

get_arg_instr([], _, []) --> [].
get_arg_instr([term(A, R)|As], N0, Ts) -->
    { var(A) }, !,
    [get(variable(R), x(N0))],
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).
get_arg_instr([term(A, _)|As], N0, Ts) -->
    { atomic(A) }, !,
    [get(constant(A), x(N0))],
    { N is N0 + 1 },
    get_arg_instr(As, N, Ts).
get_arg_instr([term(A0, _)|As], N0, Ts0) -->
    { compound(A0) }, !,
    {   A0 =.. [_|Ts1],
        functor(A0, A, N),
        phrase(Ts1, Ts0, Ts)
    },
    (   { A == (.), N == 2 } ->
        [get(list, x(N0))]
    ;   [get(structure(A/N), x(N0))]
    ),
    unify_instr(Ts1), % Arguments.
    { N1 is N0 + 1 },
    get_arg_instr(As, N1, Ts).

get_instr([]) --> [].
get_instr([term(T, _)|Ts]) -->
    { var(T) }, !,
    get_instr(Ts).
get_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    get_instr(Ts).
get_instr([term(T, x(R))|Ts0]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts1],
        functor(T, A, N),
        append(Ts0, Ts1, Ts)
    },
    (   { A == (.), N == 2 } ->
        [get(list, x(R))]
    ;   [get(structure(A/N), x(R))]
    ),
    unify_instr(Ts1), % Arguments.
    get_instr(Ts).

unify_instr([]) --> [].
unify_instr([term(T, R)|Ts]) -->
    { var(T) }, !,
    [unify(variable(R))],
    unify_instr(Ts).
unify_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [unify(constant(T))],
    unify_instr(Ts).
unify_instr([term(T, R)|Ts]) -->
    { compound(T) }, !,
    [unify(variable(R))],
    unify_instr(Ts).


% body_instr(T) --> { var(T), throw(error(instantiation_error, body_instr//1)) }.
body_instr(T0) -->
    { T0 = term(T, _), T =.. [_|Ts] },
    put_arg_instr(Ts, 0).

put_arg_instr([], _) --> [].
put_arg_instr([term(T, R)|Ts], N0) -->
    { var(T) }, !,
    [put(variable(R), x(N0))],
    { N is N0 + 1 },
    put_arg_instr(Ts, N).
put_arg_instr([term(T, _)|Ts], N0) -->
    { atomic(T) }, !,
    [put(constant(T), x(N0))],
    { N is N0 + 1 },
    put_arg_instr(Ts, N).
put_arg_instr([term(T, _)|Ts], N0) -->
    { compound(T) }, !,
    {   T =.. [_|Ts0],
        functor(T, A, N)
    },
    put_instr(Ts0),
    (   { A == (.), N == 2 } ->
        [put(list, x(N0))]
    ;   [put(structure(A/N), x(N0))]
    ),
    set_instr(Ts0),
    { N1 is N0 + 1 },
    put_arg_instr(Ts, N1).

put_instr([]) --> [].
put_instr([term(T, _)|Ts]) -->
    { var(T) }, !,
    put_instr(Ts).
put_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    put_instr(Ts).
put_instr([term(T, x(R))|Ts]) -->
    { compound(T) }, !,
    {   T =.. [_|Ts0],
        functor(T, A, N)
    },
    put_instr(Ts0),
    (   { A == (.), N == 2 } ->
        [put(list, x(R))]
    ;   [put(structure(A/N), x(R))]
    ),
    set_instr(Ts0),
    put_instr(Ts).

set_instr([]) --> [].
set_instr([term(T, R)|Ts]) -->
    { var(T) }, !,
    [set(variable(R))],
    set_instr(Ts).
set_instr([term(T, _)|Ts]) -->
    { atomic(T) }, !,
    [set(constant(T))],
    set_instr(Ts).
set_instr([term(T, R)|Ts]) -->
    [set(variable(R))],
    { compound(T) }, !,
    set_instr(Ts).
