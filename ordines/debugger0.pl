extend_variable_list(Type, Vs, VNs0, VNs) :-
    '$list_reversed'(VNs0, RevVNs0),
    once(extend_variable_list_(Type, Vs, 0, RevVNs0, RevVNs)),
    '$list_reversed'(RevVNs, VNs).

extend_variable_list_(_, [], _, VNs, VNs).
extend_variable_list_(Type, [V|Vs], N, VNs0, VNs) :-
    '$list_element'(VNs0, _=V0), '$tcmp'(=, V0, V, _, _), !,
    extend_variable_list_(Type, Vs, N, VNs0, VNs).
extend_variable_list_(Type, [V|Vs], N0, VNs0, VNs) :-
    variable_name(Type, VNs0, N0, N, A),
    extend_variable_list_(Type, Vs, N, [A=V|VNs0], VNs).

variable_name(fabricated, VNs, N0, N, A) :-
    '$nvariable'(fabricated, N0, A),
    unique_name(VNs, A), !,
    '$number_add'(1, N0, N).
variable_name(numeric, VNs, N0, N, A) :-
    number_chars(N0, Cs),
    atom_chars(A, ['_'|Cs]),
    unique_name(VNs, A), !,
    '$number_add'(1, N0, N).
variable_name(Type, VNs, N0, N, VN) :-
    '$number_add'(1, N0, N1),
    variable_name(Type, VNs, N1, N, VN).

unique_name(VNs, A) :-
    '$list_element'(VNs, A0=_),
    A0 = A, !,
    false.
unique_name(_, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Debugger.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$reset_input'(S) :-
    '$stream_eos'(S, false, at),
    '$get_char'(S, _),
    false.
'$reset_input'(_).

'$output_newline'(Si, So) :-
    \+ '$stream_eos'(Si, true, not),
    '$write_atomic'(So, '\n'),
    '$flush_stream'(So),
    false.
'$output_newline'(_, _).

'$read_execute_print'(Si, So) :-
    '$write_atomic'(So, '?- '),
    '$flush_stream'(So),
    '$reset_input'(Si),
    read_from_stream(Si, [variables(Vs),variable_names(VNs)], Term),
    '$output_newline'(Si, So),
    '$execute_print'(Si, So, Term, Vs, VNs).

'$execute_print'(Si, So, Term, _, _) :-
    '$variable'(Term), !,
    throw(error(instantiation_error,call/1)).
'$execute_print'(Si, So, end_of_file, _, _) :-
    halt.
'$execute_print'(Si, So, [User], _, _) :-
    '$tcmp'(=, User, user, _, _),
    !,
    consult_from_stream(Si),
    nl(So).
'$execute_print'(Si, So, [Path], _, _) :-
    !,
    % '$execute_print'('$list_map'(consult, Paths), [], []).
    '$execute_print'(Si, So, consult(Path), [], []).
'$execute_print'(Si, So, Term, Vs0, VNs0) :-
    State = s(false,_),
    prepare_execute_cleanup(
        true,
        '$execute'(Term, E, Succeed),
        '$post_execute'(So, E, Succeed, Last)
    ),
    '$terms_equations'(E, VNs0, Terms, VNs),
    '$print_terms'(So, Terms, VNs, Cs),
    \+ '$read_key'(Si, So, State, Last, Cs),
    !.

'$execute'(Goal, E, true) :-
    catch('$call'(Goal), E, true).

'$call'(Goal) :-
    '$trace',
    call(Goal).

'$post_execute'(So, E, Succeed, true) :-
    '$variable'(E),
    '$variable'(Succeed),
    '$write_atomic'(So, '   false.\n'),
    '$flush_stream'(So).
'$post_execute'(_, _, _, true).

'$terms_equations'(E, VNs0, Terms, VNs) :-
    '$variable'(E), !,
    % Include new variables of interest, possibly some anonymous variables.
    '$term_variables'(VNs0, InterestVs),

    % Remake equations.
    '$list_map'('$remake_equation', VNs0, Terms0, VNs1),

    % Cyclic terms.
    '$term_cycles'(VNs0, Cs),

    % Extend.
    % extend_variable_list(InterestVs, VNs0, VNs2),
    %% '$list_append'(InterestVs, Cs, Ts),
    %% extend_variable_list(Ts, VNs0, VNs2),
    %% '$list_append'(VNs1, VNs2, VNs),
    extend_variable_list(fabricated, InterestVs, VNs0, VNs2),
    '$list_append'(VNs0, VNs2, VNs3),
    extend_variable_list(numeric, Cs, VNs3, VNs4),
    '$list_append'(VNs3, VNs5, VNs4),
    '$list_map'('$remake_equation', VNs5, Terms1, VNs6),
    '$list_append'([VNs1,VNs2,VNs5,VNs6], VNs),

    % Remove duplicated and uninteresting variables.
    '$list_append'(Terms0, Terms1, Terms2),
    '$list_reversed'(Terms2, RevTerms),
    seen(RevTerms, [], Terms).
'$terms_equations'(E, _, Terms, VNs) :-
    '$term_variables'(E, Vs),
    '$term_cycles'(E, Cs),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Cs, [], VNs1),
    % Remake equations.
    '$list_map'('$remake_equation', VNs1, Terms0, VNs2),
    '$list_append'([VNs0,VNs1,VNs2], VNs),
    '$list_append'(Terms0, [throw(E)], Terms).

