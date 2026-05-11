time(G) :-
    S = t(_),
    '$b'(B0),
    time_(S, G, B0).

time_(S, G, B0) :-
    '$b'(B),
    '$wall_time'(T),
    '$arg'(set, 0, S, T),
    call(G),
    '$wall_time'(T1),
    '$b'(LB),
    S = t(T0),
    '$number_sub'(T1, T0, Dt),
    % reset_time(S, B, LB, B0),
    '$write_atomic'(user_error, '   Wall time: '),
    '$write_atomic'(user_error, Dt),
    '$write_atomic'(user_error, '\n'),
    '$flush_stream'(user_error),
    reset_time(S, B, LB, B0).
time_(S, G, _) :-
    '$wall_time'(T1),
    S = t(T0),
    '$number_sub'(T1, T0, Dt),
    '$write_atomic'(user_error, '   Wall time: '),
    '$write_atomic'(user_error, Dt),
    '$write_atomic'(user_error, '\n'),
    '$flush_stream'(user_error),
    % maplist('$write_atomic'(user_error), ['   Wall time: ', Dt, '\n']),
    false.

reset_time(_, B, B, B0) :-
    % Remove choice point.
    '$b'(B0).
reset_time(_, _, _, _).
reset_time(S, _, _, _) :-
    '$wall_time'(T),
    '$arg'(set, 0, S, T),
    false.
