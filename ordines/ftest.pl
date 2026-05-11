?- '$op'(400, yfx, /).

true.

false :-
    fail.

once(G) :-
    call(G), !.

% call(G) :-
%     '$call'(G).

?- '$op'(900, fy, \+).
\+(G) :-
    call(G), !,
    false.
\+(_).

callable(G) :-
    var(G), !,
    throw(error(instantiation_error, call/1)).
callable(G) :-
    atom(G), !.
callable(G) :-
    compound(G), !.
callable(G) :-
    throw(error(type_error(callable, G), call/1)).


?- '$op'(1100, xfy, ;).
?- '$op'(1050, xfy, ->).
?- '$op'(700, xfx, =).
?- '$op'(700, xfx, ==).
?- '$op'(700, xfx, \==).
=(A, A).

catch(G, C, R) :-
    '$block'(Block),
    catch(G, C, R, Block).

catch(G, C, R, Block) :-
    % Install new block.
    '$b'(NewBlock),
    '$block'(NewBlock),
    % '$print'('catch/4: '),
    % '$print'(NewBlock),
    % '$print'('\n'),
    call(G),
    end_block(Block, NewBlock).
catch(G, C, R, Block) :-
    '$block'(Block), % Reset.
    '$ball'(Ball),
    % unwind_protect(ball(Ball), Block), % The binding from setup is lost.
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
    '$block'(Block), % Reset.
    false.

