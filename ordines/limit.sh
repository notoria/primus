#!/bin/sh

for l in $(seq 7000 -10 5500); do
    ulimit -v $l;
    echo $l;
    ordines -t halt
done
