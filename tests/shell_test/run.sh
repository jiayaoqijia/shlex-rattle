#!/bin/sh
# Copyright 2026 The shlex-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
#
# run.sh SHELL_TEST: lets real shells read what this library quotes, and compares the words. SHELL_TEST is the program
# that //tests/shell_test builds. The shells run in an empty folder, with no commands to find, and only print.
set -eu
program=$(realpath "$1")
folder=$(mktemp -d)
trap 'rm -r "$folder"' EXIT
mkdir "$folder/empty"
cd "$folder/empty"
passed=0
failed=0
for kind in quoted raw; do
  "$program" $kind > ../$kind.sh
  "$program" $kind-words > ../$kind.words
  for shell in ${SHELLS:-sh bash dash}; do
    path=$(command -v "$shell") || { echo "no $shell here"; exit 1; }
    for locale in C C.UTF-8; do
      if env -i LC_ALL=$locale PATH=/nonexistent "$path" ../$kind.sh > ../out 2> ../errors \
        && cmp -s ../out ../$kind.words && [ ! -s ../errors ] && [ -z "$(ls -A .)" ]; then
        passed=$((passed + 1))
      else
        failed=$((failed + 1))
        echo "$shell in the locale $locale reads something else ($kind)"
      fi
    done
  done
  echo "$kind: $(grep -ac "^printf .%s" ../$kind.sh) commands, $(tr -cd "\000" < ../$kind.words | wc -c) words"
done
echo "shell_test: $passed passed, $failed failed"
[ "$failed" = 0 ]
