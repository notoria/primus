#!/bin/sh

# operators.pl
# exception.pl
# utils.pl
# control_constr0.pl
# builtins.pl
# dif.pl
# number.pl
# charsio.pl
# call_nth.pl
# findall.pl
# prepare_execute_cleanup.pl
# stream.pl
# loader.pl
# temporary.pl
# debugger0.pl

# : > debugger.pl
echo '% Ordines:' $(date -R) > debugger.pl

    # consult.pl temporary.pl debugger0.pl;
for file in \
    operators.pl exception.pl utils.pl control_constr0.pl builtins.pl dif.pl \
    number.pl charsio.pl call_nth.pl findall.pl prepare_execute_cleanup.pl \
    stream.pl loader.pl temporary.pl debugger0.pl;
do
    echo >> debugger.pl
    cat $file >> debugger.pl
done
