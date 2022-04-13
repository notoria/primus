/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * Operators.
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
 * Control.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

true.

false :-
    fail.

once(G) :-
    call(G), !.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    '$block'(Block),
    catch(G, C, R, Block).

catch(G, C, R, Block) :-
    % Install new block.
    '$b'(NewBlock),
    '$block'(NewBlock),
    call(G),
    end_block(Block, NewBlock).
catch(G, C, R, Block) :-
    '$block'(Block), % Reset.
    '$ball'(Ball),
    found_ball(Ball, C, R).

found_ball(Ball, Ball, R) :-
    !,
    '$erase_ball',
    call(R).
found_ball(_, _, _) :-
    unwind_stack.

end_block(Block, NewBlock) :-
    '$clean_block'(NewBlock),
    '$block'(Block). % Reset.
end_block(Block, NewBlock) :-
    '$block'(NewBlock), % Reset.
    false.

unwind_stack :-
    '$block'(Block),
    % '$non_zero'(Block),
    '$b'(Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    var(Ball), !,
    throw(error(instantiation_error, throw/1)).
throw(Ball) :-
    '$ball'(Ball),
    unwind_stack.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * Built-In.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

=(A, A).

\=(A, A) :-
    !, false.
\=(_, _).

\+(G) :-
    call(G), !,
    false.
\+(_).

=..(Term, Ls) :-
    '$univ'(Term, Ls).

arg(N, F, A) :-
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

number_chars(A, Cs) :-
    '$number_chars'(A, Cs).

flush_output(S) :-
    '$flush_stream'(S).

write(A) :-
    '$write_atomic'(user_output, A).
    % flush_output(user_output).

nl :-
    '$write_atomic'(user_output, '\n').

term_variables(T, Vs) :-
    '$term_variables'(T, Vs).

subsumes_term(General, Specific) :-
   \+ \+ (
        term_variables(Specific, SVs0),
        General = Specific,
        term_variables(SVs0, SVs1),
        SVs0 == SVs1
   ).

repeat.
repeat :-
    repeat.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * Temporary.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

quoted(Cs0, _) :-
    var(Cs0),
    throw(error(instantiation_error, quoted/2)).
quoted(Cs0, Cs) :-
    quoted_(Cs0, Cs), !.

quoted_(Cs, Cs) :-
    member(Cs, ["[]", "{}", "!", ";"]).
quoted_(Cs0, Cs) :-
    member(C, Cs0), \+ char_type(C, graphic_token),
    % Handle single quote, layout, escape character.
    maplist('$char_chars', Cs0, Css),
    append(Css, Cs1),
    Cs0 \= Cs1,
    append(["'", Cs1, "'"], Cs).
quoted_(Cs0, Cs) :-
    Cs0 = [C|_],
    member(T, [numeric, upper]),
    char_type(C, T),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(Cs0, [".", ""]),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(Cs0, [['_'|_], [/, *|_]]),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(C, Cs0),
    member(T, [solo, layout]),
    char_type(C, T),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(C, Cs0),
    member(C, ",\"%`"),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs0, Cs) :-
    member(C0, Cs0),
    char_type(C0, alphanumeric),
    member(C1, Cs0),
    char_type(C1, graphic_token),
    append(["'", Cs0, "'"], Cs).
quoted_(Cs, Cs).

% `write_canonical_to_chars/3`?
write_term_to_chars0(Term, Settings, Cs) :-
    write_term_to_chars0(Term, [], Settings, Cs).

write_term_to_chars0(Term, _Visited, Settings, Cs) :-
    var(Term), !,
    member(variable_names(VNs), Settings),
    member(A=V, VNs),
    V == Term,
    atom_chars(A, Cs), !.
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    number(Term), !,
    number_chars(Term, Cs).
write_term_to_chars0(Term, _Visited, _Settings, Cs) :-
    atom(Term), !,
    atom_chars(Term, Cs0),
    quoted(Cs0, Cs).
write_term_to_chars0(Term, Visited, Settings, Cs) :-
    member(Term0, Visited), Term0 == Term, !,
    member(variable_names(VNs), Settings),
    member(A=V, VNs),
    V == Term,
    atom_chars(A, Cs), !.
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

