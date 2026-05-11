#!/bin/sh

RUST_LOG=ordines::instructions/"Instr.*(Call|Execute)" \
cargo run --release -- $@ 2>&1 \
    | cut -d' ' -f5 \
    | sed -e 's/Control(//g' \
        -e 's/Execute(//g' \
        -e 's/))//g' \
        -e 's/Call(//g' \
        -e 's/,$//g' 1>&2
