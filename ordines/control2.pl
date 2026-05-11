% ','(G0, G1) :-
%     '$b0'(A),
%     '$exec'(G0),
%     '$b0'(A),
%     '$exec'(G1).
%     % '$b0'(A). % Reset?

?- '$op'(1050, xfy, *->).

;(G0, G1) :-
    '$b'(B),
    ;(G0, G1, B).

;(*->(G0, G1), _, B0) :-
    '$b0'(A),
    exec(s(false), B0, G0),
    '$b0'(A),
    '$exec'(G1).
;(->(G0, G1), _, B0) :-
    '$b0'(A),
    once(G0),
    '$b0'(A),
    '$b'(B0),
    '$exec'(G1).
;(G, _, _) :-
    G \= (_ *-> _),
    G \= (_ -> _),
    '$exec'(G).
;(_, G, _) :-
    '$exec'(G).

*->(G0, G1) :-
    '$b0'(B0),
    % '$exec'(G0),
    call(G0),
    '$b0'(B0),
    '$exec'(G1).

->(G0, G1) :-
    '$b0'(B0),
    once(G0),
    '$b0'(B0),
    '$exec'(G1).

exec(S, B0, G) :-
    '$b'(B1),
    % '$exec'(G),
    call(G),
    '$arg'(set, 1, S, true),
    '$b'(B),
    cut(B1, B, B0).
exec(s(true), B0, _) :-
    '$b'(B0),
    false.

cut(B, B, B0) :-
    '$b'(B0).
cut(_, _, _).








/*
g((G0 *-> G1), B0) :-
    '$b'(B0),
    '$b'(B),
    '$exec'(G0),
    '$b'(LB),
    cut(B, LB, B0),
    '$exec'(G1).
g((G0 -> G1), B0) :-
    '$b'(B0),
    '$exec'(G0),
    '$b'(B0),
    '$exec'(G1).
g(G0, _) :-
    '$exec'(G0).
% */
