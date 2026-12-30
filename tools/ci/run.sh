#!/bin/sh
# Runs a command and, when it fails, puts what it said last on the run's page, where people
# without access to the whole log can read it: sh tools/ci/run.sh <command> …
log=$(mktemp)
status=$(mktemp)
{ "$@" 2>&1; echo $? > "$status"; } | tee "$log"
code=$(cat "$status")
if [ "$code" -ne 0 ]; then
    said=$(sed 's/\x1b\[[0-9;]*m//g' "$log" \
        | grep -vE '^ *(Compiling|Checking|Downloaded|Downloading) |^test .* ok$|^ok$|^$' \
        | tail -n 60 | tail -c 3800 \
        | sed 's/%/%25/g' | tr -d '\r' | awk '{printf "%s%%0A", $0}')
    echo "::error title=$1 $2::$said"
fi
exit "$code"
