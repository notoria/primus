/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    consult/2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

consult_from_stream(Stream) :-
    repeat,
    '$compile_from_stream'(Stream, Term),
    '$execute_directive'(Term),
    !.

consult(Path) :-
    var(Path),
    throw(error(instantiation_error, consult/1)).
consult(Path0) :-
    atom_chars(Path0, Path1),
    map(atom, Path1),
    \+ append(_, ".pl", Path1),
    append(Path1, ".pl", Path),
    catch(
        '$open_stream_from_file'(Path, [read], text, false, eof_code, _, S),
        error(existence_error(source_sink, _), _),
        false
    ),
    consult_from_stream(S), !,
    '$close_stream'(S, true).
consult(Path0) :-
    atom_chars(Path0, Path),
    map(atom, Path),
    catch(
        '$open_stream_from_file'(Path, [read], text, false, eof_code, _, S),
        error(E, _),
        throw(error(E, consult/1))
    ),
    consult_from_stream(S), !,
    '$close_stream'(S, true).

'$execute_directive'(?-(G0)) :-
    call(G0),
    false.
'$execute_directive'(end_of_file).
