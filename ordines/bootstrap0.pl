/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Operators.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?-('$op'(1200, xfx, :-)).
?-('$op'(1200, xfx, -->)).
?-('$op'(1200,  fx, ?-)).
?- '$op'(1200,  fx, :-).
?- '$op'(1100, xfy, ;).
?- '$op'(1050, xfy, ->).
%?- '$op'(1000, xfy, ',').

?- '$op'(900,  fy, \+).

?- '$op'(700, xfx, =).
?- '$op'(700, xfx, \=).
?- '$op'(700, xfx, =..).

?- '$op'(700, xfx, ==).
?- '$op'(700, xfx, \==).
?- '$op'(700, xfx, @<).
?- '$op'(700, xfx, @>).
?- '$op'(700, xfx, @=<).
?- '$op'(700, xfx, @>=).

?- '$op'(700, xfx, is).
?- '$op'(700, xfx, =:=).
?- '$op'(700, xfx, =\=).
?- '$op'(700, xfx, <).
?- '$op'(700, xfx, >).
?- '$op'(700, xfx, =<).
?- '$op'(700, xfx, >=).

?- '$op'(500, yfx, +).
?- '$op'(500, yfx, -).
?- '$op'(500, yfx, \).
?- '$op'(500, yfx, /\).
?- '$op'(500, yfx, \/).

?- '$op'(400, yfx, *).
?- '$op'(400, yfx, /).
?- '$op'(400, yfx, //).
?- '$op'(400, yfx, div).
?- '$op'(400, yfx, mod).
?- '$op'(400, yfx, rem).
?- '$op'(400, yfx, <<).
?- '$op'(400, yfx, >>).

?- '$op'(200, xfx, **).

?- '$op'(200, xfy, ^).

?- '$op'(200, fy, +).
?- '$op'(200, fy, -).
?- '$op'(200, fy, \).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    '$block'(Block),
    '$catch'(G, C, R, Block).

'$catch'(G, C, R, Block) :-
    % Install new block.
    '$b'(NewBlock),
    '$block'(NewBlock),
    call(G),
    '$end_block'(Block, NewBlock).
'$catch'(G, C, R, Block) :-
    '$block'(Block), % Reset.
    '$ball'(Ball),
    '$found_ball'(Ball, C, R).

'$found_ball'(Ball, Ball, R) :-
    !,
    '$erase_ball',
    call(R).
'$found_ball'(_, _, _) :-
    '$unwind_stack'.

'$end_block'(Block, NewBlock) :-
    '$clean_block'(NewBlock),
    '$block'(Block). % Reset.
'$end_block'(Block, NewBlock) :-
    '$block'(NewBlock), % Reset.
    false.

'$unwind_stack' :-
    '$block'(Block),
    % '$non_zero'(Block),
    '$b'(Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    '$variable'(Ball),
    throw(error(instantiation_error,throw/1)).
throw(Ball) :-
    '$ball'(Ball),
    '$unwind_stack'.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

true.

once(G) :-
    call(G), !.

% /* ','(G0, G) :- '$b0'(B0), '$exec'(G0), '$b0'(B0), '$exec'(G), '$b'(B0).
?- '$assemble'((',')/2, [
        control(allocate(2)),
        cut(get(y(0))),
        get(variable(y(1)), x(1)),
        control(call('$exec'/1, 2)),
        cut(set(y(0))),
        put(value(y(1)), x(0)),
        control(call('$exec'/1, 1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed)
    ]).
% */

?- '$assemble'(!/0, [cut(neck), control(proceed)]).

% /* ->(G0, G) :- '$b0'(B0), once(G0), '$b0'(B0), '$exec'(G).
?- '$assemble'((->)/2, [
        control(allocate(2)),
        cut(get(y(0))),
        get(variable(y(1)), x(1)),
        control(call(once/1, 2)),
        put(value(y(1)), x(0)),
        cut(set(y(0))),
        control(deallocate),
        control(execute('$exec'/1))
    ]).
% */

?- '$assemble'((;)/2, [
        get(variable(x(2)), x(0)),
        cut(get(x(0))),
        cut(block),
        choice(try_me_else(13)),
        control(allocate(3)),
        get(variable(y(1)), x(0)), % Store B0.
        get(structure((->)/2), x(2)),
        unify(variable(x(0))),
        unify(variable(y(0))),
        cut(get(y(2))),
        control(call(once/1, 3)),
        cut(cut(y(2))),
        cut(set(y(1))),
        put(value(y(0)), x(0)),
        control(deallocate),
        control(execute('$exec'/1)),

        choice(retry_me_else(4)),
        cut(set(x(0))),
        put(value(x(2)), x(0)),
        control(execute('$exec'/1)),

        choice(trust_me),
        cut(set(x(0))),
        put(value(x(1)), x(0)),
        control(execute('$exec'/1))
    ]).

    /*
    [
        set_noa(3), % Something like this.
        cut(get(x(2)),
        cut(block),
        choice(try_me_else(13)),
        control(allocate(3)),
        get(structure((->)/2), x(3)),
        unify(variable(x(0))),
        unify(variable(y(0))),
        get(variable(y(1)), x(2)), % Store B0.
        cut(get(y(2))),
        control(call(once/1, 3)),
        cut(cut(y(2))),
        cut(set(y(1))),
        put(value(y(0)), x(0)),
        control(deallocate),
        control(execute('$exec'/1)),

        choice(retry_me_else(3)),
        cut(set(x(2))),
        control(execute('$exec'/1)),

        choice(trust_me),
        cut(set(x(2))),
        put(value(x(1)), x(0)),
        control(execute('$exec'/1))
    ]
    % */

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Built-In.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

variable(T) :-
    '$variable'(T).

atomic(T) :-
    '$atomic'(T).

compound(T) :-
    '$compound'(T).

atom(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,atom/1)).
atom(T) :-
    '$atom'(T).

number(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,number/1)).
number(T) :-
    '$number'(T).

