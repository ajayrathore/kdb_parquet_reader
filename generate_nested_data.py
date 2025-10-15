#!/usr/bin/env python3
"""
Generate Parquet files with nested structures for testing
"""

import pandas as pd
import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from datetime import datetime

# Create nested data using PyArrow (more control over schema)
n_rows = 100

# Simple arrays for base data
ids = list(range(1, n_rows + 1))
names = [f'User_{i}' for i in range(1, n_rows + 1)]
amounts = np.random.uniform(100, 10000, n_rows).tolist()

# Nested list (array) - each row has a list of values
tags = [
    ['tag' + str(j) for j in np.random.choice(range(1, 20), size=np.random.randint(1, 5), replace=False)]
    for i in range(n_rows)
]

# Nested list of numbers
scores = [
    np.random.uniform(0, 100, size=np.random.randint(3, 8)).tolist()
    for i in range(n_rows)
]

# Nested struct (like a dictionary/record per row)
addresses = [
    {
        'street': f'{np.random.randint(1, 999)} Main St',
        'city': np.random.choice(['New York', 'San Francisco', 'Chicago', 'Boston', 'Seattle']),
        'zipcode': str(np.random.randint(10000, 99999)),
        'country': 'USA'
    }
    for i in range(n_rows)
]

# Nested struct with numbers
metrics = [
    {
        'revenue': float(np.random.uniform(1000, 50000)),
        'profit': float(np.random.uniform(100, 10000)),
        'margin': float(np.random.uniform(0.1, 0.5)),
        'count': int(np.random.randint(10, 1000))
    }
    for i in range(n_rows)
]

# Map/Dictionary type (key-value pairs)
# Note: Maps are tricky in Parquet, we'll use struct instead
attributes = [
    {
        'color': np.random.choice(['red', 'blue', 'green', 'yellow']),
        'size': np.random.choice(['small', 'medium', 'large']),
        'priority': np.random.choice(['low', 'medium', 'high'])
    }
    for i in range(n_rows)
]

# List of structs
transactions = [
    [
        {'tx_id': j, 'amount': float(np.random.uniform(10, 1000)), 'timestamp': int(1704067200 + j * 3600)}
        for j in range(np.random.randint(1, 5))
    ]
    for i in range(n_rows)
]

print("Creating PyArrow schema with nested types...")

# Define the schema explicitly
schema = pa.schema([
    ('id', pa.int64()),
    ('name', pa.string()),
    ('amount', pa.float64()),

    # List of strings
    ('tags', pa.list_(pa.string())),

    # List of floats
    ('scores', pa.list_(pa.float64())),

    # Struct (nested record)
    ('address', pa.struct([
        ('street', pa.string()),
        ('city', pa.string()),
        ('zipcode', pa.string()),
        ('country', pa.string())
    ])),

    # Struct with numeric fields
    ('metrics', pa.struct([
        ('revenue', pa.float64()),
        ('profit', pa.float64()),
        ('margin', pa.float64()),
        ('count', pa.int64())
    ])),

    # Struct (like a map)
    ('attributes', pa.struct([
        ('color', pa.string()),
        ('size', pa.string()),
        ('priority', pa.string())
    ])),

    # List of structs
    ('transactions', pa.list_(pa.struct([
        ('tx_id', pa.int64()),
        ('amount', pa.float64()),
        ('timestamp', pa.int64())
    ])))
])

# Create the table
table = pa.table({
    'id': ids,
    'name': names,
    'amount': amounts,
    'tags': tags,
    'scores': scores,
    'address': addresses,
    'metrics': metrics,
    'attributes': attributes,
    'transactions': transactions
}, schema=schema)

# Write to parquet
output_file = 'test_nested.parquet'
pq.write_table(table, output_file)

print(f"\n✓ Created {output_file}")
print(f"  Rows: {len(table)}")
print(f"  Columns: {len(table.column_names)}")

print("\nSchema:")
print("=" * 80)
print(table.schema)

print("\nFirst 3 rows (as dict):")
print("=" * 80)
for i in range(3):
    row_dict = {col: table.column(col)[i].as_py() for col in table.column_names}
    print(f"\nRow {i}:")
    for key, value in row_dict.items():
        if isinstance(value, list) and len(value) > 3:
            print(f"  {key}: {value[:3]}... (truncated)")
        elif isinstance(value, dict):
            print(f"  {key}:")
            for k, v in value.items():
                print(f"    {k}: {v}")
        else:
            print(f"  {key}: {value}")

import os
size_kb = os.path.getsize(output_file) / 1024
print(f"\nFile size: {size_kb:.2f} KB")

# Create a simpler nested example
print("\n" + "=" * 80)
print("Creating simpler nested example...")

simple_nested_data = {
    'id': list(range(1, 21)),
    'name': [f'Item_{i}' for i in range(1, 21)],

    # Simple list of integers
    'numbers': [[i, i*2, i*3] for i in range(1, 21)],

    # Struct with just 2 fields
    'info': [
        {'category': np.random.choice(['A', 'B', 'C']), 'value': float(i * 10)}
        for i in range(1, 21)
    ]
}

simple_schema = pa.schema([
    ('id', pa.int64()),
    ('name', pa.string()),
    ('numbers', pa.list_(pa.int64())),
    ('info', pa.struct([
        ('category', pa.string()),
        ('value', pa.float64())
    ]))
])

simple_table = pa.table(simple_nested_data, schema=simple_schema)
simple_output = 'test_nested_simple.parquet'
pq.write_table(simple_table, simple_output)

print(f"\n✓ Created {simple_output}")
print(f"  Rows: {len(simple_table)}")
print("\nSchema:")
print(simple_table.schema)

print("\nFirst 5 rows:")
for i in range(5):
    row = {col: simple_table.column(col)[i].as_py() for col in simple_table.column_names}
    print(f"  {row}")

print("\n" + "=" * 80)
print("Nested parquet files created successfully!")
print("=" * 80)

print("\nNote: Nested structures may not be fully supported yet.")
print("You can test with:")
print('  q)read_parquet: `:/Users/ajayrathore/code/kdb_parquet_reader/target/release/libkdb_parquet_reader 2: (`read_parquet; 1)')
print(f'  q)nested: read_parquet[`:{os.path.abspath(simple_output)}]')
print(f'  q)complex: read_parquet[`:{os.path.abspath(output_file)}]')

print("\nIf you get 'Unsupported data type' errors, that's expected.")
print("Nested types require additional implementation in the Rust code.")
