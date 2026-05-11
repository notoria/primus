#!/bin/sh


path=$(pwd )
cd /tmp
git clone file:///home/begin/Templates/rust/ordines ordines0
cp /home/begin/Templates/rust/ordines/ordines/bootstrap0.pl ordines0/ordines/bootstrap.pl
cd ordines0
(head -n -1 ordines/bootstrap.pl; cat - ) | cargo run
cd ..
rm -rf ordines0
cd $path
