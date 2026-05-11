/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    % Get current block.
    '$block'(Block),
    '$catch'(G, C, R, Block).

'$catch'(G, C, R, Block) :-
    % Install new block.
    '$b'(NewBlock),
    '$block'(NewBlock),
    call(G),
    '$end_block'(Block, NewBlock).
'$catch'(G, C, R, Block) :-
    % Reset.
    '$block'(Block),
    % Recorded ball.
    '$ball'(Ball),
    '$found_ball'(Ball, C, R).

'$found_ball'(Ball, Ball, R) :-
    !,
    '$erase_ball',
    call(R).
'$found_ball'(_, _, _) :-
    '$unwind_stack'.

'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$block'(Block),
    '$clean_block'(NewBlock).
'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$block'(NewBlock),
    false.

'$unwind_stack' :-
    '$block'(Block),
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