integer(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,integer/1)).
integer(T) :-
    '$integer'(T).

rational(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,rational/1)).
rational(T) :-
    '$rational'(T).

float(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,float/1)).
float(T) :-
    '$float'(T).

=(A, A).

\=(A, A) :-
    !, false.
\=(_, _).

\+(G) :-
    call(G), !,
    false.
\+(_).

compare(O, A, B) :-
    '$lcmp'(O, A, B, _, _).

=..(Term, [A|As]) :-
    '$variable'(Term), !,
    '$skip_max_list'(N, _, As, []),
    '$univ'(Term, A, N, As, []).
=..(Term, [A|As]) :-
    '$univ'(Term, A, _, As, []).

arg(N0, F, A) :-
    '$number_sub'(N0, 1, N),
    '$arg'(unify, N, F, A).

functor(F, A, N) :-
    '$functor'(F, A, N).

halt :-
    halt(0).

halt(N) :-
    '$halt'(N).

atom_chars(A, Cs) :-
    '$atom_chars'(A, Cs).

atom_concat(A, B, AB) :-
    atom_chars(A, As),
    atom_chars(B, Bs),
    append(As, Bs, ABs),
    atom_chars(AB, ABs).

atom_length(A, N) :-
    '$atom_length'(A, N).

number_chars(N, Cs) :-
    '$number_chars'(N, Cs).

term_variables(T, Vs) :-
    '$term_variables'(T, Vs).

subsumes_term(General, Specific) :-
   \+ \+ (
        term_variables(Specific, SVs0),
        General = Specific,
        term_variables(SVs0, SVs1),
        '$tcmp'(=, SVs0, SVs1, _, _)
   ).

repeat.
repeat :-
    repeat.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    List.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

append([], []).
append([Ls0|Lss], Ls) :-
    append(Ls0, Ls1, Ls),
    append(Lss, Ls1).

append([], As, As).
append([A|As], Bs, [A|Cs]) :-
    append(As, Bs, Cs).

foldl(_, [], A, A).
foldl(G_3, [L|Ls], A0, A) :-
    call(G_3, L, A0, A1),
    foldl(G_3, Ls, A1, A).

map(_, []).
map(G_1, [A|As]) :-
    call(G_1, A),
    map(G_1, As).

map(_, [], []).
map(G_2, [A0|As0], [A|As]) :-
    call(G_2, A0, A),
    map(G_2, As0, As).

