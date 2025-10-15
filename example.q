/ Example q script demonstrating KDB+ Parquet Reader usage

/ Determine OS and load appropriate library
/ Note: On macOS, KDB+ expects .so files even though we build .dylib
/ The build script creates a symlink for compatibility
os: `$first string .z.o
libpath: $[os in `l64`l32`l64arm;
    `$":target/release/libkdb_parquet_reader";
    os in `m64`m32`m64arm;
    `$":target/release/libkdb_parquet_reader";  / Uses .so symlink on macOS
    `$":target/release/kdb_parquet_reader"]

/ Load the read_parquet function
/ Syntax: library_path 2: (function_name; num_args)
read_parquet: libpath 2: (`read_parquet; 1)

/ Display loaded function
show "Loaded read_parquet function:"
show read_parquet

/ Example 1: Read a parquet file
/ Replace with your actual parquet file path
/ data: read_parquet[`:/path/to/your/file.parquet]

/ Example 2: Error handling
read_parquet_safe: {[path]
    .[read_parquet; enlist path; {[err]
        show "Error reading parquet: ", err;
        ([] error: enlist err)
    }]
  }

/ Example 3: Helper function to read and display metadata
read_and_describe: {[path]
    show "Reading: ", string path;
    data: read_parquet[path];
    show "Rows: ", string count data;
    show "Columns: ", string count cols data;
    show "Schema:";
    show meta data;
    show "First 5 rows:";
    show 5#data;
    data
  }

/ Example 4: Batch reading multiple files
read_multiple: {[paths]
    {[path]
        show "Reading ", string path;
        (path; read_parquet[path])
    } each paths
  }

/ Example 5: Read and immediately query
read_and_query: {[path; whereclause]
    data: read_parquet[path];
    ?[data; whereclause; 0b; ()]
  }

/ Usage examples (commented out - uncomment and modify for your files):
/
/ / Basic read
/ mydata: read_parquet[`:/data/sales.parquet]
/
/ / Safe read with error handling
/ mydata: read_parquet_safe[`:/data/sales.parquet]
/
/ / Read and describe
/ mydata: read_and_describe[`:/data/sales.parquet]
/
/ / Read multiple files
/ datasets: read_multiple[`:/data/file1.parquet`:/data/file2.parquet]
/
/ / Read and query
/ filtered: read_and_query[`:/data/sales.parquet; enlist (>; `amount; 1000)]
/
/ / Perform aggregations
/ select sum amount, avg price by region from mydata
/
/ / Join with existing kdb table
/ mydata lj `id xkey existing_table
/
/ / Save to kdb format
/ `:output/processed_data set mydata

show "Example script loaded successfully!"
show "Use read_parquet[`:/path/to/file.parquet] to read parquet files"
