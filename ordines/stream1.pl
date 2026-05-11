flush_output(S) :-
    '$flush_stream'(S).

write(A) :-
    '$write_atomic'(user_output, A).
    % flush_output(user_output).

nl :-
    '$write_atomic'(user_output, '\n').
