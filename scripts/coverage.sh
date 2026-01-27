#!/bin/bash
# Run code coverage using cargo-tarpaulin
# Install with: cargo install cargo-tarpaulin

set -e

echo "Running code coverage..."

# Check if cargo-tarpaulin is installed
if ! command -v cargo-tarpaulin &> /dev/null; then
    echo "cargo-tarpaulin is not installed. Install it with:"
    echo "  cargo install cargo-tarpaulin"
    exit 1
fi

# Run coverage
cargo tarpaulin --out Html --output-dir coverage

echo ""
echo "Coverage report generated in coverage/tarpaulin-report.html"
echo "Open it with: open coverage/tarpaulin-report.html"
