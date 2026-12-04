let next_state (state, head) =
  lif state = 0 then
    lif head = 0 then 0 else 1
  else state
in
let next_head (state, head) =
  lif state = 0 then
    lif head = 0 then 1 else head
  else head
in
let next_cell0 (state, head, cell0) =
  lif state = 0 then
    lif head = 0 then 1 else cell0
  else cell0
in
let next_cell1 (state, head, cell1) =
  lif state = 0 then
    lif head = 1 then 1 else cell1
  else cell1
in
let step (state, head, cell0, cell1) =
  (next_state state head,
   next_head state head,
   next_cell0 state head cell0,
   next_cell1 state head cell1)
in
step 0 1 0 0
