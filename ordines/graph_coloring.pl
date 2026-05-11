:- use_module(library(debug)).
:- use_module(library(between)).
:- use_module(library(lists)).

color(N, VVs, VCs) :-
    color_(VVs, N, [], RevVCs),
    reverse(RevVCs, VCs).

color_([], _, VCs, VCs).
color_([V-Vs|VVs], N, VCs0, VCs) :-
    between(0, N, C),
    \+ (
        member(V0, Vs),
        member(V0-C, VCs0)
    ),
    color_(VVs, N, [V-C|VCs0], VCs).