map(_, [], [], []).
map(G_3, [A0|As0], [A1|As1], [A|As]) :-
    call(G_3, A0, A1, A),
    map(G_3, As0, As1, As).

element([A|_], A).
element([_|As], A) :-
    element(As, A).

last([A0|As], A) :-
    last(As, A0, A).

last([], A, A).
last([A0|As], _, A) :-
    last(As, A0, A).

reverse(As0, As) :-
    same_length(As0, As),
    reverse(As0, [], As).

reverse([], As, As).
reverse([A|As0], As1, As) :-
    reverse(As0, [A|As1], As).

same_length([], []).
same_length([_|As], [_|Bs]) :-
    same_length(As, Bs).

select(A, [A|As], As).
select(A0, [A|As0], [A|As]) :-
    select(A0, As0, As).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    charsio.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

char_code(A, C) :-
    '$char_code'(A, C).

char_type(C, T) :-
    ctype(T),
    '$char_type'(C, T).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Stream.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

open_stream_from_chars(Cs, Modes, Options0, Stream) :-
    % Mode: [read, write, create, append, truncate]
    reverse(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    element(Options, type(T)),
    element(Options, reposition(R)),
    element(Options, eof_action(EoS)),
    element(Options, alias(A)), !,
    % '$open_stream_from_chars'(Cs, Modes, T, R, EoS, A, Stream).
    catch(
        '$open_stream_from_chars'(Cs, Modes, T, R, EoS, A, Stream),
        error(E, _),
        throw(error(E, open_stream_from_chars/4))
    ).

open_stream_from_file(Path, Modes, Options0, Stream) :-
    % Mode: [read, write, create, append, truncate]
    reverse(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    element(Options, type(T)),
    element(Options, reposition(R)),
    element(Options, eof_action(EoS)),
    element(Options, alias(A)), !,
    % '$open_stream_from_file'(Path, Modes, T, R, EoS, A, Stream).
    catch(
        '$open_stream_from_file'(Path, Modes, T, R, EoS, A, Stream),
        error(E, _),
        throw(error(E, open_stream_from_file/4))
    ).

close_stream(Stream, Options0) :-
    reverse([force(false)|Options0], Options),
    element(Options, force(Force)), !,
    % '$close_stream'(Stream, Force).
    catch(
        '$close_stream'(Stream, Force),
        error(E, _),
        throw(error(E, close_stream/2))
    ).

write_to_stream(Stream, Options0, Term) :-
    reverse(
        [variable_names([]), quoted(true), ops(false)|Options0],
        Options
    ),
    element(Options, variable_names(VNs0)),
    element(Options, quoted(Q)),
    element(Options, ops(I)), !,
        % TODO: in '$write_to_stream'/5
        '$term_variables'(Term, Vs),
        '$term_cycles'(VNs0+Term, Cs),
        extend_variable_list(fabricated, Vs, VNs0, VNs1),
        extend_variable_list(numeric, Cs, VNs1, VNs), !,
    % '$write_to_stream'(Stream, VNs, Q, I, Term).
    catch(
        '$write_to_stream'(Stream, VNs, Q, I, Term),
        error(E, _),
        throw(error(E, write_to_stream/3))
    ).

write_to_chars(Options0, Term, Cs) :-
    reverse(
        [variable_names([]), quoted(true), ops(false)|Options0],
        Options
    ),
    element(Options, variable_names(VNs0)),
    element(Options, quoted(Q)),
    element(Options, ops(I)), !,
        % TODO: in '$write_to_stream'/5
        '$term_variables'(Term, Vs),
        '$term_cycles'(VNs0+Term, Ds),
        extend_variable_list(fabricated, Vs, VNs0, VNs1),
        extend_variable_list(numeric, Ds, VNs1, VNs), !,
    prepare_execute_cleanup(
        '$open_stream_from_chars'(
            "", [read, append], text, false, reset, _, Stream
        ),
        catch(
            '$write_to_chars'(Stream, VNs, Q, I, Term, Cs),
            error(E, _),
            throw(error(E, write_to_chars/3))
        ),
        '$close_stream'(Stream, false)
    ).

'$write_to_chars'(Stream, VNs, Q, I, Term, Cs) :-
    '$write_to_stream'(Stream, VNs, Q, I, Term),
    '$get_char'(Stream, end_of_file),
    '$get_chars'(Stream, _, Cs, []).

put_byte(Stream, Byte) :-
    '$put_byte'(Stream, Byte).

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

get_byte(Stream, Byte) :-
    '$get_byte'(Stream, Byte).

get_char(Stream, Char) :-
    '$get_char'(Stream, Char).


read_from_stream(Stream, Options0, Term) :-
    reverse(
        [variables(_), variable_names(_), singletons(_)|Options0],
        Options
    ),
    element(Options, variables(Vs)),
    element(Options, variable_names(VNs)),
    element(Options, singletons(Ss)), !,
    % '$read_from_stream'(Stream, Term, Vs, VNs, Ss).
    catch(
        '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
        error(E, _),
        throw(error(E, read_from_stream/3))
    ).

read_from_chars(Cs, Options0, Term) :-
    reverse(
        [variables(_), variable_names(_), singletons(_)|Options0],
        Options
    ),
    element(Options, variables(Vs)),
    element(Options, variable_names(VNs)),
    element(Options, singletons(Ss)), !,
    prepare_execute_cleanup(
        '$open_stream_from_chars'(Cs, [read], text, false, eof_code, _, Stream),
        catch(
            '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
            error(E, read_from_stream/3),
            throw(error(E, read_from_chars/3))
        ),
        '$close_stream'(Stream, false)
    ).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    prepare_execute_cleanup/3.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

prepare_execute_cleanup(S, G, C) :-
    once(S),
    execute_cleanup(G, C).

execute_cleanup(G, C) :-
    '$b'(B0),
    execute_cleanup(G, C, B0).

execute_cleanup(G, C, B0) :-
    '$b'(B1),
    catch(G, E, cleanup(E, C)),
    '$b'(B),
    cleanup(B1, B, C, B0).
execute_cleanup(_, C, _) :-
    call(C), !,
    false.

cleanup(E, C) :-
    catch(C, _, true),
    throw(E).
cleanup(E, _) :-
    throw(E).

cleanup(B, B, C, B0) :-
    call(C),
    '$b'(B0).
cleanup(B, B, _, B0) :-
    '$b'(B0).
cleanup(_, _, _, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    consult/2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

consult_stream(Stream) :-
    repeat,
    '$compile_from_stream'(Stream, Term),
    \+ execute_directive(Term),
    !.

consult(Path) :-
    variable(Path),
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
    consult_stream(S), !,
    '$close_stream'(S, true).
consult(Path0) :-
    atom_chars(Path0, Path),
    map(atom, Path),
    catch(
        '$open_stream_from_file'(Path, [read], text, false, eof_code, _, S),
        error(E, _),
        throw(error(E, consult/1))
    ),
    consult_stream(S), !,
    '$close_stream'(S, true).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Temporary.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

quoted(Cs0, _) :-
    variable(Cs0),
    throw(error(instantiation_error, quoted/2)).
quoted(Cs0, Cs) :-
    quoted_(Cs0, Cs), !.

quoted_(Cs, Cs) :-
    element(["[]", "{}", "!", ";"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C),
    \+ '$char_type'(C, graphic),
    \+ '$char_type'(C, backslash),
    % Handle single quote, layout, escape character.
    map('$char_chars', Cs0, Css),
    append(Css, Cs1),
    Cs0 \= Cs1,
    append(["'", Cs1, "'"], Cs).
quoted_(Cs0, Cs) :-
    Cs0 = [C|_],
    element([numeric, upper], T),
    '$char_type'(C, T),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    element([".", ""], Cs0),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    element([['_'|_], [/, *|_]], Cs0),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C),
    element([solo, layout], T),
    '$char_type'(C, T),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C),
    element(",\"%`", C),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    element(Cs0, C0),
    '$char_type'(C0, alphanumeric),
    element(Cs0, C1),
    element([graphic, backslash], T),
    '$char_type'(C1, T),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs, Cs).

% `write_canonical_to_chars/3`?
write_term_to_chars0(Term, Settings, Cs) :-
    write_term_to_chars0(Term, [], Settings, Cs).

write_term_to_chars0(Term, _Visited, Settings, Cs) :-
    variable(Term), !,
    element(Settings, variable_names(VNs)),
    element(VNs, A=V),
    '$tcmp'(=, V, Term, _, _),
    atom_chars(A, Cs), !.
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    number(Term), !,
    number_chars(Term, Cs).
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    atom(Term), !,
    atom_chars(Term, Cs0),
    quoted(Cs0, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    element(Visited, Term0), '$tcmp'(=, Term0, Term, _, _),
    element(Settings, variable_names(VNs)),
    element(VNs, A=V), '$tcmp'(=, V, Term, _, _), !,
    atom_chars(A, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    compound(Term), !,
    Term =.. [A|Args],
    write_term_to_chars0(A, Settings, Cs0),
    write_args_to_chars0(Args, [Term|Visited], Settings, Cs2),
    append([Cs0, "(", Cs2, ")"], Cs).

write_args_to_chars0([A|As], Visited, Settings, Cs) :-
    write_args_to_chars0(As, A, Visited, Settings, Cs).

write_args_to_chars0([], A0, Visited, Settings, Cs) :-
    write_term_to_chars0(A0, Visited, Settings, Cs).
write_args_to_chars0([A|As], A0, Visited, Settings, Cs) :-
    write_term_to_chars0(A0, Visited, Settings, Cs0),
    write_args_to_chars0(As, A, Visited, Settings, Cs1),
    append([Cs0, ",", Cs1], Cs).

extend_variable_list(Type, Vs, VNs0, VNs) :-
    reverse(VNs0, RevVNs0),
    once(extend_variable_list_(Type, Vs, 0, RevVNs0, RevVNs)),
    reverse(RevVNs, VNs).

extend_variable_list_(_, [], _, VNs, VNs).
extend_variable_list_(Type, [V|Vs], N, VNs0, VNs) :-
    element(VNs0, _=V0), '$tcmp'(=, V0, V, _, _), !,
    extend_variable_list_(Type, Vs, N, VNs0, VNs).
extend_variable_list_(Type, [V|Vs], N0, VNs0, VNs) :-
    variable_name(Type, VNs0, N0, N, A),
    extend_variable_list_(Type, Vs, N, [A=V|VNs0], VNs).

variable_name(fabricated, VNs, N0, N, A) :-
    '$nvariable'(fabricated, N0, A),
    unique_name(VNs, A), !,
    '$number_add'(N0, 1, N).
variable_name(numeric, VNs, N0, N, A) :-
    number_chars(N0, Cs),
    atom_chars(A, ['_'|Cs]),
    unique_name(VNs, A), !,
    '$number_add'(N0, 1, N).
variable_name(Type, VNs, N0, N, VN) :-
    '$number_add'(N0, 1, N1),
    variable_name(Type, VNs, N1, N, VN).

unique_name(VNs, A) :-
    element(VNs, A0=_),
    A0 = A, !,
    false.
unique_name(_, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Debugger.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

execute_directive(?-(Goal)) :-
    call(Goal).
execute_directive(?-(_)) :-
    !.
execute_directive(end_of_file) :- !,
    false.

read_execute :-
    '$write_atomic'(user_output, '?- '),
    '$flush_stream'(user_output),
    read_from_stream(user_input, [variables(Vs), variable_names(VNs)], Term),
    execute_query(Term, Vs, VNs).

execute_query(Term, _, _) :-
    variable(Term), !,
    throw(error(instantiation_error, call/1)).
execute_query(end_of_file, _, _) :-
    nl,
    halt.
execute_query([User], _, _) :-
    '$tcmp'(=, User, user, _, _),
    !,
    consult_stream(user_input),
    nl.
execute_query([Path], _, _) :-
    !,
    % execute_query(map(consult, Paths), [], []).
    execute_query(consult(Path), [], []).
execute_query(Term, Vs0, VNs0) :-
    State = s(false, _),
    prepare_execute_cleanup(
        true,
        execute(Term, E, Succeed),
        process(E, Succeed, Last)
    ),
    terms_equations(E, VNs0, Terms, VNs),
    print_terms(Terms, VNs, Cs),
    \+ read_input(State, Last, Cs),
    !.

execute(Goal, E, true) :-
    catch(Goal, E, true).

process(E, Succeed, true) :-
    variable(E),
    variable(Succeed),
    '$write_atomic'(user_output, '   false.\n'),
    '$flush_stream'(user_output).
process(_, _, true).

terms_equations(E, VNs0, Terms, VNs) :-
    variable(E), !,
    % Include new variables of interest, possibly some anonymous variables.
    '$term_variables'(VNs0, InterestVs),

    % Remake equations.
    map(remake_equation, VNs0, Terms0, VNs1),

    % Cyclic terms.
    '$term_cycles'(VNs0, Cs),

    % Extend.
    % extend_variable_list(InterestVs, VNs0, VNs2),
    %% append(InterestVs, Cs, Ts),
    %% extend_variable_list(Ts, VNs0, VNs2),
    %% append(VNs1, VNs2, VNs),
    extend_variable_list(fabricated, InterestVs, VNs0, VNs2),
    append(VNs0, VNs2, VNs3),
    extend_variable_list(numeric, Cs, VNs3, VNs4),
    append(VNs3, VNs5, VNs4),
    map(remake_equation, VNs5, Terms1, VNs6),
    append([VNs1, VNs2, VNs5, VNs6], VNs),

    % Remove duplicated and uninteresting variables.
    append(Terms0, Terms1, Terms2),
    reverse(Terms2, RevTerms),
    seen(RevTerms, [], Terms).
terms_equations(E, _, Terms, VNs) :-
    '$term_variables'(E, Vs),
    '$term_cycles'(E, Cs),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Cs, [], VNs1),
    % Remake equations.
    map(remake_equation, VNs1, Terms0, VNs2),
    append([VNs0, VNs1, VNs2], VNs),
    append(Terms0, [throw(E)], Terms).

remake_equation(A=T, V=T, A=V).

/*
print_terms(Terms, VNs, Cs) :-
    print_goal(Terms, VNs, Cs),
    '$write_atomic'(user_output, '   '),
    map('$write_atomic'(user_output), Cs),
    '$flush_stream'(user_output).

print_goal([], _VNs, "true").
print_goal([Term|Terms], VNs, Cs) :-
    map(print_goal_(VNs, ", "), [Term|Terms], Css),
    append(Css, Cs0),
    append(Cs, ", ", Cs0).

print_goal_(VNs, Append, Term, Cs) :-
    Settings = [variable_names(VNs)],
    once(write_term_to_chars0(Term, Settings, Cs0)),
    % phrase(print_(Term, Settings, [], _, _), Cs0),
    append(Cs0, Append, Cs).
% */

% /*
print_terms(Terms, VNs, [C]) :-
    open_stream_from_chars(
        "   ",
        [read, append],
        [type(text), reposition(false), eof_action(reset)],
        Stream
    ),
    print_goal(Terms, VNs, Stream),
    '$get_char'(Stream, end_of_file), % Reset stream.
    get_last(Stream, C),
    transfer(Stream, user_output),
    '$flush_stream'(user_output),
    '$close_stream'(Stream, false).

print_goal([], _, S) :-
    '$write_atomic'(S, true).
print_goal([Term|Terms], VNs, S) :-
    print_goal_(Terms, Term, VNs, S).

print_goal_([], Term, VNs, S) :-
    write_to_stream(S, [variable_names(VNs),quoted(true),ops(true)], Term).
print_goal_([Term|Terms], Term0, VNs, S) :-
    write_to_stream(S, [variable_names(VNs),quoted(true),ops(true)], Term0),
    '$write_atomic'(S, ', '),
    print_goal_(Terms, Term, VNs, S).

get_last(S, C) :-
    get_char(S, C0),
    get_last_(S, C0, C0, C), !.

get_last_(S, C, end_of_file, C).
get_last_(S, _, C0, C) :-
    get_char(S, C1),
    get_last_(S, C0, C1, C).

transfer(S0, S) :-
    repeat,
    get_char(S0, C),
    write_(S, C),
    !.

write_(_, end_of_file).
write_(S, C) :-
    '$write_atomic'(S, C),
    false.
% */

/*
 * This predicate removes the first equations like `'A'=A` and permutes the
 * second equation if it's the second occurrence of the variable `A`.
 */
% FIXME: Find a better name.
seen([], Eqs, Eqs).
seen([Eq0|Eqs0], Eqs1, Eqs) :-
    seen_helper(Eq0, Eqs0, Eqs1, Eqs2),
    seen(Eqs0, Eqs2, Eqs).

seen_helper(A=V, Eqs0, Eqs1, Eqs) :-
    variable(V),
    occurrences(is_eq(V), Eqs0, N0), !,
    seen_helper2(N0, V, A, Eqs0, Eqs1, Eqs), !.
seen_helper(Eq0, _Eqs0, Eqs1, [Eq0|Eqs1]).

seen_helper2(0, _, _, _, Eqs, Eqs).
seen_helper2(1, V, A, Eqs0, Eqs1, [V=A|Eqs1]) :-
    map('$term_variables', Eqs0, Vss),
    append(Vss, Vs),
    occurrences(seen_eq(=,V), Vs, N1),
    N1 == 1.
seen_helper2(_, V, A, _, Eqs1, [A=V|Eqs1]).

seen_eq(Rel, T0, T1) :-
    '$tcmp'(Rel, T0, T1, _, _).

is_eq(V0, _=V) :-
    '$tcmp'(=, V0, V, _, _).

occurrences(G, Ls, N) :-
    occurrences_(G, Ls, 0, N).

occurrences_(_, [], N, N).
occurrences_(G, [Eq|Eqs], N0, N) :-
    call(G, Eq), !,
    '$number_add'(N0, 1, N1),
    occurrences_(G, Eqs, N1, N).
occurrences_(G, [_|Eqs], N0, N) :-
    occurrences_(G, Eqs, N0, N).

read_input(State, Last, Cs) :-
    '$tcmp'(=, Last, true, _, _), !,
    decision0(Cs),
    '$write_atomic'(user_output, '.\n'),
    '$flush_stream'(user_output).
read_input(State, _, _) :-
    '$arg'(unify, 0, State, true), !,
    '$write_atomic'(user_output, '\n;\n'),
    '$flush_stream'(user_output).
read_input(State, Last, Cs) :-
    catch('$get_char'(user_input, C), E, nl_throw(E)),
    decision(State, C).

nl_throw(E) :-
    nl,
    throw(E).

% Print space if needed to form a valid query.
decision0(Cs) :-
    last(Cs, C),
    element([graphic,backslash], T),
    '$char_type'(C, T),
    '$write_atomic'(user_output, ' '), !.
decision0(_).

decision(State, a) :-
    '$arg'(set, 0, State, true), !,
    '$write_atomic'(user_output, '\n;\n'),
    '$flush_stream'(user_output).
decision(_, C) :-
    element([;, ' ', n], C), !,
    '$write_atomic'(user_output, '\n;\n'),
    '$flush_stream'(user_output).
decision(_, C) :-
    element(['.', end_of_file], C), !,
    '$write_atomic'(user_output, '\n;  ... .\n'),
    '$flush_stream'(user_output),
    false.
decision(State, _) :-
    catch('$get_char'(user_input, C), E, nl_throw(E)),
    decision(State, C).


repl_error(E) :-
    '$term_variables'(E, Vs),
    '$term_cycles'(E, Ds),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Ds, [], VNs1),
    append(VNs0, VNs1, VNs),
    write_term_to_chars0(E, [variable_names(VNs)], Cs),
    '$write_atomic'(user_output, 'caught: '),
    '$flush_stream'(user_output),
    map('$write_atomic'(user_output), Cs), nl,
    '$flush_stream'(user_output).

repl :-
    catch(read_execute, E, repl_error(E)),
    false.
repl :-
    repl.


start :-
    % Settings.
    _ = "The quick brown fox jumps over the lazy dog. ",
    false.
start :-
    repl.

?- start.

% If this can be printed then you are in luck.
?- '$write_atomic'(user_output, 'system_error\n').
