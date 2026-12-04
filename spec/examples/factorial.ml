letrec factorial (n) =
  lif n = 0 then 1
  else n * factorial (n - 1)
in
factorial 5
