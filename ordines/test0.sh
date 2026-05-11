#!/bin/sh

pwait() {
    # The command `jobs` doesn't work. Is this issue specific to `dash`.
    # What are the alternatives to `jobs`?
    while [ $(jobs -p | wc -l) -ge $1 ]; do
        sleep 1
    done
}

for i in $(seq 450 1000 ); do
    echo $i
    a=$(echo 100000*$i | bc)
    b=$(echo "100000*($i+1)" | bc)
    (echo "[test_compiler]. run($a-$b)." | ordines ) &
    while [ $(pgrep ordines | wc -l ) -ge 4 ]; do
        sleep 1
    done
done
