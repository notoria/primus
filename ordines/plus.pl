plus(X, Y, Z) :-
    element([X,Y,Z], A),
    nonvar(A),
    \+ number(A),
    throw(error(type_error(number,A),plus/3)).
plus(X, Y, Z) :-
    \+ (element([X-Y,Y-Z,Z-X], T), ground(T)),
    throw(error(instantiation_error,plus/3)).
plus(X, Y, Z) :-
    '$number_plus'(X, Y, Z).
