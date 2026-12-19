#!/usr/bin/env bash
# Reproduce the exclusion claim end-to-end.
set -euo pipefail
rustc -O verificador_677.rs -o verif677
./verif677 200000000
