:- use_module(library(debug)).
:- use_module(library(clpz)).
:- use_module(library(format)).
:- use_module(library(lists)).

color_graph(VVs, Vs) :-
    term_variables(VVs, Vs),
    maplist(color_graph_, VVs).
    % pairs_keys_values(VVs, Ks, Ws),
    % maplist(maplist(clpz: (#\=), Ks), Ws).
color_graph_(K-Vs) :-
    maplist(clpz: #\=(K), Vs).
