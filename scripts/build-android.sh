#!/bin/bash

# Build script for Android (all architectures)
# Works on macOS, Linux, and Windows (WSL/Git Bash)

# Auto-fix line endings if running on Windows with CRLF
if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
    # Running in Git Bash or similar on Windows
    sed -i 's/\r$//' "$0" 2>/dev/null || true
fi

set -e

echo "🤖 Building spdfcore for Android..."

# Detect platform early
PLATFORM=$(uname -s)
echo "🖥️  Detected platform: $PLATFORM"

case "$PLATFORM" in
    MINGW*|MSYS*|CYGWIN*)
        echo "📝 Running on Windows (Git Bash/MSYS)"
        IS_WINDOWS=true
        ;;
    Linux*)
        if grep -qi microsoft /proc/version 2>/dev/null; then
            echo "📝 Running on Windows Subsystem for Linux (WSL)"
            IS_WSL=true
        else
            echo "📝 Running on Linux"
        fi
        ;;
    Darwin*)
        echo "📝 Running on macOS"
        ;;
    *)
        echo "📝 Running on unknown platform: $PLATFORM"
        ;;
esac

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check for Android NDK
if [ -z "$ANDROID_NDK_HOME" ] && [ -z "$NDK_HOME" ]; then
    echo -e "${YELLOW}⚠️  ANDROID_NDK_HOME or NDK_HOME not set. Checking common locations...${NC}"
    
    # Platform-specific NDK locations
    if [ "$IS_WINDOWS" = true ]; then
        # Git Bash on Windows - try Windows-style paths
        POSSIBLE_NDKS=(
            "$LOCALAPPDATA/Android/Sdk/ndk-bundle"
            "$LOCALAPPDATA/Android/Sdk/ndk"/*
            "/c/android-ndk-r27d"
            "/d/android-ndk-r27d"
        )
    elif [ "$IS_WSL" = true ]; then
        # WSL - check both Linux and Windows paths
        POSSIBLE_NDKS=(
            "$HOME/Android/Sdk/ndk-bundle"
            "$HOME/Android/Sdk/ndk"/*
            "/mnt/c/android-ndk-r27d"
            "/mnt/d/android-ndk-r27d"
            "/mnt/c/Users/*/AppData/Local/Android/Sdk/ndk"/*
        )
    else
        # macOS and Linux
        POSSIBLE_NDKS=(
            "$HOME/Library/Android/sdk/ndk-bundle"
            "$HOME/Library/Android/sdk/ndk"/*
            "$HOME/Android/Sdk/ndk-bundle"
            "$HOME/Android/Sdk/ndk"/*
            "/usr/local/android-ndk"
            "/opt/android-ndk"
        )
    fi
    
    for ndk_path in "${POSSIBLE_NDKS[@]}"; do
        # Verify this is a valid NDK by checking for toolchains directory
        if [ -d "$ndk_path" ] && [ -d "$ndk_path/toolchains" ]; then
            export ANDROID_NDK_HOME="$ndk_path"
            echo -e "${GREEN}✅ Found Android NDK at: $ndk_path${NC}"
            break
        fi
    done
    
    if [ -z "$ANDROID_NDK_HOME" ]; then
        echo -e "${RED}❌ Android NDK not found. Please install Android NDK and set ANDROID_NDK_HOME${NC}"
        echo "Download from: https://developer.android.com/ndk/downloads"
        echo ""
        echo "Installation instructions:"
        echo "1. Download Android Studio"
        echo "2. Open SDK Manager -> SDK Tools -> NDK (Side by side)"
        echo "3. Set ANDROID_NDK_HOME to the NDK path"
        echo "   Example: export ANDROID_NDK_HOME=\$HOME/Library/Android/sdk/ndk/25.2.9519653"
        exit 1
    fi
fi

# Detect NDK architecture and OS
OS_NAME=$(uname -s)
ARCH=$(uname -m)

case "$OS_NAME" in
    Darwin*)
        NDK_ARCH="darwin-x86_64"
        ;;
    Linux*)
        NDK_ARCH="linux-x86_64"
        ;;
    MINGW*|MSYS*|CYGWIN*)
        NDK_ARCH="windows-x86_64"
        ;;
    *)
        # Default to linux for WSL
        NDK_ARCH="linux-x86_64"
        ;;
esac

echo "Detected OS: $OS_NAME, Architecture: $ARCH, NDK toolchain: $NDK_ARCH"

# Check if NDK toolchain exists
TOOLCHAIN_PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$NDK_ARCH"
if [ ! -d "$TOOLCHAIN_PATH" ]; then
    echo -e "${YELLOW}⚠️  Android NDK toolchain not found at: $TOOLCHAIN_PATH${NC}"
    echo "Searching for available toolchains..."
    
    # Try to auto-detect the correct toolchain
    if [ -d "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt" ]; then
        AVAILABLE_TOOLCHAINS=$(ls -d "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt"/*/ 2>/dev/null | head -1)
        if [ -n "$AVAILABLE_TOOLCHAINS" ]; then
            TOOLCHAIN_PATH="${AVAILABLE_TOOLCHAINS%/}"
            echo -e "${GREEN}✅ Found toolchain at: $TOOLCHAIN_PATH${NC}"
        else
            echo -e "${RED}❌ No toolchains found in $ANDROID_NDK_HOME/toolchains/llvm/prebuilt/${NC}"
            echo "Available toolchains:"
            ls -la "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/" 2>/dev/null || echo "None found"
            exit 1
        fi
    else
        echo -e "${RED}❌ Android NDK toolchain directory not found${NC}"
        echo "Expected: $ANDROID_NDK_HOME/toolchains/llvm/prebuilt/"
        exit 1
    fi
