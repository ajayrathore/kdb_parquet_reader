#!/bin/bash

# Build script for KDB+ Parquet Reader

set -e  # Exit on error

echo "Building KDB+ Parquet Reader..."

# Parse arguments
BUILD_TYPE="release"
RUN_TESTS=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --debug)
            BUILD_TYPE="debug"
            shift
            ;;
        --test)
            RUN_TESTS=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: $0 [--debug] [--test]"
            exit 1
            ;;
    esac
done

# Build the library
if [ "$BUILD_TYPE" = "release" ]; then
    echo "Building release version..."
    cargo build --release
    BUILD_DIR="target/release"
else
    echo "Building debug version..."
    cargo build
    BUILD_DIR="target/debug"
fi

# Run tests if requested
if [ "$RUN_TESTS" = true ]; then
    echo "Running tests..."
    cargo test
fi

# Determine the library extension based on OS
case "$(uname -s)" in
    Linux*)
        LIB_EXT="so"
        ;;
    Darwin*)
        LIB_EXT="dylib"
        ;;
    MINGW*|MSYS*|CYGWIN*)
        LIB_EXT="dll"
        ;;
    *)
        echo "Unknown operating system"
        exit 1
        ;;
esac

LIB_NAME="libkdb_parquet_reader.$LIB_EXT"
if [ "$(uname -s)" = "MINGW"* ] || [ "$(uname -s)" = "MSYS"* ] || [ "$(uname -s)" = "CYGWIN"* ]; then
    LIB_NAME="kdb_parquet_reader.$LIB_EXT"
fi

LIB_PATH="$BUILD_DIR/$LIB_NAME"

# KDB+ on macOS expects .so files, not .dylib
# Create symlink for compatibility
if [ "$(uname -s)" = "Darwin" ]; then
    echo "Creating .so symlink for KDB+ compatibility..."
    cd "$BUILD_DIR"
    ln -sf libkdb_parquet_reader.dylib libkdb_parquet_reader.so
    cd - > /dev/null
    KDB_LIB_PATH="$BUILD_DIR/libkdb_parquet_reader"
else
    KDB_LIB_PATH="$BUILD_DIR/$LIB_NAME"
fi

echo ""
echo "✓ Build successful!"
echo "Library location: $LIB_PATH"
if [ "$(uname -s)" = "Darwin" ]; then
    echo "KDB+ symlink: $BUILD_DIR/libkdb_parquet_reader.so"
fi
echo ""
echo "To use in KDB+/q:"
echo "  read_parquet: \`$KDB_LIB_PATH 2: (\`read_parquet; 1)"
echo "  data: read_parquet[\`:/path/to/file.parquet]"
echo ""
echo "Or run the example script:"
echo "  q example.q"
