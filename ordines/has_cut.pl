cut(!).
cut((G0,G)) :-
    cut(G0),
    cut(G).
cut((G0;G)) :-
    cut(G0),
    cut(G).
cut((G0->G)) :-
    cut(G0),
    cut(G).
