#!/bin/sh
# Runs the package's tests with coverage: ./test.sh [binx test arguments]
#
# Every line must run (100%). Each structure is compared with a plain List or Map that
# does the same the slow way, over thousands of operations from fixed seeds.
set -eu
cd "$(dirname "$0")"

binx test --coverage --min 100 "$@"
