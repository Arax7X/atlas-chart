#!/usr/bin/env sh
# Regenerates the README gallery in docs/ from examples/data.
set -eu
BIN="${1:-cargo run -q --release --}"
S="Sample data"
cd "$(dirname "$0")/.."
$BIN bar examples/data/revenue.csv -o docs/bar.svg --title "Monthly revenue" --subtitle "$S · USD"
$BIN line examples/data/users.csv -o docs/line.svg --title "Weekly active users" --subtitle "$S · by platform"
$BIN candle examples/data/prices.csv -x date -o docs/candle.svg --title "Daily price" --subtitle "$S · 60 trading days"
$BIN scatter examples/data/latency.csv -x payload_kb -o docs/scatter.svg --title "Latency by payload size" --subtitle "$S · ms per request" --x-label "Payload (KB)" --y-label "Latency (ms)"
$BIN area examples/data/storage.csv -o docs/area.svg --title "Storage used" --subtitle "$S · terabytes" --theme light
