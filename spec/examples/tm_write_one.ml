let step (state, head, cell0, cell1) =
  lif state = 0 then
    lif head = 0 then (1, head, 1, cell1)
    else (1, head, cell0, 1)
  else (state, head, cell0, cell1)
in
step 0 0 0 0
