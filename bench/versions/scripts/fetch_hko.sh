#!/usr/bin/env bash
# Downloads the Hong Kong Observatory's Gregorian-Lunar Calendar Conversion
# Tables (1901-2100, one text file per year) into hko/ (git-ignored; HKO data
# is not redistributed here) and parses them into hko/hko.csv for
# `oracle_check`. Polite: one request at a time, skipping files already present.
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$HERE/hko"
for y in $(seq 1901 2100); do
  f="$HERE/hko/T${y}e.txt"
  [[ -s "$f" ]] && continue
  curl -sfL -A "lunar-lite-version-bench" -o "$f" \
    "https://www.hko.gov.hk/en/gts/time/calendar/text/files/T${y}e.txt"
  sleep 0.3
done
python3 -I "$HERE/scripts/hko_parse.py" "$HERE/hko" "$HERE/hko/hko.csv"