write_to_stream(Stream, Options0, Term) :-
    reverse(
        [variable_names([]), quoted(true), ops(false)|Options0],
        Options
    ),
    member(variable_names(VNs0), Options),
    member(quoted(Q), Options),
    member(ops(I), Options), !,
    '$term_variables'(Term, Vs),
    '$term_cycles'(Term, Cs),
    extend_variable_list(fabricated, Vs, VNs0, VNs1),
    extend_variable_list(numeric, Cs, VNs1, VNs), !,
    catch(
        '$write_to_stream'(Stream, VNs, Q, I, Term),
        error(E, _),
        throw(error(E, write_to_stream/3))
    ).

get_single_char(C) :-
    nonvar(C),
    \+ atom_length(C, 1),
    throw(error(type_error(character, C), get_single_char/2)).
get_single_char(C) :-
    '$get_single_char'(user_input, C).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * List.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

append([], []).
append([Ls0|Lss], Ls) :-
    append(Ls0, Ls1, Ls),
    append(Lss, Ls1).

append([], As, As).
append([A|As], Bs, [A|Cs]) :-
    append(As, Bs, Cs).

maplist(_, []).
maplist(G, [A|As]) :-
    call(G, A),
    maplist(G, As).

maplist(_, [], []).
maplist(G, [A|As], [B|Bs]) :-
    call(G, A, B),
    maplist(G, As, Bs).

maplist(_, [], [], []).
maplist(G, [A|As], [B|Bs], [C|Cs]) :-
    call(G, A, B, C),
    maplist(G, As, Bs, Cs).

member(X, [X|_]).
member(X, [_|Xs]) :-
    member(X, Xs).

reverse(As0, As) :-
    same_length(As0, As),
    reverse(As0, [], As).

reverse([], As, As).
reverse([A|As0], As1, As) :-
    reverse(As0, [A|As1], As).

same_length([], []).
same_length([_|As], [_|Bs]) :-
    same_length(As, Bs).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * charsio.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

char_code(A, C) :-
    '$char_code'(A, C).

char_type(C, T) :-
    '$char_type'(C, T).

extend_variable_list(Type, Vs, VNs0, VNs) :-
    reverse(VNs0, RevVNs0),
    once(extend_variable_list_(Type, Vs, 0, RevVNs0, RevVNs)),
    reverse(RevVNs, VNs).

extend_variable_list_(_, [], _, VNs, VNs).
extend_variable_list_(Type, [V|Vs], N, VNs0, VNs) :-
    member(_=V0, VNs0), V0 == V, !,
    extend_variable_list_(Type, Vs, N, VNs0, VNs).
extend_variable_list_(Type, [V|Vs], N0, VNs0, VNs) :-
    variable_name(Type, VNs0, N0, N, A),
    extend_variable_list_(Type, Vs, N, [A=V|VNs0], VNs).

variable_name(fabricated, VNs, N0, N, A) :-
    '$nvariable'(fabricated, N0, A),
    unique_name(VNs, A), !,
    '$add'(N0, 1, N).
variable_name(numeric, VNs, N0, N, A) :-
    number_chars(N0, Cs),
    atom_chars(A, ['_'|Cs]),
    unique_name(VNs, A), !,
    '$add'(N0, 1, N).
variable_name(Type, VNs, N0, N, VN) :-
    '$add'(N0, 1, N1),
    variable_name(Type, VNs, N1, N, VN).

unique_name(VNs, A) :-
    member(A0=_, VNs),
    A0 = A, !,
    false.
