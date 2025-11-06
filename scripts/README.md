# Build Scripts

This directory contains build scripts for cross-platform compilation of spdfcore.

## Scripts

### Platform Build Scripts
- **`build-mac.sh`** - Build for macOS (Intel + Apple Silicon universal binary)
- **`build-ios.sh`** - Build for iOS (device + simulator XCFramework)
- **`build-android.sh`** - Build for Android (all architectures: ARM64, ARMv7, x86, x86_64)

### Utility Scripts
- **`setup.sh`** - Set up development environment (install dependencies and targets)
- **`check-env.sh`** - Check if environment is properly configured

## Quick Start

1. **Initial Setup:**
   ```bash
   ./scripts/setup.sh
   ```

2. **Check Environment:**
   ```bash
   ./scripts/check-env.sh
   ```

3. **Build for Specific Platform:**
   ```bash
   ./scripts/build-mac.sh      # macOS
   ./scripts/build-ios.sh      # iOS
   ./scripts/build-android.sh  # Android
   ```

## Using Makefile (Recommended)

Instead of running scripts directly, use the Makefile:

```bash
make help           # Show all available commands
make setup          # Set up environment
make check-deps     # Check dependencies
make mac            # Build for macOS
make ios            # Build for iOS
make android        # Build for Android
make all            # Build for all platforms
```

## Output Directories

- **`target/mac/`** - macOS binaries and universal library
- **`target/ios/`** - iOS XCFramework and libraries
- **`target/android/`** - Android libraries for all architectures

## Requirements

### All Platforms
- Rust toolchain (rustc, cargo)
- qpdf (install via `brew install qpdf`)

### iOS (macOS only)
- Xcode with iOS SDK
- iOS Rust targets

### Android
- Android NDK
- ANDROID_NDK_HOME environment variable set

## Integration Examples

Each build script creates platform-specific integration files:

- **macOS**: Universal `.dylib` file + header
- **iOS**: XCFramework + header + Info.plist
- **Android**: `.so` files + Android.mk + CMakeLists.txt + Gradle example

See the individual build script outputs for detailed integration instructions.