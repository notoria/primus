# Ordines
An implementation of pure Prolog from [Warren's Abstract Machine: A Tutorial
Reconstruction](http://wambook.sourceforge.net/wambook.pdf).
# How to run it?
```
$ cargo run -- "p(f(X), h(Y, f(a)), Y). ?- p(Z, h(Z, W), f(W))."
true.
$
```
or:
```
$ cargo run # And terminate with ctrl-d.
p(f(X), h(Y, f(a)), Y).
?- p(Z, h(Z, W), f(W)).
true.
$
```
or:
```
$ cargo run -- "$(cat ordines/toplevel.pl )"
```

## License
Each crate has it's own license.
