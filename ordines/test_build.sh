#!/bin/sh

cargo clean

echo WASI
cargo build --target wasm32-wasi
#sync
#echo WASM32
#cargo build --target wasm32-unknown-unknown
echo Aarch64
cargo build -Z build-std --target aarch64-linux-android
#sync

echo minimum
cargo build --no-default-features \
    --features=num
#sync
echo logger
cargo build --no-default-features \
    --features=num,logger
#sync
echo interrupt
cargo build --no-default-features \
    --features=num,logger,interrupt
#sync
echo memory
cargo build --no-default-features \
    --features=num,logger,memory
#sync
echo garbage collector
cargo build --no-default-features \
    --features=num,logger,garbage_collector
#sync
echo interrupt+memory
cargo build --no-default-features \
    --features=num,logger,interrupt,memory
#sync
echo interrupt+garbage collector
cargo build --no-default-features \
    --features=num,logger,interrupt,garbage_collector
#sync
echo memory+garbage collector
cargo build --no-default-features \
    --features=num,logger,memory,garbage_collector
#sync
echo interrupt+memory+garbage collector
cargo build --no-default-features \
    --features=num,logger,interrupt,memory,garbage_collector
#sync
