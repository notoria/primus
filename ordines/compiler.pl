:- use_module(library(debug)).
:- use_module(library(dcgs)).
:- use_module(library(lists)).

var_(X) :-
    var(X).

nonvar_(X) :-
    \+ var_(X).

ground_(Term) :-
    ground_([], Term).

ground_(Seen0, Term) :-
    nonvar_(Term),
    (   member(Term, Seen0) ->
        true
    ;   Term =.. [_|Args],
        maplist(ground_([Term|Seen0]), Args)
    ).

% TODO: Use breadth first tree walk.
/*
copy_term_(Term0, Term) :-
    copy_term_([], Term0, Term).
copy_term_(Seen, Term0, Term) :-
    (   var(Term0) ->
        true % TODO: Copy attributes
    ;   atomic(Term0) ->
        Term = Term0
    ;   member(T0, Seen), T0 == Term0 ->
        Term = Term0
    ;   compound(Term0) ->
        Term0 =.. [T|Ts0],
        maplist(copy_term_([Term0|Seen]), Ts0, Ts),
        Term =.. [T|Ts]
    ).
% */

:- op(700, xfx, equal).

equal(X, A + B) :-
    add(A, B, X).
equal(X, A - B) :-
    sub(A, B, X).
equal(X, A * B) :-
    mul(A, B, X).
equal(X, A div B) :-
    div(A, B, X).
equal(X, A mod B) :-
    mod(A, B, X).

% TODO: In Rust.
eq(X, Y) :-
    eq([], X, Y).

eq(Seen, X, Y) :-
    (   var(X), var(Y) ->
        X == Y
    ;   atomic(X), atomic(Y) ->
        X = Y
    ;   compound(X), compound(Y) ->
        (   member(U-V, Seen), U == X, V == Y ->
            true
        ;   X =.. [F|Xargs],
            Y =.. [F|Yargs],
            maplist(eq([X-Y|Seen]), Xargs, Yargs)
        )
    ).

term_variables_(Term, Vs) :-
    term_variables_([], [Term], [], RevVs),
    reverse(Vs, RevVs).

term_variables_(_, [], Vs, Vs).
term_variables_(Seen, [T|Ts0], Vs0, Vs) :-
    (   var(T) ->
        (   member(V, Vs0), V == T ->
            Vs1 = Vs0
        ;   Vs1 = [T|Vs0]
        ),
        term_variables_(Seen, Ts0, Vs1, Vs)
    ;   atomic(T) ->
        term_variables_(Seen, Ts0, Vs0, Vs)
    ;   member(T0, Seen), T0 == T ->
        term_variables_(Seen, Ts0, Vs0, Vs)
    ;   compound(T) ->
        T =.. [_|Args],
        append(Ts0, Args, Ts),
        term_variables_([T|Seen], Ts, Vs0, Vs)
    ).

term_variables2(Term, Vs) :-
    term_variables2_([Term], [], Vs).

term_variables2_(_, [], Vs, Vs).
term_variables2_(Seen, [v(V)|Ts], Vs0, Vs) :-
    (   member(V0, Vs0), V0 == v(V) ->
        Vs1 = Vs0
    ;   Vs1 = [v(V)|Vs0]
    ),
    term_variables2_(Seen, Ts, Vs1, Vs).
term_variables2_(Seen, [a(_)|Ts], Vs0, Vs) :-
    term_variables2_(Seen, Ts, Vs0, Vs).
term_variables2_(Seen, [c(Term)|Ts0], Vs0, Vs) :-
    (   member(T, Seen), T == c(Term) ->
        true
    ;   Term =.. [_|Args],
        append(Ts0, Args, Ts),
        term_variables2_([c(Term)|Seen], Ts, Vs0, Vs)
    ).

pre_order(T, Ts) :-
    pre_order([], T, Ts).

pre_order(Seen, T0, Ts) :-
    (   var(T0) ->
        Ts = [T0]
    ;   atomic(T0) ->
        Ts = [T0]
    ;   member(T, Seen), T == T0 ->
        Ts = []
    ;   compound(T0) ->
        T0 =.. [_|Args],
        maplist(pre_order([T0|Seen]), Args, Tss0),
        append([[T0]|Tss0], Ts)
    ).

post_order(T, Ts) :-
    post_order([], T, Ts).

post_order(Seen, T0, Ts) :-
    (   var(T0) ->
        Ts = [T0]
    ;   atomic(T0) ->
        Ts = [T0]
    ;   member(T, Seen), T == T0 ->
        Ts = []
    ;   compound(T0) ->
        T0 =.. [_|Args],
        maplist(post_order([T0|Seen]), Args, Tss0),
        append(Tss0, Ts0),
        append(Ts0, [T0], Ts)
    ).



pre_order2(v(Term), [v(Term)]).
pre_order2(a(Term), [a(Term)]).
pre_order2(c(Term), Ts) :-
    Term =.. [_|Args0],
    maplist(pre_order2, Args0, Tss0),
    append(Tss0, Ts0),
    append([c(Term)], Ts0, Ts).