fi

# Function to check if a target is installed
check_target() {
    if rustup target list --installed | grep -q "$1"; then
        echo -e "${GREEN}✅ Target $1 is installed${NC}"
        return 0
    else
        echo -e "${YELLOW}⚠️  Target $1 not installed${NC}"
        return 1
    fi
}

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

# Check required targets
echo "📦 Checking Rust targets..."
targets_missing=false

targets=(
    "aarch64-linux-android"     # ARM64
    "armv7-linux-androideabi"   # ARMv7
    "i686-linux-android"        # x86
    "x86_64-linux-android"      # x86_64
)

for target in "${targets[@]}"; do
    if ! check_target "$target"; then
        targets_missing=true
    fi
done

if [ "$targets_missing" = true ]; then
    echo -e "${RED}❌ Some Android targets are missing${NC}"
    echo ""
    echo "Installing missing targets..."
    for target in "${targets[@]}"; do
        if ! check_target "$target"; then
            echo "Installing $target..."
            rustup target add "$target" || echo "Failed to install $target (network issue?)"
        fi
    done
    echo ""
fi

# Set up cargo configuration for Android
CARGO_CONFIG_DIR=".cargo"
mkdir -p "$CARGO_CONFIG_DIR"

cat > "$CARGO_CONFIG_DIR/config.toml" << EOF
[target.aarch64-linux-android]
ar = "$TOOLCHAIN_PATH/bin/llvm-ar"
linker = "$TOOLCHAIN_PATH/bin/aarch64-linux-android21-clang"

[target.armv7-linux-androideabi]
ar = "$TOOLCHAIN_PATH/bin/llvm-ar"
linker = "$TOOLCHAIN_PATH/bin/armv7a-linux-androideabi21-clang"

[target.i686-linux-android]
ar = "$TOOLCHAIN_PATH/bin/llvm-ar"
linker = "$TOOLCHAIN_PATH/bin/i686-linux-android21-clang"

[target.x86_64-linux-android]
ar = "$TOOLCHAIN_PATH/bin/llvm-ar"
linker = "$TOOLCHAIN_PATH/bin/x86_64-linux-android21-clang"
EOF

echo "📝 Created cargo configuration for Android cross-compilation"

# Check required targets
echo "📦 Checking Rust targets..."
targets_missing=false

targets=(
    "aarch64-linux-android"     # ARM64
    "armv7-linux-androideabi"   # ARMv7
    "i686-linux-android"        # x86
    "x86_64-linux-android"      # x86_64
)

for target in "${targets[@]}"; do
    if ! check_target "$target"; then
        targets_missing=true
    fi
done

