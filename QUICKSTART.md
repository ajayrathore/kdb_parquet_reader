# Quick Start Guide

Get up and running with KDB+ Parquet Reader in 3 steps.

## Step 1: Build the Library

```bash
cd kdb_parquet_reader
./build.sh
```

Or manually:
```bash
cargo build --release
```

## Step 2: Start KDB+

```bash
q
```

## Step 3: Load and Use

```q
/ Load the library (don't include file extension - KDB+ adds it)
/ Works on both macOS and Linux (build script creates .so symlink on macOS)
read_parquet: `:target/release/libkdb_parquet_reader 2: (`read_parquet; 1)

/ Or with absolute path:
read_parquet: `:/full/path/to/kdb_parquet_reader/target/release/libkdb_parquet_reader 2: (`read_parquet; 1)

/ Read a parquet file
data: read_parquet[`:/path/to/your/file.parquet]

/ Query the data
select from data where column > 100
```

## That's it!

You can now read Parquet files directly into KDB+ with high performance.

## Common Operations

```q
/ View table structure
meta data

/ Count rows
count data

/ Get column names
cols data

/ First 10 rows
10#data

/ Aggregations
select avg price, sum quantity by region from data

/ Save to KDB+ format
`:output/data set data
```

## Example with Sample Data

If you don't have a Parquet file, you can create one using Python:

```python
import pandas as pd
import pyarrow.parquet as pq

# Create sample data
df = pd.DataFrame({
    'id': [1, 2, 3, 4, 5],
    'name': ['Alice', 'Bob', 'Charlie', 'David', 'Eve'],
    'amount': [100.5, 200.3, 150.0, 300.7, 250.2],
    'active': [True, True, False, True, False]
})

# Write to parquet
df.to_parquet('sample.parquet', index=False)
```

Then in KDB+:
```q
read_parquet: `:target/release/libkdb_parquet_reader.dylib 2: (`read_parquet; 1)
data: read_parquet[`:sample.parquet]
show data
```

## Performance Notes

- **Fast**: Polars uses parallel reading and optimizations automatically
- **Memory Efficient**: Handles large files that don't fit in memory
- **Type Aware**: Preserves data types from Parquet schema
- **Null Safe**: Properly handles null values

## Troubleshooting

**Library not found:**
- Check the path to the `.dylib` or `.so` file
- Make sure you ran the build command
- Use absolute paths if relative paths don't work

**Parquet file errors:**
- Verify the file exists and is valid Parquet format
- Check file permissions
- Try with a known good Parquet file first

**Type errors:**
- Some complex nested types may not be supported
- Check the error message for details
- See README.md for supported types

## Next Steps

- Read the full [README.md](README.md) for detailed documentation
- Check [example.q](example.q) for more usage patterns
- Integrate with your existing KDB+ workflows
