#!/bin/bash

# Build script for macOS (x86_64 and arm64)
set -e

echo "🍎 Building spdfcore for macOS..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if we're on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    echo -e "${RED}❌ This script is for macOS only${NC}"
    exit 1
fi

# Function to check if a target is installed
check_target() {
    if rustup target list --installed | grep -q "$1"; then
        echo -e "${GREEN}✅ Target $1 is installed${NC}"
        return 0
    else
        echo -e "${YELLOW}⚠️  Target $1 not installed, installing...${NC}"
        rustup target add "$1"
        return 1
    fi
}

# Install required targets
echo "📦 Checking Rust targets..."
check_target "x86_64-apple-darwin"
check_target "aarch64-apple-darwin"

# Check for cbindgen
echo "🔧 Checking for cbindgen..."
if ! command -v cbindgen &> /dev/null; then
    echo -e "${YELLOW}⚠️  cbindgen not found, installing...${NC}"
    cargo install cbindgen
else
    echo -e "${GREEN}✅ cbindgen is available${NC}"
fi

# Generate C header file
echo "📄 Generating C header file..."
cbindgen --config cbindgen.toml --crate spdfcore --output spdfcore.h
if [ -f "spdfcore.h" ]; then
    echo -e "${GREEN}✅ Generated spdfcore.h${NC}"
else
    echo -e "${RED}❌ Failed to generate header file${NC}"
    exit 1
fi

# Create output directory
OUTPUT_DIR="target/mac"
mkdir -p "$OUTPUT_DIR"

echo "🔨 Building for x86_64-apple-darwin..."
cargo build --release --target x86_64-apple-darwin

echo "🔨 Building for aarch64-apple-darwin..."
cargo build --release --target aarch64-apple-darwin

# Copy binaries to output directory
echo "📋 Copying binaries to $OUTPUT_DIR..."
cp "target/x86_64-apple-darwin/release/libspdfcore_ffi.dylib" "$OUTPUT_DIR/libspdfcore_ffi_x86_64.dylib"
cp "target/aarch64-apple-darwin/release/libspdfcore_ffi.dylib" "$OUTPUT_DIR/libspdfcore_ffi_arm64.dylib"

# Create universal binary
echo "🔗 Creating universal binary..."
lipo -create \
    "$OUTPUT_DIR/libspdfcore_ffi_x86_64.dylib" \
    "$OUTPUT_DIR/libspdfcore_ffi_arm64.dylib" \
    -output "$OUTPUT_DIR/libspdfcore_ffi_universal.dylib"

# Copy header file
cp "spdfcore.h" "$OUTPUT_DIR/"

# Verify the universal binary
echo "🔍 Verifying universal binary..."
file "$OUTPUT_DIR/libspdfcore_ffi_universal.dylib"
lipo -info "$OUTPUT_DIR/libspdfcore_ffi_universal.dylib"

echo -e "${GREEN}✅ macOS build complete!${NC}"
echo "📁 Output files:"
echo "  - $OUTPUT_DIR/libspdfcore_ffi_universal.dylib (Universal binary)"
echo "  - $OUTPUT_DIR/libspdfcore_ffi_x86_64.dylib (Intel)"
echo "  - $OUTPUT_DIR/libspdfcore_ffi_arm64.dylib (Apple Silicon)"
echo "  - $OUTPUT_DIR/spdfcore.h (Header file)"