if [ "$targets_missing" = true ]; then
    echo -e "${RED}❌ Some Android targets are missing${NC}"
    echo ""
    echo "Please install the missing targets manually:"
    echo "  rustup target add aarch64-linux-android"
    echo "  rustup target add armv7-linux-androideabi"
    echo "  rustup target add i686-linux-android"
    echo "  rustup target add x86_64-linux-android"
    echo ""
    echo "Or run: make install-targets"
    echo ""
    echo "If you're experiencing network issues, try again later or use a different network."
    exit 1
fi

# Set up environment variables for cross-compilation
export CC_aarch64_linux_android="$TOOLCHAIN_PATH/bin/aarch64-linux-android21-clang"
export CC_armv7_linux_androideabi="$TOOLCHAIN_PATH/bin/armv7a-linux-androideabi21-clang"
export CC_i686_linux_android="$TOOLCHAIN_PATH/bin/i686-linux-android21-clang"
export CC_x86_64_linux_android="$TOOLCHAIN_PATH/bin/x86_64-linux-android21-clang"

export AR_aarch64_linux_android="$TOOLCHAIN_PATH/bin/llvm-ar"
export AR_armv7_linux_androideabi="$TOOLCHAIN_PATH/bin/llvm-ar"
export AR_i686_linux_android="$TOOLCHAIN_PATH/bin/llvm-ar"
export AR_x86_64_linux_android="$TOOLCHAIN_PATH/bin/llvm-ar"

# Create output directory
OUTPUT_DIR="target/android"
mkdir -p "$OUTPUT_DIR"

# Function to build for a specific target
build_android_target() {
    local target=$1
    local arch_name=$2
    
    echo -e "${BLUE}🔨 Building for Android $arch_name ($target)...${NC}"
    
    # Create architecture-specific directory
    mkdir -p "$OUTPUT_DIR/$arch_name"
    
    # Verify toolchain exists
    case $target in
        "aarch64-linux-android")
            LINKER="$TOOLCHAIN_PATH/bin/aarch64-linux-android21-clang"
            ;;
        "armv7-linux-androideabi")
            LINKER="$TOOLCHAIN_PATH/bin/armv7a-linux-androideabi21-clang"
            ;;
        "i686-linux-android")
            LINKER="$TOOLCHAIN_PATH/bin/i686-linux-android21-clang"
            ;;
        "x86_64-linux-android")
            LINKER="$TOOLCHAIN_PATH/bin/x86_64-linux-android21-clang"
            ;;
    esac
    
    if [ ! -f "$LINKER" ]; then
        echo -e "${RED}❌ Linker not found: $LINKER${NC}"
        echo "Available binaries:"
        ls -la "$TOOLCHAIN_PATH/bin/" | grep clang | head -5
        return 1
    fi
    
    # Build the target
    if cargo build --release --target "$target"; then
        # Copy the library
        cp "target/$target/release/libspdfcore_ffi.so" "$OUTPUT_DIR/$arch_name/"
        echo -e "${GREEN}✅ Built $arch_name${NC}"
    else
        echo -e "${RED}❌ Failed to build $arch_name${NC}"
        return 1
    fi
}

# Check if we can build at least one target
echo "🔍 Testing Android toolchain..."
if ! build_android_target "aarch64-linux-android" "arm64-v8a"; then
    echo -e "${RED}❌ Android toolchain test failed${NC}"
    echo ""
    echo "Troubleshooting:"
    echo "1. Verify Android NDK is properly installed"
    echo "2. Check NDK version (recommended: 25.x)"
    echo "3. Ensure NDK path is correct: $ANDROID_NDK_HOME"
    echo "4. Try: rustup target add aarch64-linux-android"
    exit 1
fi

# Build for remaining Android architectures
build_android_target "armv7-linux-androideabi" "armeabi-v7a" || echo "⚠️  ARMv7 build failed"
build_android_target "i686-linux-android" "x86" || echo "⚠️  x86 build failed"
build_android_target "x86_64-linux-android" "x86_64" || echo "⚠️  x86_64 build failed"

# Copy header file
cp "spdfcore.h" "$OUTPUT_DIR/"

# Create Android integration files
echo "📝 Creating Android integration files..."

# Android.mk
cat > "$OUTPUT_DIR/Android.mk" << 'EOF'
LOCAL_PATH := $(call my-dir)

