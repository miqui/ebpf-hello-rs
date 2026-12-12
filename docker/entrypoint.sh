#!/bin/sh
# Runs inside the privileged container: load the program, trigger execs, show logs.
set -eu
mount -t debugfs none /sys/kernel/debug 2>/dev/null || true
export RUST_LOG=${RUST_LOG:-info}

/usr/local/bin/ebpf-hello &
PID=$!
sleep 3
echo "--- triggering execs: ls / ; uname -r ---"
ls / >/dev/null
uname -r >/dev/null
sleep 2
kill -INT "$PID"
wait "$PID" || true
