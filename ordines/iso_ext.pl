/*

setup_call_cleanup(S, G, C), AG.

It runs as: once(S), call(G), AG.

On successful S: (call(C), !; true), call(G), AG


clean(C) :-
    call(C), !.
clean(_).

cleanup(A, A, C) :-
    !,
    clean(C).
cleanup(_, _, _).

setup_call_cleanup(S, G, C) :-
    once(S),
    '$b'(B),
    call(G),
    '$b'(LastestB),
    cleanup(B, LastestB, C).


setup_call_cleanup/3:
    allocate(3) // G, C, B

    get_variable(y(0), x(1))
    get_variable(y(1), x(2))

    call("once"/1)

    put_variable(y(2), x(0))
    call("$b"/1)

    put_value(y(0), x(0))
    call("call"/1)

    put_value(y(2), x(1)) // not a reference
    call("$b"/1)

    try_me_else()
    get_value(x(1), x(0))
    call("once"/1)
    neck_cut
    deallocate // Cannot deallocate since B > E
    proceed

    trust_me
    deallocate
    proceed


cleanup/2:
    allocate(1)
    get_variable(y(0), x(0))
    put_value(x(1), x(0))
    call(call/1)
    get_cp(x(0))
    set_cp(y(0))
    deallocate
    proceed

unwind_protect/0:
    allocate(0)
    who(x(0))
    call(call/1)
    deallocate
    proceed

setup_call_cleanup/3
push(cleanup)


% Source: https://arxiv.org/pdf/1011.5640.pdf, page 23.
on cut check if there is a cleanup to execute
    CP <- P + 1
    Error <- None
    while there is a cleanup then
        pop the term on X(0)
        call cleanup/1
        if Error is None then
            Error <- Some(NewError)
    if there is an Error then
        throw(Error)

Wrong: on error, clean everything.
On error, clean until the error is caught.

clean(C) :-
    call(C), !.
clean(_).

handle_new_error(E) :-
    nonvar(E),
    '$ball'(E0),
    var(E0), !,
    '$ball'(E).
handle_new_error(_).

unwind_protect :-
    '$b0'(B0),
    unwind_protect(B0), !.

unwind_protect(B0) :-
    '$pop_cleaner'(B0, C), % B0 is required.
    catch(clean(C), E, handle_new_error(E)), % The error handling should work.
    unwind_protect(B0).
unwind_protect(_).


clean(C) :-
    call(C), !.
clean(_).

cleanup(A, A, C) :-
    !,
    '$pop_cleaner'(_, C),
    clean(C).
cleanup(_, _, _).

% What happens on choice point?
% What happens on backtrack?
setup_call_cleanup(S, G, C) :-
    once(S),
    '$b'(B),
    '$push_cleaner'(B, C), % Is B required?
    call(G),
    '$b'(LastestB),
    cleanup(B, LastestB, C).
% */

% This version cannot handle cut.
setup_call_cleanup(S, G, C) :-
    once(S),
    call_cleanup(G, C).

call_cleanup(G, C) :-
    '$b'(B0),
    call_cleanup(G, C, B0).

call_cleanup(G, C, B0) :-
    '$b'(B1),
    catch(G, E, cleanup_(E, C)),
    '$b'(B),
    cleanup_(B1, B, C, B0).
call_cleanup(_, C, _) :-
    call(C), !,
    false.

cleanup_(E, C) :-
    catch(C, _, true),
    throw(E).
cleanup_(E, _) :-
    throw(E).

cleanup_(B, B, C, B0) :-
    call(C),
    '$b'(B0).
cleanup_(B, B, _, B0) :-
    '$b'(B0).
cleanup_(_, _, _, _).
