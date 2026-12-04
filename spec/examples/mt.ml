letrec run (state, head, cell0, cell1, cell2) =
  lif state = 1 then (state, head, cell0, cell1, cell2)
  else
    lif head = 0 then
      lif cell0 = 1 then run 0 (head + 1) cell0 cell1 cell2
      else (1, head, 1, cell1, cell2)
    else
      lif head = 1 then
        lif cell1 = 1 then run 0 (head + 1) cell0 cell1 cell2
        else (1, head, cell0, 1, cell2)
      else
        lif cell2 = 0 then (1, head, cell0, cell1, 1)
        else (1, head, cell0, cell1, cell2)
in
run 0 0 1 1 0