list_map_mut(_, [], []).
list_map_mut(G0, [L0|Ls0], [L1|Ls1]) :-
    call(G0, G, L0, L1),
    list_map_mut(G, Ls0, Ls1).

inc(I0, G, L, I0-L) :-
    I is I0 + 1,
    G = inc(I).

swap(G, A0, A1) :-
    call(G, A1, A0).

list_filter(_, [], []).
list_filter(G, [L|Ls1], Ls0) :-
    (   call(G, L) ->
        Ls0 = [L|Ls]
    ;   Ls0 = Ls
    ),
    list_filter(G, Ls1, Ls).

/*
compile_fact(Term, Is) :-
    (   var(Term) ->
        throw(error(instantiation_error, compile_fact/2))
    ;   true
    ),
    Term =.. [F|Args],
    (   Args == [] ->
    ).

compile_query(Term, Is) :-
    (   var(Term) ->
        throw(error(instantiation_error, compile_query/2))
    ;   true
    ),
    post_order2(Term, Terms0),
    append(Terms, [_], Terms0),
    (   Args = [] ->
    ).
% */

parse(Term0, Term) :-
    parse([], Term0, Term).

/*
parse(Seen, Term0, Term) :-
    (   var(Term0) ->
        Term = v(Term0)
    ;   atomic(Term0) ->
        % Term = a(Term)
        Term = a(Term0)
    ;   member(T, Seen), T == Term0 ->
        true
    ;   Term0 =.. [F|Args0],
        maplist(parse([Term0|Seen], Args0, Args),
        Term1 =.. [F|Args],
        Term = c(Term1)
    ).
% */

to_term(v(Term), Term) :-
    var(Term).
to_term(a(Term), Term) :-
    atomic(Term).
to_term(c(Term0), Term) :-
    compound(Term0),
    Term0 =.. [F|Args0],
    maplist(to_term, Args0, Args),
    Term =.. [F|Args].

is_var(v(_)).

argument(Term, Args) :-
    (   var(Term) ->
        Args = []
    ;   Term =.. [_|Args]
    ).

breadth_first([], []).
breadth_first([T|Ts0], Ts) :-
    maplist(argument, [T|Ts0], Argss0),
    append(Argss0, Ts1),
    breadth_first(Ts1, Ts2),
    append([T|Ts0], Ts2, Ts).

argument2(v(_), []).
argument2(a(_), []).
argument2(c(Term), Args) :-
    Term =.. [_|Args].

breadth_first2([], []).
breadth_first2([T|Ts0], Ts) :-
    maplist(argument2, [T|Ts0], Argss0),
    append(Argss0, Ts1),
    breadth_first2(Ts1, Ts2),
    append([T|Ts0], Ts2, Ts).

% post_order(Term, Ts) :-
%     (   var(Term) ->
%         Ts = [Term]
%     ;   Term =.. [_|Ts0],
%         maplist(post_order, Ts0, Tss0),
%         reverse(Tss0, Tss1),
%         foldl(append, Tss1, [Term], Ts)
%     ).

pre_order2(v(Term), [v(Term)]).
pre_order2(a(Term), [a(Term)]).
pre_order2(c(Term), Ts) :-
    Term =.. [_|Args0],
    maplist(pre_order2, Args0, Tss0),
    append(Tss0, Ts0),
    append([c(Term)], Ts0, Ts).

post_order2(v(Term), [v(Term)]).
post_order2(a(Term), [a(Term)]).
post_order2(c(Term), Ts) :-
    Term =.. [_|Args0],
    maplist(post_order2, Args0, Tss0),
    append(Tss0, Ts0),
    append(Ts0, [c(Term)], Ts).

node(Term, Node) :-
    (   var(Term) ->
        Node = node(_, _, Term)
    ;   atomic(Term) ->
        Node = node(_, _, Term)
    ;   compound(Term) ->
        Term =.. [F|Terms],
        maplist(node, Terms, Nodes),
        Node0 =.. [F|Nodes],
        Node = node(_, _, Node0)
    ).

node_argument(node(_, _, Term), Args) :-
    (   var(Term) ->
        Args = []
    ;   atomic(Term) ->
        Args = []
    ;   Term =.. [_|Args]
    ).

node_breadth_first([], []).
node_breadth_first([T|Ts0], Ts) :-
    maplist(node_argument, [T|Ts0], Argss0),
    append(Argss0, Ts1),
    node_breadth_first(Ts1, Ts2),
    append([T|Ts0], Ts2, Ts).


seq([]) --> [].
seq([S|Ss]) --> [S], seq(Ss).

dcg_map(_, []) --> [].
dcg_map(G0, [L|Ls]) -->
    seq(Ls0),
    { G =.. [G0, L], phrase(G, Ls0) }, !,
    dcg_map(G0, Ls).

/*
post_order(Term) -->
    (   [Term], { var(Term) }, !
    ;   { nonvar(Term), Term =.. [_|Ts0] },
        dcg_map(post_order, Ts0),
        [Term]
    ).
% */

% p(f(X), h(Y, f(a)), Y).
% ?- p(Z, h(Z, W), f(W)).
test(T0, Ts) :-
    parse(T0, T),
    post_order2(T, Ts).
