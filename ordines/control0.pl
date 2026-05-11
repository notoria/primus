/*

(',')/2: // cut transparent.
    allocate(2)
    get_level(y(1))

    get_variable(x(2), x(0)) // G0
    get_variable(y(0), x(1)) // G1

    put_value(x(2), x(0))
    call("$execute"/1)

    set_level(y(1)) // Reset B0

    put_value(y(0), x(0))
    deallocate
    call("$execute"/1)

(;)/2: // cut transparent.
    allocate(1)
    get_level(y(0)) // Get B0
    put_value(y(0), x(2))
    deallocate

    // put_variable(x(2), x(2)) // To save the value of B0 on the stack.
    execute(";"/3)

// This because of `number of arguments`.
(;)/3: // not cut transparent at first, that's why _younger_B0 is required.
    // ;(G0, G1, _younger_B0) :-

    try_me_else(13)
    // ;(->(G0, G1), _, _younger_B0) :-
    // The value of B0 is correct and the register X0 is correct.
    allocate(3) // G1, _younger_B0, B0
    get_level(y(2))

    get_structure("->"/2, x(0)) // X0 = ->(G0, G1)
    unify_variable(x(1))
    unify_variable(y(0))
    get_variable(y(1), x(2)) // _younger_B0

    put_value(x(1), x(0))
    call("once"/1)

    cut(y(2))
    set_level(y(1)) // Reset to _younger_B0

    put_value(y(0), x(0))
    deallocate
    execute("$execute"/1)

    retry_me_else(3)
    // ;(G, _, _younger_B0) :-
    set_level(x(2))

    execute("$execute"/1)

    trust_me
    // ;(_, G, _younger_B0) :-
    set_level(x(2))

    put_value(x(1), x(0)) // Move G to X0
    execute("$execute"/1)
% */
