# KDB+ Parquet Reader

A high-performance Rust library that reads Parquet files using Polars and exposes them to KDB+/q via FFI.

## Features

- Fast Parquet reading using Polars (optimized with projection pushdown, predicate pushdown, and parallel reading)
- Seamless integration with KDB+/q
- Support for multiple data types: boolean, int32, int64, float32, float64, string/symbol, date, datetime, time, duration
- Automatic null handling
- Memory-efficient streaming for large files

## Prerequisites

- Rust toolchain (1.70+)
- KDB+/q installed
- Parquet files to read

## Building

### 1. Build the shared library

```bash
cd kdb_parquet_reader
cargo build --release
```

This will create the shared library at:
- **Linux**: `target/release/libkdb_parquet_reader.so`
- **macOS**: `target/release/libkdb_parquet_reader.dylib`
- **Windows**: `target/release/kdb_parquet_reader.dll`

### 2. Optional: Copy to a convenient location

```bash
# Linux/macOS
cp target/release/libkdb_parquet_reader.so /path/to/your/kdb/libs/
# or for macOS
cp target/release/libkdb_parquet_reader.dylib /path/to/your/kdb/libs/
```

## Usage in KDB+/q

### Loading the Library

```q
/ Load the function from the shared library
/ Syntax: `library_path 2: (function_name; argument_count)

/ Linux
read_parquet_fn: `./target/release/libkdb_parquet_reader.so 2: (`read_parquet; 1)

/ macOS
read_parquet_fn: `./target/release/libkdb_parquet_reader.dylib 2: (`read_parquet; 1)

/ Windows
read_parquet_fn: `./target/release/kdb_parquet_reader.dll 2: (`read_parquet; 1)
```

### Reading a Parquet File

```q
/ Read a parquet file by passing the file path as a symbol
table: read_parquet_fn[`:/path/to/file.parquet]

/ Or as a string
table: read_parquet_fn[":/path/to/file.parquet"]

/ Display the table
table

/ Get table metadata
meta table

/ Query the data
select from table where col1 > 100
```

### Complete Example

```q
/ Load the library
read_parquet: `libkdb_parquet_reader 2: (`read_parquet; 1)

/ Read a parquet file
data: read_parquet[`:/data/sales.parquet]

/ Show first 10 rows
10#data

/ Show column types
meta data

/ Perform queries
select sum amount by region from data where date > 2024.01.01

/ Join with other tables
data lj other_table

/ Save to KDB+ format if needed
`:output/data.kdb set data
```

## Supported Data Types

| Polars Type | KDB+ Type | Notes |
|-------------|-----------|-------|
| Boolean | boolean | Nulls mapped to 0Ng |
| Int32 | int | Nulls mapped to 0Ni |
| Int64 | long | Nulls mapped to 0Nj |
| Float32 | real | Nulls mapped to 0Ne |
| Float64 | float | Nulls mapped to 0Nf |
| String | symbol | Nulls mapped to empty symbol |
| Date | date | Native date type |
| Datetime | timestamp | Nanosecond precision |
| Time | time | Millisecond precision |
| Duration | long | Nanoseconds |

## Performance Tips

1. **Column Selection**: If you only need specific columns, consider filtering in KDB+ after loading, or create a wrapper function that uses Polars' lazy evaluation with projection pushdown.

2. **Large Files**: Polars handles large files efficiently through parallel reading and memory mapping. The library automatically benefits from Polars' optimizations.

3. **Memory**: For very large datasets, consider reading in chunks if needed, or use KDB+'s built-in partitioning after loading.

## Error Handling

If there's an error reading the file or converting data, the function will return a KDB+ error:

```q
/ Example error handling
.[read_parquet; enlist `:/bad/path.parquet; {`error: x}]
```

Common errors:
- File not found
- Invalid Parquet file
- Unsupported data type
- Memory allocation failure

## Development

### Running Tests

```bash
cargo test
```

### Debug Build

```bash
cargo build
# Use target/debug/libkdb_parquet_reader.so
```

### Adding New Data Types

To add support for new Polars data types, modify the `series_to_k_list` function in `src/lib.rs`:

```rust
match series.dtype() {
    YourNewType => {
        // Convert to appropriate KDB+ type
        // Return K list
    }
    // ... existing types
}
```

## Architecture

```
┌─────────────────────────────────────────┐
│          KDB+/q Process                 │
│  ┌───────────────────────────────────┐  │
│  │  q code calls read_parquet()      │  │
│  └────────────┬──────────────────────┘  │
└───────────────┼─────────────────────────┘
                │ FFI Call
┌───────────────▼─────────────────────────┐
│     Rust Shared Library (.so)          │
│  ┌───────────────────────────────────┐  │
│  │  1. Extract file path from K obj  │  │
│  │  2. Read Parquet with Polars      │  │
│  │  3. Convert DataFrame → K table   │  │
│  │  4. Return K table to q           │  │
│  └───────────────────────────────────┘  │
│                                         │
│  Libraries: Polars + kdbplus crate     │
└─────────────────────────────────────────┘
```

## Troubleshooting

### Library not loading

- Ensure the path to the .so/.dylib/.dll is correct
- Check file permissions (`chmod +x` if needed)
- Verify Rust library was built for the correct architecture

### Type conversion errors

- Check the Parquet file schema
- Some complex nested types may not be supported yet
- Use `parquet-tools` or similar to inspect the file

### Performance issues

- Ensure you're using release build (`--release` flag)
- Check if the Parquet file has proper row group statistics
- Consider the parallelism strategies in Polars

## License

MIT

## Contributing

Contributions welcome! Please feel free to submit issues or pull requests.
