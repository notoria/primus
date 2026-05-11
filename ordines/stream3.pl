open_stream_from_chars(Cs, Mode, Options0, Stream) :-
    % Mode: [read, write, create, append, truncate]
    reverse(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    member(type(T), Options),
    member(reposition(R), Options),
    member(eof_action(EoS), Options),
    member(alias(A), Options), !,

    catch(
        '$open_stream_from_chars'(Cs, Mode, T, R, EoS, A, Stream),
        error(E, _),
        throw(error(E, open_stream_from_chars/4))
    ).

open_stream_from_file(Path, Mode, Options0, Stream) :-
    % Mode: [read, write, create, append, truncate]
    reverse(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    member(type(T), Options),
    member(reposition(R), Options),
    member(eof_action(EoS), Options),
    member(alias(A), Options), !,

    catch(
        '$open_stream_from_file'(Path, Mode, T, R, EoS, A, Stream),
        error(E, _),
        throw(error(E, open_stream_from_file/4))
    ).

close_stream(Stream, Options0) :-
    reverse([force(false)|Options0], Options),
    member(force(Force), Options), !,
    catch(
        '$close_stream'(Stream, Force),
        error(E, _),
        throw(error(E, close_stream/2))
    ).
