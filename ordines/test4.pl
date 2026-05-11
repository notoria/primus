a :- b(X), c(X).
b(X) :- e(X).
c(a).
e(X) :- f(X).
e(X) :- g(X).
f(b).
g(a).
?- a.
