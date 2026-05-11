/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    prepare_execute_cleanup/3.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

prepare_execute_cleanup(S, G, C) :-
    once(S),
    execute_cleanup(G, C).

execute_cleanup(G, C) :-
    '$b'(B0),
    '$execute_cleanup'(G, C, B0).

'$execute_cleanup'(G, C, B0) :-
    '$b'(B1),
    catch(G, E, '$cleanup'(E, C)),
    '$b'(B),
    '$cleanup'(B1, B, C, B0).
'$execute_cleanup'(_, C, _) :-
    call(C), !,
    false.

'$cleanup'(E, C) :-
    catch(C, _, true),
    throw(E).
'$cleanup'(E, _) :-
    throw(E).

'$cleanup'(B, B, C, B0) :-
    call(C),
    '$b'(B0).
'$cleanup'(B, B, _, B0) :-
    '$b'(B0).
'$cleanup'(_, _, _, _).
