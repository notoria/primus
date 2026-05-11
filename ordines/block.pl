% Paper: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354


% If `BLOCK` lives on the choice point frame.
set_block. % self.block = self.b;
reset_block. % self.block = self.stack[self.block + x];
unwind_stack. % self.b = block; self.fail = true;



% Compromise solution
block(G, C, R) :-
    get_current_block(Block), % '$block'(Block),
    block(G, C, R, Block).

block(G, C, R, Block) :-
    install_new_block(NewBlock),
    call(G),
    end_block(Block, NewBlock).
block(G, C, R, Block) :-
    reset_block(Block),
    recorded(ball, Ball), % '$ball'(Ball), % Read.
    (   Ball = C, !,
        erase(ball),
        call(R)
    ;   unwind_stack
    ).

end_block(Block, NewBlock) :-
    clean_up(NewBlock),
    reset_block(Block).
end_block(Block, NewBlock) :-
    reset_block(NewBlock),
    false.

exit_block(Ball) :-
    rerecord(ball, Ball), % '$ball'(Ball) or '$set_ball'(Ball) % Write.
    unwind_stack.

get_current_block(_b).
    % self.registers[1] = Cell::Con(Constant::from(self.block));
    % self.unify(Addr::Reg(0), Addr::Reg(1));
    '$block'(Block). % Read.

install_new_block(_nb).
    % self.block = self.b;
    % self.registers[1] = Cell::Con(Constant::from(self.b));
    % self.unify(Addr::Reg(0), Addr::Reg(1));
    '$b'(B), % Read.
    '$block'(B). % Write.

reset_block(X).
    % let a0 = self.deref(Addr::Reg(0));
    % self.block = match self.store(a0) {
    %   Cell::Con(Constant::Number(n)) => {
    %       if n.is_integer() {
    %           n.to_isize()
    %       } else {
    %           unreachable!()
    %       }
    %   }
    %   _ => unreachable!(),
    % };
    '$block'(Block). % Write.

unwind_stack. % self.b = self.block; self.fail = true;
    '$block'(Block), % Read.
    '$b'(B), % Write.
    false.

clean_up(_nb).
    % let a0 = self.deref(Addr::Reg(0));
    % let new_b = match self.store(a0) {
    %   Cell::Con(Constant::Number(n)) => {
    %       if n.is_integer() {
    %           n.to_isize()
    %       } else {
    %           unreachable!()
    %       }
    %   }
    %   _ => unreachable!(),
    % };
    % let b = self.b;
    % let n = self.stack[b].num().unwrap();
    % if self.stack[b + n + 3].num().unwrap() == new_b {
    %   let n = self.stack[new_b].num().unwrap();
    %   self.b = self.stack[new_b + n + 3].num().unwrap();
    % }

