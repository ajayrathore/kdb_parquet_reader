# Setup Guide for KDB+ Parquet Reader

## Prerequisites

### 1. Xcode Command Line Tools (macOS only)

**You MUST agree to the Xcode license before building:**

```bash
sudo xcodebuild -license
```

Press space to scroll through the license, then type `agree`.

If you don't have Xcode command line tools installed:

```bash
xcode-select --install
```

### 2. Rust Toolchain

This project requires Rust 1.70 or newer.

**Check your current version:**
```bash
rustc --version
cargo --version
```

**If you need to update Rust:**
```bash
rustup update stable
rustup default stable
```

**If you don't have Rust installed:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 3. KDB+/q

You need a working installation of KDB+/q to use the library.

Download from: https://kx.com/kdb-personal-edition-download/

## Building the Library

### Quick Build

```bash
cd kdb_parquet_reader

# First time: Agree to Xcode license (macOS)
sudo xcodebuild -license

# Build the library
./build.sh
```

### Manual Build

```bash
# Release build (recommended for production)
cargo build --release

# Debug build (for development)
cargo build

# Run tests
cargo test
```

### Build Output

After a successful build, find the shared library at:

- **macOS (Intel)**: `target/release/libkdb_parquet_reader.dylib`
  - Note: Build script also creates `libkdb_parquet_reader.so` symlink (KDB+ requirement)
- **macOS (Apple Silicon)**: `target/release/libkdb_parquet_reader.dylib`
  - Note: Build script also creates `libkdb_parquet_reader.so` symlink (KDB+ requirement)
- **Linux**: `target/release/libkdb_parquet_reader.so`
- **Windows**: `target/release/kdb_parquet_reader.dll`

**Important**: On macOS, KDB+ expects `.so` files even though the system uses `.dylib`. The build script automatically creates a symlink for compatibility.

## Verifying the Build

```bash
# Check that the library file exists
ls -lh target/release/libkdb_parquet_reader.*

# On macOS, check the library architecture
file target/release/libkdb_parquet_reader.dylib

# Verify it can be loaded (should show library dependencies)
otool -L target/release/libkdb_parquet_reader.dylib  # macOS
ldd target/release/libkdb_parquet_reader.so          # Linux
```

## Common Issues

### Issue: "linking with `cc` failed: exit status: 69"

**Solution:** You haven't agreed to the Xcode license:
```bash
sudo xcodebuild -license
```

### Issue: "this version of Cargo is older than the `2024` edition"

**Solution:** Update Rust:
```bash
rustup update stable
rustup default stable
```

### Issue: "command not found: rustc"

**Solution:** Install Rust:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Issue: "dlopen ... .so (no such file)" on macOS

**Symptom**: Error mentions looking for `.so` file even though you have `.dylib`

**Solution**: KDB+ on macOS expects `.so` files. Create symlink:
```bash
cd target/release
ln -sf libkdb_parquet_reader.dylib libkdb_parquet_reader.so
```

Or rebuild with the build script which does this automatically:
```bash
./build.sh
```

### Issue: Library loads in q but function returns error

**Possible causes:**
- Parquet file doesn't exist or is corrupted
- File path is incorrect
- Unsupported data type in Parquet file
- Memory allocation failure

**Debugging:**
```q
/ Try with error handling
.[read_parquet; enlist `:/path/to/file.parquet; {`error: x}]

/ Check file exists in shell first
\ls /path/to/file.parquet
```

### Issue: "dyld: Library not loaded" (macOS)

This usually means the library was built for a different architecture.

**Solution:** Ensure you're using the right Rust target:
```bash
# For Apple Silicon (M1/M2/M3)
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# For Intel Macs
rustup target add x86_64-apple-darwin
cargo build --release --target x86_64-apple-darwin
```

## Development Setup

For active development:

```bash
# Install rust-analyzer for IDE support
rustup component add rust-analyzer

# Install rustfmt for code formatting
rustup component add rustfmt

# Install clippy for linting
rustup component add clippy

# Run clippy
cargo clippy

# Format code
cargo fmt
```

## Testing with Sample Data

Create a test Parquet file using Python:

```python
import pandas as pd

# Create sample data
df = pd.DataFrame({
    'id': range(1, 1001),
    'name': [f'User_{i}' for i in range(1, 1001)],
    'value': [i * 1.5 for i in range(1, 1001)],
    'active': [i % 2 == 0 for i in range(1, 1001)]
})

# Save to Parquet
df.to_parquet('test_data.parquet', index=False)
print("Created test_data.parquet")
```

Then test in q:

```q
q)read_parquet: `:target/release/libkdb_parquet_reader.dylib 2: (`read_parquet; 1)
q)data: read_parquet[`:test_data.parquet]
q)show 5#data
id name   value active
----------------------
1  User_1 1.5   0
2  User_2 3     1
3  User_3 4.5   0
4  User_4 6     1
5  User_5 7.5   0
```

## Performance Tuning

### Build with Optimizations

For maximum performance:

```toml
# Add to Cargo.toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

Then rebuild:
```bash
cargo build --release
```

### Polars Configuration

Polars automatically uses:
- Parallel reading (based on CPU cores)
- Memory mapping for large files
- Predicate and projection pushdown

No additional configuration needed!

## Next Steps

1. Review [QUICKSTART.md](QUICKSTART.md) for basic usage
2. Check [README.md](README.md) for detailed documentation
3. Examine [example.q](example.q) for usage patterns
4. Start integrating with your KDB+ workflows!

## Support

If you encounter issues:
1. Check this guide for common solutions
2. Verify all prerequisites are installed
3. Try a simple test case first
4. Review error messages carefully
5. Create an issue with full error output and system info
