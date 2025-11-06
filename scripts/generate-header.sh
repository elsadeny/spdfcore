#!/bin/bash

# Generate C header file using cbindgen
set -e

echo "📄 Generating C header file for spdfcore..."

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check if we're in the project root
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}❌ Please run this script from the project root directory${NC}"
    exit 1
fi

# Check for cbindgen
echo "🔧 Checking for cbindgen..."
if ! command -v cbindgen &> /dev/null; then
    echo -e "${YELLOW}⚠️  cbindgen not found, installing...${NC}"
    cargo install cbindgen
    
    # Check if installation was successful
    if ! command -v cbindgen &> /dev/null; then
        echo -e "${RED}❌ Failed to install cbindgen${NC}"
        exit 1
    fi
else
    echo -e "${GREEN}✅ cbindgen is available${NC}"
fi

# Check for cbindgen config
if [ ! -f "cbindgen.toml" ]; then
    echo -e "${YELLOW}⚠️  cbindgen.toml not found, creating default config...${NC}"
    
    cat > cbindgen.toml << 'EOF'
# cbindgen configuration for spdfcore
language = "C"

# Header settings
header = """/* spdfcore C Header
 * Auto-generated with cbindgen
 * 
 * PDF processing library with split, merge, and manipulation capabilities
 */

#ifndef SPDFCORE_H
#define SPDFCORE_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>"""

trailer = """
#endif /* SPDFCORE_H */"""

# Include settings
include_version = true
tab_width = 4
line_length = 100

# Type settings
usize_is_size_t = true

# Documentation
documentation = true
documentation_style = "doxy"

# Parse settings
parse_deps = true
include_guard = "SPDFCORE_H"

# Output
sys_includes = ["stdarg.h", "stdbool.h", "stdint.h", "stdlib.h"]

[export]
exclude = ["PdfError"]
include = [
    "spdfcore_init",
    "spdfcore_cleanup", 
    "spdfcore_version",
    "pdf_get_page_count",
    "pdf_get_file_size",
    "pdf_validate",
    "pdf_merge_files",
    "pdf_split_by_pages",
    "pdf_split_at_page",
    "pdf_extract_page",
    "free_c_string"
]

[enum]
prefix_with_name = true
EOF
    
    echo -e "${GREEN}✅ Created cbindgen.toml${NC}"
fi

# Generate header file
echo "📄 Generating C header file..."
cbindgen --config cbindgen.toml --crate spdfcore --output spdfcore.h

if [ -f "spdfcore.h" ]; then
    echo -e "${GREEN}✅ Successfully generated spdfcore.h${NC}"
    
    # Show file size and line count
    FILE_SIZE=$(wc -c < spdfcore.h)
    LINE_COUNT=$(wc -l < spdfcore.h)
    
    echo "📊 Header file stats:"
    echo "   📁 Size: $FILE_SIZE bytes"
    echo "   📄 Lines: $LINE_COUNT"
    
    # Show first few function declarations
    echo ""
    echo "🔍 Function declarations preview:"
    grep -n "^[a-zA-Z].*(" spdfcore.h | head -5 | while read line; do
        echo "   $line"
    done
    
    # Copy to common locations
    if [ -d "target/release" ]; then
        cp spdfcore.h target/release/
        echo "📋 Copied to target/release/"
    fi
    
    if [ -d "target/android" ]; then
        cp spdfcore.h target/android/
        echo "📋 Copied to target/android/"
    fi
    
    if [ -d "target/ios" ]; then
        cp spdfcore.h target/ios/
        echo "📋 Copied to target/ios/"
    fi
    
    if [ -d "target/mac" ]; then
        cp spdfcore.h target/mac/
        echo "📋 Copied to target/mac/"
    fi
    
    echo ""
    echo -e "${BLUE}💡 Usage:${NC}"
    echo "   Include in your C/C++ projects:"
    echo "   #include \"spdfcore.h\""
    echo ""
    echo "   Link with the compiled library:"
    echo "   - macOS: libspdfcore_ffi.dylib"
    echo "   - Linux: libspdfcore_ffi.so"
    echo "   - Windows: spdfcore_ffi.dll"
    
else
    echo -e "${RED}❌ Failed to generate header file${NC}"
    echo "Check the error messages above for details"
    exit 1
fi

echo -e "${GREEN}🎉 Header generation complete!${NC}"