unique_name(_, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
 * Top-Level.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fake_setup_call_cleanup_(S, G, C, B0) :-
    once(S),
    '$b'(B),
    call(G),
    '$b'(LastestB),
    cleanup(B, LastestB, C),
    fake_unknown(B, LastestB, B0).
fake_setup_call_cleanup_(_, _, C, B0) :-
    !,
    '$b'(B),
    cleanup(B, B, C),
    false. % Continue failing.
fake_setup_call_cleanup(S, G, C) :-
    '$b'(B),
    fake_setup_call_cleanup_(S, G, C, B).

fake_unknown(B, B, B0) :-
    '$b'(B0), !. % '$exec'(!).
    % true.
fake_unknown(_, _, _).

cleanup(B, B, C) :-
    call(C), !.
cleanup(_, _, _).

read_from_stream(Stream, Options0, Term) :-
    reverse(
        [variables(_), variable_names(_), singletons(_)|Options0],
        Options
    ),
    member(variables(Vs), Options),
    member(variable_names(VNs), Options),
    member(singletons(Ss), Options), !,

    catch(
        '$read_from_stream'(Stream, Term, Vs, VNs, Ss),
        error(E, _),
        throw(error(E, read_from_stream/3))
    ).

execute_directive(?-(Goal)) :-
    call(Goal).
execute_directive(?-(_)) :-
    !.
execute_directive(end_of_file) :- !,
    false.

consult_stream(Stream) :-
    repeat,
    '$compile_from_stream'(Stream, Term),
    \+ execute_directive(Term),
    !.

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

consult(Path) :-
    var(Path),
    throw(error(instantiation_error, consult/1)).
consult(Path) :-
    atom(Path),
    catch(
        '$open_stream_from_file'(Path, read, text, false, eof_code, _, S),
        error(existence_error(source_sink, _), _),
        false
    ),
    consult_stream(S), !,
    '$close_stream'(S, _).
consult(Path0) :-
    atom(Path0),
    atom_chars(Path0, PathCs0),
    \+ append(_, ".pl", PathCs0),
    append(PathCs0, ".pl", PathCs),
    atom_chars(Path, PathCs),
    catch(
        '$open_stream_from_file'(Path, read, text, false, eof_code, _, S),
        error(E, _),
        throw(error(E, consult/1))
    ),
    consult_stream(S), !,
    '$close_stream'(S, _).

read_execute :-
    write('?- '),
    flush_output(user_output),
    read_from_stream(
        user_input,
        [variables(Vs), variable_names(VNs)],
        Term
    ),
    execute_query(Term, Vs, VNs).

execute_query(Term, _, _) :-
    var(Term), !,
    throw(error(instantiation_error, repl/0)).
execute_query(end_of_file, _, _) :-
    nl,
    halt.
execute_query([User], _, _) :-
    User == user,
    !,
    consult_stream(user_input),
    nl.
execute_query([Path], _, _) :-
    !,
    execute_query(consult(Path), [], []).
execute_query(Term, Vs0, VNs0) :-
    fake_setup_call_cleanup(
        true,
        execute(Term, E, Succeed, NoError),
        fake_clean(NoError, Succeed, Last)
    ),
    throw_error(E),
    terms_equations(VNs0, Terms, VNs),
    \+ print_and_read_input_if_not_last(Last, Terms, VNs),
    !.

fake_clean(NoError, Succeed, Last) :-
    NoError \== false,
    Succeed \== true, !,
    write('   false.\n'),
    flush_output(user_output).
fake_clean(_NoError, _Succeed, true).

execute(Term, E, Succeed, NoError) :-
    catch(Term, E, true),
    once(result(E, Succeed, NoError)).

result(E, true, _) :-
    var(E).
result(E, _, false) :-
    nonvar(E).

throw_error(E) :-
    nonvar(E), !,
    throw(E).
throw_error(E) :-
    var(E), !.

print_and_read_input_if_not_last(Last, Terms, VNs) :-
    print_goal(Terms, VNs, Cs),
    write('   '),
    maplist(write, Cs),
    flush_output(user_output),
    decision0(Last, Cs).

decision0(Last, Cs) :-
    Last == true, !,
    decision1(Cs),
    write('.\n'),
    flush_output(user_output).
decision0(Last, Cs) :-
    catch(get_single_char(C), E, nl_throw(E)),
    decision(C).

nl_throw(E) :-
    nl,
    throw(E).

decision1(Cs) :-
    list_last(Cs, C),
    char_type(C, graphic_token),
    write(' '), !.
decision1(_).

decision(C) :-
    member(C, [;, ' ', n]), !,
    write('\n;\n'),
    flush_output(user_output).
decision(C) :-
    member(C, ['\n', .]), !,
    write('\n;  ...\n'),
    flush_output(user_output),
    false.
decision(_) :-
    catch(get_single_char(C), E, nl_throw(E)),
    decision(C).

terms_equations(VNs0, Terms, VNs) :-
    % Include new variables of interest, possibly some anonymous variables.
    term_variables(VNs0, InterestVs),

    % Remake equations.
    maplist(remake_equation, VNs0, Terms0, VNs1),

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
    maplist(remake_equation, VNs5, Terms1, VNs6),
    append([VNs1, VNs2, VNs5, VNs6], VNs),

    % Remove duplicated and uninteresting variables.
    append(Terms0, Terms1, Terms2),
    reverse(Terms2, RevTerms),
    seen(RevTerms, [], Terms).

remake_equation(N=T, V=T, N=V).

print_goal([], _VNs, "true").
print_goal([Term|Terms], VNs, Cs) :-
    maplist(print_goal_(VNs, 20, ", "), [Term|Terms], Css),
    append(Css, Cs0),
    append(Cs, ", ", Cs0).

print_goal_(VNs, Ma0xDepth, Append, Term, Cs) :-
    Settings = [variable_names(VNs), max_depth(MaxDepth)],
    % write_term_to_chars(Term, [quoted(true)|Settings], Cs0), % Not good enough for REPL.
    once(write_term_to_chars0(Term, Settings, Cs0)), % Not good enough for REPL.
    % phrase(print_(Term, Settings, [], _, _), Cs0),
    append(Cs0, Append, Cs).

/*
 * This predicate removes the first equations like `'A'=A` and permutes the
 * second equation if it's the second occurrence of the variable `A`.
 */
% FIXME: Find a better name.
seen([], Eqs, Eqs).
seen([Eq0|Eqs0], Eqs1, Eqs) :-
    seen_helper(Eq0, Eqs0, Eqs1, Eqs2),
    seen(Eqs0, Eqs2, Eqs).

seen_helper(A = V, Eqs0, Eqs1, Eqs) :-
    var(V),
    occurrences(is_eq(V), Eqs0, N0), !,
    seen_helper2(N0, V, A, Eqs0, Eqs1, Eqs), !.

seen_helper(Eq0, _Eqs0, Eqs1, [Eq0|Eqs1]).

seen_helper2(0, _, _, _, Eqs, Eqs).
seen_helper2(1, V, A, Eqs0, Eqs1, [V = A|Eqs1]) :-
        maplist(term_variables, Eqs0, Vss),
        append(Vss, Vs),
        occurrences(==(V), Vs, N1),
        N1 == 1.
seen_helper2(_, V, A, _, Eqs1, [A = V|Eqs1]).

is_eq(V0, _ = V) :-
    V0 == V.

occurrences(G, Ls, N) :-
    occurrences_(G, Ls, 0, N).

occurrences_(_, [], N, N).
occurrences_(G, [Eq|Eqs], N0, N) :-
    call(G, Eq), !,
    '$add'(N0, 1, N1),
    occurrences_(G, Eqs, N1, N).
occurrences_(G, [_|Eqs], N0, N) :-
    occurrences_(G, Eqs, N0, N).

list_last([L0|Ls], L) :-
    list_last(Ls, L0, L).

list_last([], L, L).
list_last([L0|Ls], _, L) :-
    list_last(Ls, L0, L).


repl_error(E) :-
    write('caught: '),
    flush_output(user_output),
    term_variables(E, Vs),
    '$term_cycles'(E, Ds),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Ds, [], VNs1),
    append(VNs0, VNs1, VNs),
    write_term_to_chars0(E, [variable_names(VNs)], Cs),
    maplist(write, Cs), nl,
    flush_output(user_output).

