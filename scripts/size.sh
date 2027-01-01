#!/bin/sh
set -eu

# Count physical lines, including comments and blanks.
awk '
FNR == 1 { limit = FILENAME ~ /\/tests\// ? 400 : 300 }
FNR == limit + 1 {
    print FILENAME ": exceeds " limit " lines"
    failed = 1
}
length > 100 {
    print FILENAME ":" FNR ": exceeds 100 characters"
    failed = 1
}
END { exit failed }
' "$@"
