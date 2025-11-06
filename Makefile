# Makefile for spdfcore cross-platform builds
# Supports macOS, iOS, and Android targets

.PHONY: help clean test mac ios android all setup install-targets check-deps header

# Default target
help:
	@echo "🔧 spdfcore Build System"
	@echo ""
	@echo "Available targets:"
	@echo "  help          - Show this help message"
	@echo "  setup         - Install required Rust targets and dependencies"
	@echo "  check-deps    - Check if all dependencies are installed"
	@echo "  header        - Generate C header file using cbindgen"
	@echo ""
	@echo "Build targets:"
	@echo "  mac           - Build for macOS (universal binary)"
	@echo "  ios           - Build for iOS (device + simulator XCFramework)"
	@echo "  android       - Build for Android (all architectures)"
	@echo "  all           - Build for all platforms"
	@echo ""
	@echo "Target installation:"
	@echo "  install-targets         - Install macOS/iOS targets"
	@echo "  install-android-targets - Install Android targets"
	@echo "  install-all-targets     - Install all targets"
	@echo ""
	@echo "Development:"
	@echo "  test          - Run Rust tests"
	@echo "  test-ffi      - Test FFI library with Python"
	@echo "  binary        - Build CLI binary and show usage"
	@echo "  run           - Run CLI binary with cargo"
	@echo "  clean         - Clean build artifacts"
	@echo "  clean-all     - Clean everything including target directories"
	@echo ""
	@echo "Quality:"
	@echo "  fmt           - Format code"
	@echo "  clippy        - Run clippy linter"
	@echo "  check         - Check code without building"
	@echo ""
	@echo "Release:"
	@echo "  release       - Build optimized release for current platform"
	@echo "  package       - Create distribution packages"

# Setup and dependency management
setup: install-targets
	@echo "🚀 Setting up spdfcore development environment..."
	@echo "✅ Setup complete!"

install-targets:
	@echo "📦 Installing Rust targets..."
	rustup target add x86_64-apple-darwin
	rustup target add aarch64-apple-darwin
	rustup target add aarch64-apple-ios
	rustup target add x86_64-apple-ios
	rustup target add aarch64-apple-ios-sim

install-android-targets:
	@echo "📦 Installing Android Rust targets..."
	@echo "This may take a while depending on your network connection..."
	rustup target add aarch64-linux-android
	rustup target add armv7-linux-androideabi
	rustup target add i686-linux-android
	rustup target add x86_64-linux-android

install-all-targets: install-targets install-android-targets

check-deps:
	@echo "🔍 Checking dependencies..."
	@command -v rustc >/dev/null 2>&1 || { echo "❌ Rust not installed. Install from https://rustup.rs/"; exit 1; }
	@command -v cargo >/dev/null 2>&1 || { echo "❌ Cargo not installed"; exit 1; }
	@echo "✅ Rust $(shell rustc --version)"
	@echo "✅ Cargo $(shell cargo --version)"
	@if [[ "$$OSTYPE" == "darwin"* ]]; then \
		command -v xcodebuild >/dev/null 2>&1 || { echo "⚠️  Xcode not installed (required for iOS builds)"; }; \
		if command -v xcodebuild >/dev/null 2>&1; then echo "✅ Xcode $(shell xcodebuild -version | head -1)"; fi; \
	fi
	@echo "🔍 Checking qpdf..."
	@command -v qpdf >/dev/null 2>&1 || { echo "❌ qpdf not installed. Run: brew install qpdf"; exit 1; }
	@echo "✅ qpdf $(shell qpdf --version | head -1)"

# Header generation
header:
	@echo "📄 Generating C header file..."
	@./scripts/generate-header.sh

# Platform-specific builds
mac: header
	@echo "🍎 Building for macOS..."
	@./scripts/build-mac.sh

ios: header
	@echo "📱 Building for iOS..."
	@./scripts/build-ios.sh

android:
	@echo "🤖 Building for Android..."
	@./scripts/build-android.sh

# Build all platforms
all: mac ios android
	@echo "🎉 All platforms built successfully!"

# Development targets
test:
	@echo "🧪 Running Rust tests..."
	cargo test

test-ffi:
	@echo "🐍 Testing FFI with Python..."
	@if [ -f "mobile_test.py" ]; then \
		python3 mobile_test.py; \
	else \
		echo "❌ mobile_test.py not found"; \
		exit 1; \
	fi

