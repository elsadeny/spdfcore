#!/bin/bash

# Setup script for spdfcore development environment
set -e

echo "🚀 Setting up spdfcore development environment..."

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

# Function to install Rust if not present
install_rust() {
    if ! command_exists rustc; then
        echo -e "${YELLOW}⚠️  Rust not found. Installing Rust...${NC}"
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source ~/.cargo/env
        echo -e "${GREEN}✅ Rust installed${NC}"
    else
        echo -e "${GREEN}✅ Rust already installed: $(rustc --version)${NC}"
    fi
}

# Function to install qpdf
install_qpdf() {
    if ! command_exists qpdf; then
        echo -e "${YELLOW}⚠️  qpdf not found. Installing qpdf...${NC}"
        if [[ "$OSTYPE" == "darwin"* ]]; then
            if command_exists brew; then
                brew install qpdf
                echo -e "${GREEN}✅ qpdf installed via Homebrew${NC}"
            else
                echo -e "${RED}❌ Homebrew not found. Please install Homebrew first or install qpdf manually${NC}"
                echo "Visit: https://brew.sh/"
                exit 1
            fi
        elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
            if command_exists apt-get; then
                sudo apt-get update && sudo apt-get install -y qpdf
                echo -e "${GREEN}✅ qpdf installed via apt${NC}"
            elif command_exists yum; then
                sudo yum install -y qpdf
                echo -e "${GREEN}✅ qpdf installed via yum${NC}"
            else
                echo -e "${RED}❌ Package manager not found. Please install qpdf manually${NC}"
                exit 1
            fi
        else
            echo -e "${RED}❌ Unsupported OS. Please install qpdf manually${NC}"
            exit 1
        fi
    else
        echo -e "${GREEN}✅ qpdf already installed: $(qpdf --version | head -1)${NC}"
    fi
}

# Function to install Python (for testing)
check_python() {
    if ! command_exists python3; then
        echo -e "${YELLOW}⚠️  Python 3 not found. This is needed for FFI testing${NC}"
        if [[ "$OSTYPE" == "darwin"* ]]; then
            echo "Install Python 3 via Homebrew: brew install python3"
        else
            echo "Install Python 3 via your system package manager"
        fi
    else
        echo -e "${GREEN}✅ Python 3 available: $(python3 --version)${NC}"
    fi
}

# Function to install Rust targets
install_rust_targets() {
    echo -e "${BLUE}📦 Installing Rust targets...${NC}"
    
    targets=(
        "x86_64-apple-darwin"
        "aarch64-apple-darwin"
        "aarch64-apple-ios"
        "x86_64-apple-ios"
        "aarch64-apple-ios-sim"
        "aarch64-linux-android"
        "armv7-linux-androideabi"
        "i686-linux-android"
        "x86_64-linux-android"
    )
    
    for target in "${targets[@]}"; do
        if rustup target list --installed | grep -q "$target"; then
            echo -e "${GREEN}✅ $target already installed${NC}"
        else
            echo -e "${YELLOW}📥 Installing $target...${NC}"
            rustup target add "$target"
        fi
    done
}

# Function to check Xcode (macOS only)
check_xcode() {
    if [[ "$OSTYPE" == "darwin"* ]]; then
        if command_exists xcodebuild; then
            echo -e "${GREEN}✅ Xcode available: $(xcodebuild -version | head -1)${NC}"
        else
            echo -e "${YELLOW}⚠️  Xcode not found. This is required for iOS builds${NC}"
            echo "Install from Mac App Store or developer.apple.com"
        fi
    fi
}

# Function to check Android NDK
check_android_ndk() {
    if [ -n "$ANDROID_NDK_HOME" ] || [ -n "$NDK_HOME" ]; then
        echo -e "${GREEN}✅ Android NDK configured${NC}"
    else
        echo -e "${YELLOW}⚠️  Android NDK not configured. This is required for Android builds${NC}"
        echo "Set ANDROID_NDK_HOME environment variable"
        echo "Download from: https://developer.android.com/ndk/downloads"
    fi
}

# Main setup process
echo "🔍 Checking system requirements..."

# Install basic dependencies
install_rust
install_qpdf
check_python

# Install Rust targets
install_rust_targets

# Platform-specific checks
check_xcode
check_android_ndk

# Make scripts executable
echo -e "${BLUE}🔧 Making build scripts executable...${NC}"
chmod +x scripts/*.sh

echo ""
echo -e "${GREEN}🎉 Setup complete!${NC}"
echo ""
echo "Next steps:"
echo "  1. Run 'make check-deps' to verify all dependencies"
echo "  2. Run 'make mac' to build for macOS"
echo "  3. Run 'make help' to see all available commands"
echo ""
echo "For iOS builds: Install Xcode from the App Store"
echo "For Android builds: Set ANDROID_NDK_HOME environment variable"