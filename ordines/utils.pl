/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Utils.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$list_append'([], []).
'$list_append'([Es0|Ess], Es) :-
    '$list_append'(Es0, Es1, Es),
    '$list_append'(Ess, Es1).

'$list_append'([], Es, Es).
'$list_append'([E|Es0], Es1, [E|Es]) :-
    '$list_append'(Es0, Es1, Es).

'$list_element'([E|_], E).
'$list_element'([_|Es], E) :-
    '$list_element'(Es, E).

'$list_foldl'(_, [], S, S).
'$list_foldl'(G_3, [E|Es], S0, S) :-
    call(G_3, E, S0, S1),
    '$list_foldl'(G_3, Es, S1, S).

'$list_last'([E0|Es], E) :-
    '$list_last'(Es, E0, E).

'$list_last'([], E, E).
'$list_last'([E0|Es], _, E) :-
    '$list_last'(Es, E0, E).

'$list_map'(G_1, []).
'$list_map'(G_1, [E|Es]) :-
    call(G_1, E),
    '$list_map'(G_1, Es).

'$list_map'(G_2, [], []).
'$list_map'(G_2, [E0|Es0], [E|Es]) :-
    call(G_2, E0, E),
    '$list_map'(G_2, Es0, Es).

'$list_map'(G_3, [], [], []).
'$list_map'(G_3, [E0|Es0], [E1|Es1], [E|Es]) :-
    call(G_3, E0, E1, E),
    '$list_map'(G_3, Es0, Es1, Es).

'$list_reversed'(Es0, Es) :-
    '$list_equisized'(Es0, Es),
    '$list_reversed'(Es0, [], Es).

'$list_reversed'([], Es, Es).
'$list_reversed'([E|Es0], Es1, Es) :-
    '$list_reversed'(Es0, [E|Es1], Es).

% list_congruent([], []).
'$list_equisized'([], []).
'$list_equisized'([_|As], [_|Bs]) :-
    '$list_equisized'(As, Bs).