# Binary build and run
binary:
	@echo "🔨 Building spdfcore CLI binary..."
	cargo build --release --bin spdfcore
	@echo "✅ Binary built successfully!"
	@echo ""
	@echo "🚀 How to run the binary:"
	@echo "  ./target/release/spdfcore --help"
	@echo "  cargo run --bin spdfcore -- --help"
	@echo ""

run:
	@echo "🏃 Running spdfcore CLI..."
	cargo run --bin spdfcore

check:
	@echo "🔍 Checking code..."
	cargo check

fmt:
	@echo "🎨 Formatting code..."
	cargo fmt

clippy:
	@echo "📎 Running clippy..."
	cargo clippy -- -D warnings

# Build targets
release:
	@echo "🚀 Building optimized release..."
	cargo build --release

debug:
	@echo "🔧 Building debug version..."
	cargo build

# Cleaning
clean:
	@echo "🧹 Cleaning build artifacts..."
	cargo clean

clean-all: clean
	@echo "🧹 Cleaning all artifacts..."
	rm -rf target/mac target/ios target/android
	rm -f *.dylib *.so *.a

# Package for distribution
package: all
	@echo "📦 Creating distribution packages..."
	@mkdir -p dist
	@# macOS package
	@if [ -d "target/mac" ]; then \
		tar -czf dist/spdfcore-mac.tar.gz -C target mac; \
		echo "✅ Created dist/spdfcore-mac.tar.gz"; \
	fi
	@# iOS package
	@if [ -d "target/ios" ]; then \
		tar -czf dist/spdfcore-ios.tar.gz -C target ios; \
		echo "✅ Created dist/spdfcore-ios.tar.gz"; \
	fi
	@# Android package
	@if [ -d "target/android" ]; then \
		tar -czf dist/spdfcore-android.tar.gz -C target android; \
		echo "✅ Created dist/spdfcore-android.tar.gz"; \
	fi
	@echo "📁 Distribution packages created in dist/"

# Information targets
info:
	@echo "📊 Project Information"
	@echo "Repository: $(shell pwd)"
	@echo "Rust version: $(shell rustc --version)"
	@echo "Cargo version: $(shell cargo --version)"
	@echo ""
	@echo "📱 Installed Rust targets:"
	@rustup target list --installed | grep -E "(apple|android)" || echo "No mobile targets installed"
	@echo ""
	@echo "📁 Build outputs:"
	@if [ -d "target/mac" ]; then echo "✅ macOS build exists"; else echo "❌ macOS build missing"; fi
	@if [ -d "target/ios" ]; then echo "✅ iOS build exists"; else echo "❌ iOS build missing"; fi
	@if [ -d "target/android" ]; then echo "✅ Android build exists"; else echo "❌ Android build missing"; fi

# Development workflow shortcuts
dev: fmt clippy test
	@echo "🛠️  Development checks complete!"

ci: check clippy test
	@echo "🔄 CI checks complete!"

# Platform-specific shortcuts for quick testing
mac-test: mac test-ffi
	@echo "🍎 macOS build and test complete!"

# Advanced targets
benchmark:
	@echo "⚡ Running benchmarks..."
	cargo bench

doc:
	@echo "📚 Generating documentation..."
	cargo doc --open

# Security audit
audit:
	@echo "🔒 Running security audit..."
	@if command -v cargo-audit >/dev/null 2>&1; then \
		cargo audit; \
	else \
		echo "Install cargo-audit with: cargo install cargo-audit"; \
	fi

# Update dependencies
update:
	@echo "📝 Updating dependencies..."
	cargo update

# Binary targets
build-binary:
	@echo "Building CLI binary..."
	cargo build --release --bin spdfcore
	@echo "Binary built at: target/release/spdfcore"
	@echo ""
	@echo "Usage examples:"
	@echo "  cargo run --bin spdfcore -- --help"
	@echo "  cargo run --bin spdfcore -- info path/to/file.pdf"
	@echo "  cargo run --bin spdfcore -- merge file1.pdf file2.pdf output.pdf"
	@echo "  cargo run --bin spdfcore -- split input.pdf output.pdf start_page end_page"
	@echo "  cargo run --bin spdfcore -- split-at input.pdf output_prefix page_number"

test-binary:
	@echo "Testing binary with help command..."
	cargo run --bin spdfcore -- --help

run-binary:
	@echo "Run binary with: cargo run --bin spdfcore -- [command] [args]"
	@echo "Example: cargo run --bin spdfcore -- info test.pdf"

binary: build-binary test-binary