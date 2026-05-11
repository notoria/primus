/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    findall/[3,4].
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$find_all_exit'(Index, E) :-
    '$istorage_deallocate'(Index),
    throw(E).

findall(Template, Goal, Instances, Tail) :-
    '$skip_max_list'(_, _, Instances, Zs),
    '$nonvariable'(Zs),
    Zs \= [], !,
    throw(error(type_error(list,Instances),findall/4)).
findall(Template, Goal, Instances, Tail) :-
    '$skip_max_list'(_, _, Tail, Zs),
    '$nonvariable'(Zs),
    Zs \= [], !,
    throw(error(type_error(list,Tail),findall/4)).
findall(Template, Goal, Instances, Tail) :-
    '$istorage_allocate'(Index),
    '$findall'(Template, Goal, Instances, Tail, Index).

'$findall'(Template, Goal, _Instances, _Tail, Index) :-
    % catch(Goal, E, ('$find_all_remove'(Index), throw(a))),
    catch(Goal, E, '$find_all_exit'(Index, E)),
    '$istorage_push'(Index, Template),
    false.
'$findall'(_Template, _Goal, Instances, Tail, Index) :-
    '$istorage_read'(forward, Index, Instances, Tail),
    '$istorage_deallocate'(Index).

findall(Template, Goal, Instances) :-
    findall(Template, Goal, Instances, []).