repl :-
    catch(read_execute, E, repl_error(E)),
    false.
repl :-
    repl.


start :-
    /*
    Is = [control(allocate(2))|Is8],
    Is8 = [cut(get_level(y(1)))|Is7],

    Is7 = [get(variable(y(0)), x(1))|Is6],

    Is6 = [control(call('$exec'/1))|Is5],
    Is5 = [cut(set_level(y(1)))|Is4],

    Is4 = [put(value(y(0)), x(0))|Is3],
    Is3 = [control(call('$exec'/1))|Is2],
    Is2 = [cut(set_level(y(1)))|Is1],

    Is1 = [control(deallocate)|Is0],
    Is0 = [control(proceed)],
    '$assemble'((',')/2, Is),
    % */

    % /*
    '$assemble'((',')/2, [
        control(allocate(2)),
        cut(get_level(y(1))),

        get(variable(y(0)), x(1)),

        control(call('$exec'/1, 2)),
        cut(set_level(y(1))),

        put(value(y(0)), x(0)),
        control(call('$exec'/1, 2)),
        cut(set_level(y(1))), % Is this right?

        control(deallocate),
        control(proceed)
    ]),
    % */

    '$assemble'(!/0, [cut(neck), control(proceed)]),

    /*
    Js = [control(allocate(2))|Js6],
    Js6 = [cut(get_level(y(1)))|Js5],
    Js5 = [get(variable(y(0)), x(1))|Js4],
    Js4 = [control(call(once/1))|Js3],
    Js3 = [put(value(y(0)), x(0))|Js2],
    Js2 = [cut(set_level(y(1)))|Js1],
    Js1 = [control(deallocate)|Js0],
    Js0 = [control(execute('$exec'/1))],
    '$assemble'((->)/2, Js),
    % */

    % /*
    '$assemble'((->)/2, [
        control(allocate(2)),
        cut(get_level(y(1))),
        get(variable(y(0)), x(1)),
        control(call(once/1, 2)),
        put(value(y(0)), x(0)),
        cut(set_level(y(1))),
        control(deallocate),
        control(execute('$exec'/1))
    ]),
    % */

    /*
    Ks = [choice(try_me_else(14))|Ks19],
    Ks19 = [control(allocate(3))|Ks18],
    Ks18 = [cut(get_level(y(2)))|Ks17],
    Ks17 = [get(structure((->)/2), x(0))|Ks16],
    Ks16 = [unify(variable(x(0)))|Ks15],
    Ks15 = [unify(variable(y(0)))|Ks14],
    Ks14 = [get(variable(y(1)), x(2))|Ks13],
    Ks13 = [control(call(once/1))|Ks12],
    Ks12 = [cut(cut(y(2)))|Ks11],
    Ks11 = [cut(set_level(y(1)))|Ks10],
    Ks10 = [put(value(y(0)), x(0))|Ks9],
    Ks9 = [control(call('$exec'/1))|Ks8],
    Ks8 = [control(deallocate)|Ks7],
    Ks7 = [control(proceed)|Ks6],

    Ks6 = [choice(retry_me_else(3))|Ks5],
    Ks5 = [cut(set_level(x(2)))|Ks4],
    Ks4 = [control(execute('$exec'/1))|Ks3],

    Ks3 = [choice(trust_me)|Ks2],
    Ks2 = [cut(set_level(x(2)))|Ks1],
    Ks1 = [put(value(x(1)), x(0))|Ks0],
    Ks0 = [control(execute('$exec'/1))],
    '$assemble'((;)/2, Ks),
    % */

    % /*
    '$assemble'((;)/2, [
        choice(try_me_else(14)),
        control(allocate(3)),
        cut(get_level(y(2))),
        get(structure((->)/2), x(0)),
        unify(variable(x(0))),
        unify(variable(y(0))),
        get(variable(y(1)), x(2)), % Store B0.
        control(call(once/1, 3)),
        cut(cut(y(2))),
        cut(set_level(y(1))),
        put(value(y(0)), x(0)),
        control(call('$exec'/1, 0)),
        control(deallocate),
        control(proceed),

        choice(retry_me_else(3)),
        cut(set_level(x(2))),
        control(execute('$exec'/1)),

        choice(trust_me),
        cut(set_level(x(2))),
        put(value(x(1)), x(0)),
        control(execute('$exec'/1))
    ]),
    % */

    % _ = "The quick brown fox jumps over the lazy dog. ",
    repl.

?- start.
