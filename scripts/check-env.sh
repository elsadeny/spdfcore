#!/bin/bash

# Environment checker for spdfcore builds
set -e

echo "🔍 spdfcore Environment Check"
echo "============================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to print status
print_status() {
    local status=$1
    local message=$2
    
    if [ "$status" = "ok" ]; then
        echo -e "${GREEN}✅ $message${NC}"
    elif [ "$status" = "warning" ]; then
        echo -e "${YELLOW}⚠️  $message${NC}"
    else
        echo -e "${RED}❌ $message${NC}"
    fi
}

# Check basic tools
echo ""
echo "🛠️  Basic Tools:"
echo "=================="

if command_exists rustc; then
    print_status "ok" "Rust: $(rustc --version)"
else
    print_status "error" "Rust not installed"
fi

if command_exists cargo; then
    print_status "ok" "Cargo: $(cargo --version)"
else
    print_status "error" "Cargo not installed"
fi

if command_exists qpdf; then
    print_status "ok" "qpdf: $(qpdf --version | head -1)"
else
    print_status "error" "qpdf not installed (brew install qpdf)"
fi

if command_exists python3; then
    print_status "ok" "Python 3: $(python3 --version)"
else
    print_status "warning" "Python 3 not found (needed for FFI testing)"
fi

# Check Rust targets
echo ""
echo "📱 Rust Targets:"
echo "================="

targets=(
    "x86_64-apple-darwin:macOS Intel"
    "aarch64-apple-darwin:macOS Apple Silicon"
    "aarch64-apple-ios:iOS Device"
    "x86_64-apple-ios:iOS Simulator Intel"
    "aarch64-apple-ios-sim:iOS Simulator Apple Silicon"
    "aarch64-linux-android:Android ARM64"
    "armv7-linux-androideabi:Android ARMv7"
    "i686-linux-android:Android x86"
    "x86_64-linux-android:Android x86_64"
)

for target_info in "${targets[@]}"; do
    target="${target_info%%:*}"
    description="${target_info##*:}"
    
    if rustup target list --installed | grep -q "$target"; then
        print_status "ok" "$description ($target)"
    else
        print_status "warning" "$description ($target) - not installed"
    fi
done

# Platform-specific checks
echo ""
echo "🖥️  Platform Tools:"
echo "==================="

# macOS specific
if [[ "$OSTYPE" == "darwin"* ]]; then
    if command_exists xcodebuild; then
        print_status "ok" "Xcode: $(xcodebuild -version | head -1)"
    else
        print_status "warning" "Xcode not installed (required for iOS builds)"
    fi
    
    if command_exists lipo; then
        print_status "ok" "lipo available (for universal binaries)"
    else
        print_status "warning" "lipo not found"
    fi
fi

# Android NDK check
if [ -n "$ANDROID_NDK_HOME" ]; then
    if [ -d "$ANDROID_NDK_HOME" ]; then
        print_status "ok" "Android NDK: $ANDROID_NDK_HOME"
    else
        print_status "error" "ANDROID_NDK_HOME set but directory doesn't exist"
    fi
elif [ -n "$NDK_HOME" ]; then
    if [ -d "$NDK_HOME" ]; then
        print_status "ok" "Android NDK: $NDK_HOME"
    else
        print_status "error" "NDK_HOME set but directory doesn't exist"
    fi
else
    print_status "warning" "Android NDK not configured (ANDROID_NDK_HOME not set)"
fi

# Check project structure
echo ""
echo "📁 Project Structure:"
echo "===================="

required_files=(
    "Cargo.toml:Rust project file"
    "src/lib.rs:Main library file"
    "src/ffi.rs:FFI interface"
    "src/core.rs:Core functionality"
    "spdfcore.h:C header file"
    "Makefile:Build configuration"
)

for file_info in "${required_files[@]}"; do
    file="${file_info%%:*}"
    description="${file_info##*:}"
    
    if [ -f "$file" ]; then
        print_status "ok" "$description ($file)"
    else
        print_status "error" "$description ($file) missing"
    fi
done

# Check build outputs
echo ""
echo "🏗️  Build Outputs:"
echo "=================="

build_dirs=(
    "target/mac:macOS build"
    "target/ios:iOS build"
    "target/android:Android build"
    "target/release:Release build"
)

for dir_info in "${build_dirs[@]}"; do
    dir="${dir_info%%:*}"
    description="${dir_info##*:}"
    
    if [ -d "$dir" ]; then
        print_status "ok" "$description exists"
    else
        print_status "warning" "$description not found"
    fi
done

# Summary
echo ""
echo "📊 Summary:"
echo "==========="

# Count issues
rust_ok=true
if ! command_exists rustc || ! command_exists cargo; then
    rust_ok=false
fi

qpdf_ok=true
if ! command_exists qpdf; then
    qpdf_ok=false
fi

targets_count=$(rustup target list --installed | grep -E "(apple|android)" | wc -l | tr -d ' ')

if [ "$rust_ok" = true ] && [ "$qpdf_ok" = true ] && [ "$targets_count" -gt 0 ]; then
    print_status "ok" "Environment is ready for development"
    echo ""
    echo "🚀 Ready to build:"
    echo "  make mac     - Build for macOS"
    if [[ "$OSTYPE" == "darwin"* ]] && command_exists xcodebuild; then
        echo "  make ios     - Build for iOS"
    fi
    if [ -n "$ANDROID_NDK_HOME" ] || [ -n "$NDK_HOME" ]; then
        echo "  make android - Build for Android"
    fi
else
    print_status "warning" "Some dependencies are missing"
    echo ""
    echo "🔧 To fix issues:"
    if [ "$rust_ok" = false ]; then
        echo "  - Install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    fi
    if [ "$qpdf_ok" = false ]; then
        echo "  - Install qpdf: brew install qpdf"
    fi
    if [ "$targets_count" -eq 0 ]; then
        echo "  - Install targets: make install-targets"
    fi
    echo "  - Run setup: ./scripts/setup.sh"
fi