'$remake_equation'(A=T, V=T, A=V).

/*
print_terms(Terms, VNs, Cs) :-
    print_goal(Terms, VNs, Cs),
    '$write_atomic'(user_output, '   '),
    '$list_map'('$write_atomic'(user_output), Cs),
    '$flush_stream'(user_output).

print_goal([], _VNs, "true").
print_goal([Term|Terms], VNs, Cs) :-
    '$list_map'(print_goal_(VNs, ", "), [Term|Terms], Css),
    '$list_append'(Css, Cs0),
    '$list_append'(Cs, ", ", Cs0).

print_goal_(VNs, Append, Term, Cs) :-
    Settings = [variable_names(VNs)],
    once(write_term_to_chars0(Term, Settings, Cs0)),
    % phrase(print_(Term, Settings, [], _, _), Cs0),
    '$list_append'(Cs0, Append, Cs).
% */

% /*
'$print_terms'(So, Terms, VNs, [C]) :-
    open_stream_from_chars(
        "   ",
        [read,append],
        [type(text),reposition(false),eof_action(reset)],
        Stream
    ),
    '$print_goal'(Terms, VNs, Stream),
    '$get_char'(Stream, end_of_file), % Reset stream.
    '$get_last'(Stream, C),
    '$transfer'(Stream, So),
    '$flush_stream'(So),
    '$close_stream'(Stream, false).

% print_terms_(Stream, Terms, VNs, [C]) :-
%     print_goal(Terms, VNs, Stream),
%     '$get_char'(Stream, end_of_file), % Reset stream.
%     get_last(Stream, C),
%     transfer(Stream, user_output),
%     '$flush_stream'(user_output).

'$print_goal'([], _, S) :-
    '$write_atomic'(S, true).
'$print_goal'([Term|Terms], VNs, S) :-
    '$print_goal_'(Terms, Term, VNs, S).

'$print_goal_'([], Term, VNs, S) :-
    write_to_stream(S, [variable_names(VNs),quoted(true),ops(true)], Term).
'$print_goal_'([Term|Terms], Term0, VNs, S) :-
    write_to_stream(S, [variable_names(VNs),quoted(true),ops(true)], Term0),
    '$write_atomic'(S, ', '),
    '$print_goal_'(Terms, Term, VNs, S).

'$get_last'(S, C) :-
    '$get_char'(S, C0),
    '$get_last'(S, C0, C0, C), !.

'$get_last'(S, C, end_of_file, C).
'$get_last'(S, _, C0, C) :-
    '$get_char'(S, C1),
    '$get_last'(S, C0, C1, C).

% Transfer chars within stream.
'$transfer'(S0, S) :-
    '$get_char'(S0, C),
    '$transfer'(C, S0, S), !.

'$transfer'(end_of_file, S0, S).
'$transfer'(C0, S0, S) :-
    '$write_atomic'(S, C0),
    '$get_char'(S0, C),
    '$transfer'(C, S0, S).

% '$transfer'(S0, S) :-
%     repeat,
%     '$get_char'(S0, C),
%     '$write_'(S, C),
%     !.
% 
% '$write_'(_, end_of_file).
% '$write_'(S, C) :-
%     '$write_atomic'(S, C),
%     false.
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
    '$variable'(V),
    occurrences(is_eq(V), Eqs0, N0), !,
    seen_helper2(N0, V, A, Eqs0, Eqs1, Eqs), !.
seen_helper(Eq0, _Eqs0, Eqs1, [Eq0|Eqs1]).

seen_helper2(0, _, _, _, Eqs, Eqs).
seen_helper2(1, V, A, Eqs0, Eqs1, [V=A|Eqs1]) :-
    '$list_map'('$term_variables', Eqs0, Vss),
    '$list_append'(Vss, Vs),
    occurrences(seen_eq(=,V), Vs, N1),
    N1 == 1.
seen_helper2(_, V, A, _, Eqs1, [A=V|Eqs1]).

seen_eq(Rel, T0, T) :-
    '$tcmp'(Rel, T0, T, _, _).

is_eq(V0, _=V) :-
    '$tcmp'(=, V0, V, _, _).

occurrences(G, Ls, N) :-
    occurrences_(G, Ls, 0, N).

occurrences_(_, [], N, N).
occurrences_(G, [Eq|Eqs], N0, N) :-
    call(G, Eq), !,
    '$number_add'(1, N0, N1),
    occurrences_(G, Eqs, N1, N).
occurrences_(G, [_|Eqs], N0, N) :-
    occurrences_(G, Eqs, N0, N).

'$read_key'(Si, So, State, Last, Cs) :-
    '$tcmp'(=, Last, true, _, _), !,
    '$decision0'(So, Cs),
    '$write_atomic'(So, '.\n'),
    '$flush_stream'(So).
'$read_key'(Si, So, State, _, _) :-
    '$arg'(unify, 0, State, true), !,
    '$write_atomic'(So, '\n;\n'),
    '$flush_stream'(So).
'$read_key'(Si, So, State, Last, Cs) :-
    catch('$get_char'(Si, C), E, '$nl_throw'(So, E)),
    '$decision'(Si, So, State, C).

'$nl_throw'(So, E) :-
    nl(So),
    '$flush_stream'(So),
    throw(E).

% Print space if needed to form a valid query.
'$decision0'(So, Cs) :-
    '$list_last'(Cs, C),
    '$list_element'([graphic,backslash], T),
    '$char_type'(C, T),
    '$write_atomic'(So, ' '), !.
'$decision0'(_, _).

'$decision'(Si, So, State, a) :-
    '$arg'(set, 0, State, true), !,
    '$write_atomic'(So, '\n;\n'),
    '$flush_stream'(So).
'$decision'(Si, So, _, C) :-
    '$list_element'([;,' ',n], C), !,
    '$write_atomic'(So, '\n;\n'),
    '$flush_stream'(So).
'$decision'(Si, So, _, C) :-
    '$list_element'([.,end_of_file], C), !,
    '$write_atomic'(So, '\n;  ... .\n'),
    '$flush_stream'(So),
    false.
'$decision'(Si, So, State, _) :-
    catch('$get_char'(Si, C), E, '$nl_throw'(So, E)),
    '$decision'(Si, So, State, C).


'$repl_error'(S, E) :-
    '$term_variables'(E, Vs),
    '$term_cycles'(E, Ds),
    extend_variable_list(fabricated, Vs, [], VNs0),
    extend_variable_list(numeric, Ds, [], VNs1),
    '$list_append'(VNs0, VNs1, VNs),
    write_term_to_chars0(E, [variable_names(VNs)], Cs),
    '$write_atomic'(S, 'caught: '),
    '$flush_stream'(S),
    '$list_map'('$write_atomic'(S), Cs), nl(S),
    '$flush_stream'(S).

'$repl'(Si, So, Se) :-
    catch('$read_execute_print'(Si, So), E, '$repl_error'(Se, E)),
    false.
'$repl'(Si, So, Se) :-
    '$repl'(Si, So, Se).


'$modules_goals_debugger'([], Ms, Ms, Gs, Gs, Ds, Ds).
'$modules_goals_debugger'(["--"|_], Ms0, Ms, Gs0, Gs, Ds0, Ds) :-
    '$modules_goals_debugger'([], Ms0, Ms, Gs0, Gs, Ds0, Ds).
'$modules_goals_debugger'(["-g",Cs0|Args], Ms0, Ms, [G|Gs0], Gs, Ds0, Ds) :-
    '$list_append'(Cs0, " .", Cs),
    read_from_chars(Cs, [], G),
    '$modules_goals_debugger'(Args, Ms0, Ms, Gs0, Gs, Ds0, Ds).
'$modules_goals_debugger'(["-t",Cs0|Args], Ms0, Ms, Gs0, Gs, [D|Ds0], Ds) :-
    '$list_append'(Cs0, " .", Cs),
    read_from_chars(Cs, [], D),
    '$modules_goals_debugger'(Args, Ms0, Ms, Gs0, Gs, Ds0, Ds).
'$modules_goals_debugger'([Cs|Args], [consult(A)|Ms0], Ms, Gs0, Gs, Ds0, Ds) :-
    atom_chars(A, Cs),
    '$modules_goals_debugger'(Args, Ms0, Ms, Gs0, Gs, Ds0, Ds).

'$execute_goal'(S, G) :-
    catch('$call'(G), E, '$print_error'(S, G, E)),
    false.
'$execute_goal'(_, _).

'$print_error'(S, G, E) :-
    '$print_terms'(S, [G+E], [], Cs),
    '$decision0'(S, Cs),
    % write_to_stream(S, [quoted(true),ops(true)], G+E),
    '$write_atomic'(S, '.\n'),
        % '$write_atomic'(S, 'The goal '''),
        % write_to_stream(S, [quoted(true),ops(true)], G),
        % '$write_atomic'(S, ''' throws '''),
        % write_to_stream(S, [quoted(true),ops(true)], E),
        % '$write_atomic'(S, '''.\n'),
    '$flush_stream'(S).

'$start' :-
    % Settings.
    _ = "The quick brown fox jumps over the lazy dog. ",
    false.
'$start' :-
    '$stream_alias'(Si, user_input),
    '$stream_alias'(So, user_output),
    '$stream_alias'(Se, user_error),
    '$args'([_|Args]),
    '$modules_goals_debugger'(Args, Goals, Goals0, Goals0, [], Debuggers, []),
    '$list_map'('$execute_goal'(Se), Goals),
    '$list_append'(Debuggers, ['$repl'(Si,So,Se)], [Debugger|_]), !,
    prepare_execute_cleanup(true, '$call'(Debugger), '$halt'(1)).

?- '$start'.

% If this can be printed then you are in luck.
?- '$write_atomic'(stream(2), 'system_error.\n').
