#!/bin/bash

# Build script for iOS (device and simulator)
set -e

echo "📱 Building spdfcore for iOS..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check if we're on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    echo -e "${RED}❌ iOS builds require macOS${NC}"
    exit 1
fi

# Check if Xcode is installed
if ! command -v xcodebuild &> /dev/null; then
    echo -e "${RED}❌ Xcode is required for iOS builds${NC}"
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

# Install required targets
echo "📦 Checking Rust targets..."
check_target "aarch64-apple-ios"         # iOS device (ARM64)
check_target "x86_64-apple-ios"          # iOS simulator (Intel)
check_target "aarch64-apple-ios-sim"     # iOS simulator (Apple Silicon)

# Create output directory
OUTPUT_DIR="target/ios"
mkdir -p "$OUTPUT_DIR"

# Build for iOS device (ARM64)
echo -e "${BLUE}🔨 Building for iOS device (aarch64-apple-ios)...${NC}"
cargo build --release --target aarch64-apple-ios

# Build for iOS simulator (Intel)
echo -e "${BLUE}🔨 Building for iOS simulator Intel (x86_64-apple-ios)...${NC}"
cargo build --release --target x86_64-apple-ios

# Build for iOS simulator (Apple Silicon)
echo -e "${BLUE}🔨 Building for iOS simulator Apple Silicon (aarch64-apple-ios-sim)...${NC}"
cargo build --release --target aarch64-apple-ios-sim

# Copy device binary
echo "📋 Copying iOS device binary..."
cp "target/aarch64-apple-ios/release/libspdfcore_ffi.a" "$OUTPUT_DIR/libspdfcore_ffi_device.a"

# Create universal simulator binary
echo "🔗 Creating universal iOS simulator binary..."
lipo -create \
    "target/x86_64-apple-ios/release/libspdfcore_ffi.a" \
    "target/aarch64-apple-ios-sim/release/libspdfcore_ffi.a" \
    -output "$OUTPUT_DIR/libspdfcore_ffi_simulator.a"

# Create XCFramework directory structure
XCFRAMEWORK_DIR="$OUTPUT_DIR/spdfcore.xcframework"
rm -rf "$XCFRAMEWORK_DIR"

echo "📦 Creating XCFramework..."

# Create XCFramework
xcodebuild -create-xcframework \
    -library "$OUTPUT_DIR/libspdfcore_ffi_device.a" -headers "." \
    -library "$OUTPUT_DIR/libspdfcore_ffi_simulator.a" -headers "." \
    -output "$XCFRAMEWORK_DIR"

# Copy header file to output directory
cp "spdfcore.h" "$OUTPUT_DIR/"

# Create Info.plist for the framework
cat > "$OUTPUT_DIR/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>spdfcore</string>
    <key>CFBundleIdentifier</key>
    <string>com.spdfcore.framework</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>spdfcore</string>
    <key>CFBundlePackageType</key>
    <string>FMWK</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>MinimumOSVersion</key>
    <string>11.0</string>
</dict>
</plist>
EOF

# Verify binaries
echo "🔍 Verifying iOS binaries..."
echo "Device binary:"
file "$OUTPUT_DIR/libspdfcore_ffi_device.a"
echo "Simulator binary:"
file "$OUTPUT_DIR/libspdfcore_ffi_simulator.a"
lipo -info "$OUTPUT_DIR/libspdfcore_ffi_simulator.a"

echo -e "${GREEN}✅ iOS build complete!${NC}"
echo "📁 Output files:"
echo "  - $OUTPUT_DIR/spdfcore.xcframework/ (XCFramework for Xcode)"
echo "  - $OUTPUT_DIR/libspdfcore_ffi_device.a (iOS device ARM64)"
echo "  - $OUTPUT_DIR/libspdfcore_ffi_simulator.a (iOS simulator universal)"
echo "  - $OUTPUT_DIR/spdfcore.h (Header file)"
echo "  - $OUTPUT_DIR/Info.plist (Framework info)"
echo ""
echo -e "${BLUE}💡 Usage in Xcode:${NC}"
echo "  1. Drag spdfcore.xcframework into your Xcode project"
echo "  2. Add spdfcore.h to your project"
echo "  3. Import in your code: #import \"spdfcore.h\""