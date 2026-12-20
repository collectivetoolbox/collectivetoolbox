#!/usr/bin/env bash
set -euo pipefail

CC="${CC:-gcc}"
OUT="${OUT:-dc-exec}"

echo "Building ${OUT} with ${CC}..."
"${CC}" -O2 -Wall -Wextra -Wno-unused-function -Wno-missing-field-initializers -Wno-sign-compare -Wno-unused-parameter -I. \
    main.c dctf.c graph.c wasm_asm.c host.c \
    -lm -o "${OUT}"

echo "Built ./${OUT}"
