#!/usr/bin/env bash
# Build a Python file with pyrs and show its output side by side with CPython's.
# usage: scripts/compare.sh prog.py [python3]
set -u
f="$1"; py="${2:-python3}"
here="$(cd "$(dirname "$0")/.." && pwd)"
tmp="$(mktemp -d)"
pyrs="${PYRS_BIN:-$here/target/debug/pyrs}"
"$pyrs" build "$f" -o "$tmp/prog" || exit 2
(cd "$(dirname "$f")" && "$py" "$(basename "$f")") > "$tmp/cpython.out" 2> "$tmp/cpython.err"; e1=$?
(cd "$(dirname "$f")" && "$tmp/prog") > "$tmp/pyrs.out" 2> "$tmp/pyrs.err"; e2=$?
printf '%-60s | %s\n' "CPython ($("$py" -V 2>&1))" "pyrs"
diff -y -W 130 "$tmp/cpython.out" "$tmp/pyrs.out"; same=$?
echo "exit codes: CPython=$e1 pyrs=$e2"
[ "$e1" -ne 0 ] && echo "last stderr: CPython: $(tail -n1 "$tmp/cpython.err") | pyrs: $(tail -n1 "$tmp/pyrs.err")"
[ $same -eq 0 ] && [ $e1 -eq $e2 ] && echo "MATCH" || { echo "DIFFERENT"; exit 1; }
