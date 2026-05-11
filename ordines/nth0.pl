nth0(N, Es, E) :-
    nth0(N, Es, E, _).

nth0(N, Es0, E, Es) :-
    '$nonvariable'(N),
    \+ integer(N), !,
    throw(error(type_error(integer,N),nth0/3)).
nth0(N, Es0, E, Es) :-
    '$nonvariable'(N),
    N @< 0, !,
    throw(error(domain_error(not_less_than_zero,N),nth0/3)).
nth0(N, Es0, E, Es) :-
    '$variable'(N), !,
    nth0_(E, 0, N, Es0, Es).
nth0(N, Es0, E, Es) :-
    '$skip_max_list'(N0, N, Es0, Es1),
    nth0_(E0, N0, N, Es1, Es2), !,
    E = E0,
    Es = Es2.

nth0_(E, N, N, [E|Es], Es).
nth0_(E, N0, N, [_|Es0], Es) :-
    '$number_add'(1, N0, N1),
    nth0_(E, N1, N, Es0, Es).
