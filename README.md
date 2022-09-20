# Ordines
An implementation of Prolog from [Warren's Abstract Machine: A Tutorial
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
$ (head -n -1 ordines/bootstrap.pl; cat - ) | cargo run
```

## License

Licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
