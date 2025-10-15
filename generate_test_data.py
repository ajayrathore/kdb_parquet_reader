#!/usr/bin/env python3
"""
Generate test Parquet files for KDB+ Parquet Reader
"""

import pandas as pd
import numpy as np
from datetime import datetime, timedelta

# Create sample data with various types
np.random.seed(42)

n_rows = 1000

data = {
    # Integer types
    'id': np.arange(1, n_rows + 1, dtype=np.int32),
    'user_id': np.arange(1000, 1000 + n_rows, dtype=np.int64),

    # Float types
    'price': np.round(np.random.uniform(10.0, 1000.0, n_rows), 2),
    'quantity': np.random.uniform(0.1, 100.0, n_rows).astype(np.float32),

    # String/Symbol
    'symbol': np.random.choice(['AAPL', 'GOOGL', 'MSFT', 'AMZN', 'TSLA', 'META', 'NVDA'], n_rows),
    'region': np.random.choice(['US', 'EU', 'APAC', 'LATAM'], n_rows),
    'status': np.random.choice(['active', 'pending', 'completed', 'cancelled'], n_rows),

    # Boolean
    'is_verified': np.random.choice([True, False], n_rows),
    'has_discount': np.random.choice([True, False], n_rows),

    # Date
    'trade_date': pd.date_range('2024-01-01', periods=n_rows, freq='h').date,

    # Timestamp
    'timestamp': pd.date_range('2024-01-01', periods=n_rows, freq='30s'),

    # Time (as timedelta)
    'trade_time': [pd.Timedelta(hours=9, minutes=30) + pd.Timedelta(seconds=i*10) for i in range(n_rows)],
}

# Create DataFrame
df = pd.DataFrame(data)

# Add some null values to test null handling
null_indices = np.random.choice(n_rows, size=int(n_rows * 0.05), replace=False)
df.loc[null_indices[:20], 'price'] = np.nan
df.loc[null_indices[20:40], 'quantity'] = np.nan
df.loc[null_indices[40:60], 'symbol'] = None
df.loc[null_indices[60:80], 'is_verified'] = None

# Add calculated fields
df['total_value'] = df['price'] * df['quantity']
df['year'] = pd.to_datetime(df['trade_date']).dt.year
df['month'] = pd.to_datetime(df['trade_date']).dt.month
df['day_of_week'] = pd.to_datetime(df['trade_date']).dt.dayofweek

print("DataFrame Info:")
print("=" * 60)
print(df.info())
print("\nFirst 10 rows:")
print("=" * 60)
print(df.head(10))
print("\nData types:")
print("=" * 60)
print(df.dtypes)
print("\nSummary statistics:")
print("=" * 60)
print(df.describe())

# Save to parquet
import os
output_file = 'test_data.parquet'
df.to_parquet(output_file, index=False, engine='pyarrow')

size_kb = os.path.getsize(output_file) / 1024
print(f"\n✓ Created {output_file}")
print(f"  Rows: {len(df):,}")
print(f"  Columns: {len(df.columns)}")
print(f"  Size: {size_kb:.2f} KB")

# Create a smaller file for quick testing
small_df = df.head(10)
small_output = 'test_data_small.parquet'
small_df.to_parquet(small_output, index=False, engine='pyarrow')
print(f"\n✓ Created {small_output} (10 rows for quick testing)")

# Create a large file for performance testing
large_n = 1_000_000
print(f"\nGenerating large dataset ({large_n:,} rows)...")

large_data = {
    'id': np.arange(1, large_n + 1, dtype=np.int64),
    'value': np.random.randn(large_n),
    'category': np.random.choice(['A', 'B', 'C', 'D', 'E'], large_n),
    'timestamp': pd.date_range('2024-01-01', periods=large_n, freq='s'),
    'amount': np.random.uniform(0, 10000, large_n),
}

large_df = pd.DataFrame(large_data)
large_output = 'test_data_large.parquet'
large_df.to_parquet(large_output, index=False, engine='pyarrow')

import os
size_mb = os.path.getsize(large_output) / (1024 * 1024)
print(f"✓ Created {large_output}")
print(f"  Rows: {len(large_df):,}")
print(f"  Size: {size_mb:.2f} MB")

print("\n" + "=" * 60)
print("Test files created successfully!")
print("=" * 60)
print("\nTo use in KDB+:")
print('  q)read_parquet: `:/Users/ajayrathore/code/kdb_parquet_reader/target/release/libkdb_parquet_reader 2: (`read_parquet; 1)')
print(f'  q)data: read_parquet[`:{os.path.abspath(output_file)}]')
print('  q)meta data')
print('  q)10#data')
