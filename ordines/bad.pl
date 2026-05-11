q(A) :-
    q__1(A).

q__1(0).
q__1([A|B]) :-
    member__2(A,B,A,B).

member__2(A,B,[A|B],C).
member__2(A,B,C,[D|E]) :-
    member__2(A,B,D,E).
