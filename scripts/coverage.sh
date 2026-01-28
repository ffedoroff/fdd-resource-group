#!/bin/bash
# Run code coverage using cargo-tarpaulin
# Install with: cargo install cargo-tarpaulin

set -e

# Coverage thresholds
MIN_OVERALL_COVERAGE=80
MIN_FILE_COVERAGE=70

echo "Running code coverage..."

# Check if cargo-tarpaulin is installed
if ! command -v cargo-tarpaulin &> /dev/null; then
    echo "cargo-tarpaulin is not installed. Install it with:"
    echo "  cargo install cargo-tarpaulin"
    exit 1
fi

# Run coverage with JSON output for threshold checking
echo "Running tests with coverage measurement..."
cargo tarpaulin --out Html --out Xml --output-dir coverage --timeout 120

# Extract overall coverage percentage from XML
if [ -f "coverage/cobertura.xml" ]; then
    # Use xmllint if available, otherwise use grep/sed
    if command -v xmllint &> /dev/null; then
        OVERALL_COVERAGE=$(xmllint --xpath "string(/coverage/@line-rate)" coverage/cobertura.xml 2>/dev/null | awk '{printf "%.0f", $1 * 100}')
    else
        # Fallback: extract from XML using grep/sed
        OVERALL_COVERAGE=$(grep -oP 'line-rate="\K[0-9.]+' coverage/cobertura.xml | head -1 | awk '{printf "%.0f", $1 * 100}')
    fi
    
    if [ -n "$OVERALL_COVERAGE" ]; then
        echo ""
        echo "Overall coverage: ${OVERALL_COVERAGE}% (threshold: ${MIN_OVERALL_COVERAGE}%)"
        
        if [ "$OVERALL_COVERAGE" -lt "$MIN_OVERALL_COVERAGE" ]; then
            echo "WARNING: Overall coverage (${OVERALL_COVERAGE}%) is below threshold (${MIN_OVERALL_COVERAGE}%)"
            echo "Consider adding more tests to improve coverage."
        else
            echo "✅ Overall coverage meets threshold"
        fi
    fi
fi

echo ""
echo "Coverage report generated in coverage/tarpaulin-report.html"
echo "Open it with: open coverage/tarpaulin-report.html"
echo ""
echo "Coverage thresholds:"
echo "  - Overall: ${MIN_OVERALL_COVERAGE}%"
echo "  - Per-file: ${MIN_FILE_COVERAGE}%"
