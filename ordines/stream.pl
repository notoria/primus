/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Stream.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

open_stream_from_chars(Cs, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    '$list_reversed'(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    '$list_element'(Options, type(T)),
    '$list_element'(Options, reposition(R)),
    '$list_element'(Options, eof_action(EoS)),
    '$list_element'(Options, alias(A)), !,
    '$open_stream_from_chars'(Cs, Modes, T, R, EoS, A, Stream).
    % catch(
    %     '$open_stream_from_chars'(Cs, Modes, T, R, EoS, A, Stream),
    %     error(E, _),
    %     throw(error(E,open_stream_from_chars/4))
    % ).

open_stream_from_file(Path, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    '$list_reversed'(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    '$list_element'(Options, type(T)),
    '$list_element'(Options, reposition(R)),
    '$list_element'(Options, eof_action(EoS)),
    '$list_element'(Options, alias(A)), !,
    '$open_stream_from_file'(Path, Modes, T, R, EoS, A, Stream).
    % catch(
    %     '$open_stream_from_file'(Path, Modes, T, R, EoS, A, Stream),
    %     error(E, _),
    %     throw(error(E,open_stream_from_file/4))
    % ).

close_stream(Stream, Options0) :-
    '$list_reversed'([force(false)|Options0], Options),
    '$list_element'(Options, force(Force)), !,
    '$close_stream'(Stream, Force).
    % catch(
    %     '$close_stream'(Stream, Force),
    %     error(E, _),
    %     throw(error(E,close_stream/2))
    % ).

write_to_stream(Stream, Options0, Term) :-
    '$list_reversed'(
        [variable_names([]),quoted(true),ops(false)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs0)),
    '$list_element'(Options, quoted(Q)),
    '$list_element'(Options, ops(I)), !,
        % TODO: in '$write_to_stream'/5
        '$term_variables'(Term, Vs),
        '$term_cycles'(VNs0+Term, Cs),
        extend_variable_list(fabricated, Vs, VNs0, VNs1),
        extend_variable_list(numeric, Cs, VNs1, VNs), !,
    '$write_to_stream'(Stream, VNs, Q, I, Term).
    % catch(
    %     '$write_to_stream'(Stream, VNs, Q, I, Term),
    %     error(E, _),
    %     throw(error(E,write_to_stream/3))
    % ).

write_to_chars(Term, Options0, Cs) :-
    '$list_reversed'(
        [variable_names([]),quoted(true),ops(false)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs0)),
    '$list_element'(Options, quoted(Q)),
    '$list_element'(Options, ops(I)), !,
        % TODO: in '$write_to_stream'/5
        '$term_variables'(Term, Vs),
        '$term_cycles'(VNs0+Term, Ds),
        extend_variable_list(fabricated, Vs, VNs0, VNs1),
        extend_variable_list(numeric, Ds, VNs1, VNs), !,
    prepare_execute_cleanup(
        '$open_stream_from_chars'(
            "", [read,append], text, false, reset, _, Stream
        ),
        catch(
            '$write_to_chars'(Stream, VNs, Q, I, Term, Cs),
            error(E,_),
            throw(error(E,write_to_chars/3))
        ),
        '$close_stream'(Stream, false)
    ).

'$write_to_chars'(Stream, VNs, Q, I, Term, Cs) :-
    '$write_to_stream'(Stream, VNs, Q, I, Term),
    '$get_char'(Stream, end_of_file),
    '$get_chars'(Stream, _, Cs, []).

put_byte(Stream, Byte) :-
    '$variable'(Byte),
    throw(error(instantiation_error,put_byte/2)).
put_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ integer(Byte),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(Stream, Byte) :-
    '$put_byte'(Stream, Byte).

put_char(Stream, Char) :-
    '$variable'(Char),
    throw(error(instantiation_error,put_char/2)).
put_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom(Char), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(Stream, Char) :-
    '$put_char'(Stream, Char).

write(A) :-
    '$write_atomic'(user_output, A).

writeq(A) :-
    write_to_stream(user_output, [ops(true)], A).

nl :-
    '$write_atomic'(user_output, '\n').

nl(Stream) :-
    '$write_atomic'(Stream, '\n').

flush_stream(Stream) :-
    '$flush_stream'(Stream).

peek_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ integer(Byte), !,
    throw(error(type_error(integer,Byte),peek_byte/2)).
peek_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),peek_byte/2)).
peek_byte(Stream, Byte) :-
    '$peek_byte'(Stream, Byte).

peek_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(Stream, Char) :-
    '$peek_char'(Stream, Char).

get_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ integer(Byte), !,
    throw(error(type_error(integer,Byte),get_byte/2)).
get_byte(Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),get_byte/2)).
get_byte(Stream, Byte) :-
    '$get_byte'(Stream, Byte).

get_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom(Char, 1), !,
    throw(error(type_error(character,Char),get_char/2)).
get_char(Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),get_char/2)).
get_char(Stream, Char) :-
    '$get_char'(Stream, Char).

read_from_stream(Stream, Options0, Term) :-
    '$list_reversed'(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    '$list_element'(Options, variables(Vs)),
    '$list_element'(Options, variable_names(VNs)),
    '$list_element'(Options, singletons(Ss)), !,
    '$read_from_stream'(Stream, Term, Vs, VNs, Ss).
    % catch(
    %     '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
    %     error(E,_),
    %     throw(error(E,read_from_stream/3))
    % ).

read_from_chars(Cs, Options0, Term) :-
    '$list_reversed'(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    '$list_element'(Options, variables(Vs)),
    '$list_element'(Options, variable_names(VNs)),
    '$list_element'(Options, singletons(Ss)), !,
    prepare_execute_cleanup(
        '$open_stream_from_chars'(Cs, [read], text, false, eof_code, _, Stream),
        catch(
            '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
            error(E,read_from_stream/3),
            throw(error(E,read_from_chars/3))
        ),
        '$close_stream'(Stream, false)
    ).

stream_property(Stream, file_name(F)) :-
    '$stream_file_name'(Stream, F).
stream_property(Stream, modes(Modes)) :-
    '$stream_modes'(Stream, Modes).
stream_property(Stream, alias(Alias)) :-
    '$stream_alias'(Stream, Alias).
stream_property(Stream, end_of_stream(Eos)) :-
    '$stream_eos'(Stream, true, Eos).
stream_property(Stream, eof_action(EofA)) :-
    '$stream_eof_action'(Stream, EofA).
stream_property(Stream, reposition(Bool)) :-
    '$stream_reposition'(Stream, Bool).
stream_property(Stream, type(T)) :-
    '$stream_type'(Stream, T).