unwind_stack :-
    '$block'(Block),
    '$ball'(Ball),
    unwind_protect(ball(Ball), Block),
    % '$block'(Block),
    % '$non_zero'(Block),
    '$b'(Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    var(Ball), !,
    throw(error(instantiation_error, throw/1)).
throw(Ball) :-
    % ball(Ball0, Ball),
    '$ball'(Ball),
    unwind_stack.

% ball(Ball0, Ball) :-
%     var(Ball0), !,
%     Ball = error(instantiation_error, throw/1).
% ball(Ball, Ball).


handle_new_error(E) :-
    \+ '$ball'(_), % No error.
    nonvar(E), !,
    throw(E).
handle_new_error(_).

unwind_protect :-
    '$b0'(B0),
    unwind_protect(B0, none), !.

unwind_protect(none, B0) :-
    '$pop_cleaner'(B0, C), !,
    catch(clean(C), E, true),
    ball(E, Ball),
    unwind_protect(Ball, B0).
% unwind_protect(new_ball(Ball), B0) :-
%     '$pop_cleaner'(B0, C), !,
%     catch(clean(C), _, true),
%     unwind_protect(new_ball(Ball), B0).
unwind_protect(ball(Ball), B0) :-
    '$pop_cleaner'(B0, C), !,
    catch(clean(C), _, '$ball'(Ball)),
    unwind_protect(ball(Ball), B0).
% unwind_protect(_, B0).
unwind_protect(none, B0).
unwind_protect(ball(Ball), B0) :-
    '$ball'(Ball).
% unwind_protect(new_ball(Ball), B0) :-
%     throw(Ball).

ball(Ball, none) :-
    var(Ball), !.
ball(Ball, new_ball(Ball)).

has_ball(none) :-
    \+ '$ball'(_).
has_ball(ball(Ball)) :-
    '$ball'(Ball).

unwind_protect(B0) :-
    '$ball'(Ball),
    '$pop_cleaner'(B0, C), !, % B0 is required.
    '$print'(Ball),
    catch(clean(C), _, ('$ball'(Ball), true)), % The error handling should work.
    unwind_protect(B0).
unwind_protect(B0) :-
    \+ '$ball'(_),
    '$pop_cleaner'(B0, C), !, % B0 is required.
    % clean(C),
    % catch(clean(C), E, throw(E)),
    catch(clean(C), E, ('$ball'(E), true)),
    % catch(clean(C), E, '$ball'(E)), % The error handling should work.
    unwind_protect(B0).
unwind_protect(_).

clean(C) :-
    call(C), !.
    % duplicate_term(C, C0), % Bogus duplicate_term/2
    % catch(C0, E, throw(E)), !.
clean(_).

cleanup(B, B, C) :-
    '$pop_cleaner'(B, C), !,
    clean(C).
cleanup(_, _, _).

setup_call_cleanup(S, G, C) :-
    once(S),
    callable(C),
    '$b'(B),
    '$print'('setup_call_cleanup/3: '),
    '$print'(B),
    '$print'('\n'),
    duplicate_term(C, C0),
    '$push_cleaner'(B, C0),
    % duplicate_term(G, G0),
    % % call(G0),
    % catch(G0, E, ('$pop_cleaner'(B, C), '$print'('quick cleaning\n'), catch(clean(C), _, true), throw(E))),
    % G = G0,
    catch(G, E, ('$pop_cleaner'(B, C0), '$print'('quick cleaning\n'), catch(clean(C), _, true), throw(E))),
    C = C0,
    '$b'(LastestB),
    cleanup(B, LastestB, C).

prepare_execute_clear(S, G, C) :-
    once(S),
    callable(C),
    '$b'(B),
    '$print'('prepare_execute_clear/3: '),
    '$print'(B),
    '$print'('\n'),
    '$push_cleaner'(B, C),
    % call(G0),
    % duplicate_term(G, G0),
    % catch(G0, E, ('$pop_cleaner'(B, C), '$print'('quick cleaning\n'), catch(clean(C), _, true), throw(E))),
    % G = G0,
    catch(G, E, ('$pop_cleaner'(B, C), '$print'('quick cleaning\n'), catch(clean(C), _, true), throw(E))),
    '$b'(LastestB),
    cleanup(B, LastestB, C).


% ?- catch(false, E, true).
% ?- '$print'('begin\n'), catch(catch(throw(a('AAAA\n\nAAAA\n')), a(E), '$print'(E)), a(F), '$print'(F)), '$print'('end\n').
% ?- '$print'('begin\n'),
%     catch(
%         catch(throw('AAAA\n\nAAAA\n'), b(E), '$print'(E)),
%         F,
%         '$print'(F)
%     ),
%     '$print'('end\n').
% ?- throw(a).
% ?- catch(throw(a), a, true).
choice.
choice.
% ?- setup_call_cleanup(true, choice, '$print'('Done\n')), setup_call_cleanup(true, choice, '$print'('Done2\n')), !.
% ?- setup_call_cleanup(true, choice, '$print'(a)), setup_call_cleanup(true, choice, '$print'(b)), !.
multiple :-
    % '$b'(B),
    setup_call_cleanup(true, choice, '$print'('AAAA\n\n\nAAAA\n')),
    setup_call_cleanup(true, choice, '$print'('BBBB\n\n\nBBBB\n')),
    % unwind_protect(B), % This works.
    throw(nothing),
    true.

multiple2 :-
    setup_call_cleanup(true, choice, '$print'('AAAA\n\n\nAAAA\n')),
    % setup_call_cleanup(true, throw(c), true).
    setup_call_cleanup(true, choice, throw(a)).
    % setup_call_cleanup(true, choice, true).

err :-
    setup_call_cleanup(true, choice, '$print'('Successfull err\n')),
    throw(err).

err2 :-
    setup_call_cleanup(true, choice, '$print'('Successfull err2\n')),
    err2_.
err2_ :-
    throw(err2).
err2_.

err3 :-
    setup_call_cleanup(true, choice, throw(err3)), !.

not_safe(3).
not_safe(4) :-
    throw(err4).

safe_one.
safe_one :-
    throw(x).

% ?- catch((X = 4, throw(x)), E, '$print'(E)), '$print'(X).
% ?- catch(setup_call_cleanup(true, not_safe(G), throw(G)), E, '$print'(E)).
% ?- '$ball'(ball), catch(unwind_stack, E, '$print'(E)).

% ?- catch(setup_call_cleanup(true, true, _), error(instantiation_error, call/1), true).
% ?- catch(setup_call_cleanup(true, true, safe_one), _, true).
% ?- setup_call_cleanup(true, X = 1, X = 2), X == 1.
% ?- setup_call_cleanup(true, true, X = 2), X == 2.
% ?- catch(setup_call_cleanup(true, X=true, X), error(instantiation_error, X/1), '$print'(X)).
% ?- catch(setup_call_cleanup(true, X=true, X), error(instantiation_error, call/1), true).
% ?- setup_call_cleanup(true, true, false).
% ?- setup_call_cleanup(S=1, G=2, C=3), S==1, G==2, C==3.
% ?- setup_call_cleanup((S=1;S=2), G=3, C=4), S==1, G==3, C==4.
% ?- setup_call_cleanup(S=1,(G=2;G=3), (S==1, G==3)), S==1.
%* ?- setup_call_cleanup(S=1,G=2, write(S+G>A+B)), A=3, B=4.
% ?- setup_call_cleanup(S=1,G=2, ('$print'(S), '$print'(G), '$print'(A), '$print'(B))), A=3, B=4.
% ?- catch(setup_call_cleanup(S=1,(G=2;G=3,throw(x)),write(S+G)), x, true).
g_choice(2).
g_choice(G) :-
    G = 3,
    throw(x).
% ?- catch(setup_call_cleanup(S=1,(G=2;G=3,throw(x)),('$print'(S), '$print'(+), '$print'(G))), E, '$print'(E)).
% ?- catch(setup_call_cleanup(S=1,g_choice(G),('$print'(S), '$print'(+), '$print'(G))), E, '$print'(E)).

% ?- setup_call_cleanup(S=1,(G=2;G=3),write(S+G>B)), B=4, !.
% ?- setup_call_cleanup(S=1,(G=2;G=3),('$print'(S), '$print'(G), '$print'(B))), B=4, !, S==1, G==2, B==4.
% ?- catch((setup_call_cleanup(S=1,(G=2;G=3), write(S+G>B)), B=4, throw(x)), E, '$print'(x)), S==1, G\==2, B\==4.
% ?- catch((setup_call_cleanup(S=1,(G=2;G=3), ('$print'(S), '$print'(G), '$print'(B))), B=4, throw(x)), E, '$print'(E)). %, S==1 , G\==2, B\==4.



% ?- catch(setup_call_cleanup(true, true, true), E, '$print'(E)). % Yes.
% ?- catch(setup_call_cleanup(true, true, throw(here)), E, '$print'(E)). % Yes.
% ?- catch(err, E, '$print'(E)). % Yes.
% ?- catch(err2, E, '$print'(E)). % Yes.
% ?- catch(err3, E, '$print'(E)). % Yes.
% ?- catch(setup_call_cleanup(true, throw(what), true), E, '$print'(E)). % Yes.
% ?- catch(setup_call_cleanup(true, throw(what), throw(here)), E, '$print'(E)).
% ?- catch(multiple, nothing, '$print'(c)).
% ?- catch(multiple2, a, '$print'('Yes\n\n\n\nYes\n')).

% ?- catch((setup_call_cleanup(true, choice, '$print'(a)), setup_call_cleanup(true, choice, '$print'(b)), throw(nothing)), nothing, '$print'(c)).

% ?- catch(setup_call_cleanup(true,throw(goal),throw(cl)), Pat, true).
% ?- catch(prepare_execute_clear(true,throw(goal),throw(cl)), Pat, '$print'(Pat)).
% ?- catch(( setup_call_cleanup(true,(G=1;G=2),throw(cl)), throw(cont)), Pat, true).
% ?- catch(( prepare_execute_clear(true,(G=1;G=2),throw(cl)), throw(cont)), Pat, '$print'(Pat)).
deep(X, Y) :-
    X = Y.
% ?- catch(( prepare_execute_clear(true,(G=1;G=2),throw(cl)), throw(cont)), Pat, '$print'(Pat)).
with_cut :-
    prepare_execute_clear(true,(G=1;G=2), '$print'('second\n\n\n\nS\n')), !.
% ?- prepare_execute_clear(true,(G=1;G=2),'$print'('first\n\n\n\nF\n')), with_cut, !.
% ?- catch(call(_, _), error(instantiation_error, call/2), true).
% ?- catch(call(1, _), error(type_error(callable, 1), call/2), true).
% ?- catch(call(my, _, _), error(existence_error(procedure, my/2), my/2), true).

