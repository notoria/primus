intersection(As0, As1, As) :-
    intersection_(As0, As1, As), !.

intersection_([], _, []).
intersection_(_, [], []).
intersection_([A|As0], As1, [A|As]) :-
    select(A0, As1, As2),
    A0 == A, !,
    intersection_(As0, As2, As).
intersection_([_|As0], As1, As) :-
    intersection_(As0, As1, As).
