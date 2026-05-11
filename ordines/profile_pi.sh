#!/bin/sh

RUST_LOG=ordines::instructions/"Instr.*(Call|Execute)" \
ordines $@ 3>&1 1>&2 2>&3 3>&- \
    | cut -d' ' -f5 \
    | sed \
        -e 's/Control(//g' \
        -e 's/Execute(//g' \
        -e 's/))//g' \
        -e 's/Call(//g' \
        -e 's/,$//g'