# ARM64-v8a
include $(CLEAR_VARS)
LOCAL_MODULE := spdfcore_ffi
LOCAL_SRC_FILES := arm64-v8a/libspdfcore_ffi.so
LOCAL_EXPORT_C_INCLUDES := $(LOCAL_PATH)
include $(PREBUILT_SHARED_LIBRARY)
EOF

# CMakeLists.txt
cat > "$OUTPUT_DIR/CMakeLists.txt" << 'EOF'
cmake_minimum_required(VERSION 3.10)
project(spdfcore)

# Determine the correct library based on Android ABI
if(${ANDROID_ABI} STREQUAL "arm64-v8a")
    set(SPDFCORE_LIB_PATH ${CMAKE_CURRENT_SOURCE_DIR}/arm64-v8a/libspdfcore_ffi.so)
elseif(${ANDROID_ABI} STREQUAL "armeabi-v7a")
    set(SPDFCORE_LIB_PATH ${CMAKE_CURRENT_SOURCE_DIR}/armeabi-v7a/libspdfcore_ffi.so)
elseif(${ANDROID_ABI} STREQUAL "x86")
    set(SPDFCORE_LIB_PATH ${CMAKE_CURRENT_SOURCE_DIR}/x86/libspdfcore_ffi.so)
elseif(${ANDROID_ABI} STREQUAL "x86_64")
    set(SPDFCORE_LIB_PATH ${CMAKE_CURRENT_SOURCE_DIR}/x86_64/libspdfcore_ffi.so)
else()
    message(FATAL_ERROR "Unsupported Android ABI: ${ANDROID_ABI}")
endif()

# Import the library
add_library(spdfcore_ffi SHARED IMPORTED)
set_target_properties(spdfcore_ffi PROPERTIES
    IMPORTED_LOCATION ${SPDFCORE_LIB_PATH}
)

target_include_directories(spdfcore_ffi INTERFACE ${CMAKE_CURRENT_SOURCE_DIR})
EOF

# Java/Kotlin JNI example
cat > "$OUTPUT_DIR/SpdfCore.java" << 'EOF'
package com.example.spdfcore;

public class SpdfCore {
    static {
        System.loadLibrary("spdfcore_ffi");
    }
    
    // Initialize the library
    public static native boolean init();
    
    // Get PDF page count
    public static native int getPageCount(String filePath);
    
    // Get PDF file size
    public static native long getFileSize(String filePath);
    
    // Validate PDF
    public static native boolean validatePdf(String filePath);
    
    // Merge PDFs
    public static native boolean mergeFiles(String[] inputFiles, String outputFile);
    
    // Split PDF
    public static native boolean splitByPages(String inputFile, int[] pages, String outputFile);
    
    // Extract single page
    public static native boolean extractPage(String inputFile, int pageNumber, String outputFile);
    
    // Get library version
    public static native String getVersion();
    
    // Cleanup
    public static native void cleanup();
}
EOF

# Verify what was actually built
echo "🔍 Verifying Android binaries..."
for arch in arm64-v8a armeabi-v7a x86 x86_64; do
    if [ -f "$OUTPUT_DIR/$arch/libspdfcore_ffi.so" ]; then
        echo -e "${GREEN}✅ $arch: $(file "$OUTPUT_DIR/$arch/libspdfcore_ffi.so")${NC}"
    else
        echo -e "${YELLOW}⚠️  $arch: Not built${NC}"
    fi
done

echo -e "${GREEN}✅ Android build process complete!${NC}"
echo "📁 Output files in $OUTPUT_DIR/:"
ls -la "$OUTPUT_DIR/"

echo ""
echo -e "${BLUE}💡 Next steps for Android integration:${NC}"
echo "1. Copy the android/ folder to your Android project"
echo "2. Add to build.gradle:"
echo "   android {"
echo "     sourceSets {"
echo "       main {"
echo "         jniLibs.srcDirs = ['path/to/android']"
echo "       }"
echo "     }"
echo "   }"
echo "3. Use SpdfCore.java as JNI interface"
echo "4. Call: SpdfCore.init() before using other functions"

# Clean up cargo config
rm -f "$CARGO_CONFIG_DIR/config.toml"
echo "🧹 Cleaned up cargo configuration"