%  http://www.complang.tuwien.ac.at/ulrich/iso-prolog/dcgs/
%  http://www.complang.tuwien.ac.at/ulrich/iso-prolog/dcgs/dcgsdraft-2019-06-03.pdf

% :- use_module(library(debug)).
% :- use_module(library(lists)).

% GRHead --> GRBody.

% NonTerminal --> GRBody.
% NonTerminal, Semicontext --> GRBody.

% dcg_constr/1
% dcg_cbody/4
% dcg_body/4

list_si(Ls) :-
    var(Ls), !,
    throw(error(instantiation_error, list_si/1)).
list_si([]).
list_si([_|Ls]) :-
    list_si(Ls).

phrase(D, S0) :-
    phrase(D, S0, []).

phrase([], S, S) :- !.
phrase([L|Ls], S0, S) :- !,
    S0 = [L|S1],
    phrase(Ls, S1, S).
phrase(!, S, S) :- !.
phrase((A, B), S0, S) :- !,
    phrase(A, S0, S1),
    phrase(B, S1, S).
phrase((A -> B; C), S0, S) :-
    phrase(A, S0, S1), !,
    phrase(B, S1, S).
phrase((A -> B; C), S0, S) :- !,
    phrase(C, S0, S).
phrase((A; _B), S0, S) :-
    phrase(A, S0, S).
phrase((_A; B), S0, S) :- !,
    phrase(B, S0, S).
phrase((A -> B), S0, S) :- !,
    phrase(A, S0, S1), !,
    phrase(B, S1, S).
phrase(call(D), S0, S) :- !,
    phrase(D, S0, S).
phrase(D, S0, S) :-
    call(D, S0, S).

dcg_clause(-->(H0, B0), :-(H, B)) :-
    nonvar(H0),
    nonvar(B0),
    % dcg_head(H0, H, S0, S),
    dcg_term(H0, H, S0, S),
    dcg_term(B0, B, S0, S).

dcg_head((NT0, T0), NT, S0, S) :-
    !,
    dcg_term(NT0, NT, S0, S1),
    dcg_term(T0, G, S1, S),
    call(G).
dcg_head(NT0, NT, S0, S) :-
    dcg_term(NT0, NT, S0, S).

dcg_term(G0, _, _, _) :-
    var(G0), !,
    throw(error(instantiation_error, dcg_term/4)).
dcg_term([_|Ls], _, _, _) :-
    (   \+ list_si(Ls) ->
        throw(error(type_error(list, [_|Ls]), dcg_term/4))
    ;   false
    ).
dcg_term([], S0=S, S0, S) :- !.
dcg_term([L|Ls], S0=[L|S1], S0, S) :-
    !,
    dcg_term(Ls, G, S1, S),
    % write_term(G, [variable_names(['S0'=S0, 'S1'=S0, 'S'=S])]), nl,
    call(G).
% dcg_term([], S0=S, S0, S) :- !.
% dcg_term([L|Ls], G, [L|S1], S) :-
%     !,
%     dcg_term(Ls, G, S1, S).
dcg_term(call(G), call(G, S0, S), S0, S) :- !.
dcg_term(!, !, S, S) :- !.
dcg_term((A0, B0), (A, B), S0, S) :-
    !,
    dcg_term(A0, A, S0, S1),
    dcg_term(B0, B, S1, S).
dcg_term((A0; B0), (A; B), S0, S) :-
    !,
    dcg_term(A0, A, S0, S),
    dcg_term(B0, B, S0, S).
dcg_term((A0 -> B0), (A -> B), S0, S) :-
    !,
    dcg_term(A0, A, S0, S1),
    dcg_term(B0, B, S1, S).
dcg_term({G}, G, S, S) :- !.
dcg_term(A, G, S0, S) :-
    atom(A), !,
    G =.. [A, S0, S].
dcg_term(C, G, S0, S) :-
    compound(C), !,
    C =.. Ls0,
    append(Ls0, [S0, S], Ls),
    G =..Ls.
dcg_term(G, _, _, _) :-
    throw(error(type_error(callable, G), dcg_term/4)).
