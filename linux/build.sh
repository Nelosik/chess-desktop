#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

cargo build --release
cp target/release/chess chess-linux-x86_64
chmod +x chess-linux-x86_64
tar -czf chess-linux-x86_64.tar.gz chess-linux-x86_64 LICENSE README.md
echo "Built: $(pwd)/chess-linux-x86_64"
