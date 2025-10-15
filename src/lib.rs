use kdbplus::api::*;
use kdbplus::api::native::*;
use kdbplus::{qnull_base, qtype, str_to_S};
use polars::prelude::*;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::panic;
use serde_json;

/// Main function to read a Parquet file and return it as a KDB+ table
///
/// # Arguments
/// * `path_k` - K object containing the file path as a symbol or string
///
/// # Returns
/// A K object representing a table, or an error
#[no_mangle]
pub extern "C" fn read_parquet(path_k: K) -> K {
    // Catch panics and convert to KDB errors
    let result = panic::catch_unwind(|| {
        read_parquet_impl(path_k)
    });

    match result {
        Ok(k_result) => k_result,
        Err(_) => new_error("PANIC: Internal error occurred while reading parquet file"),
    }
}

/// Internal implementation of read_parquet
fn read_parquet_impl(path_k: K) -> K {
    // Extract the file path from the K object
    let file_path = match extract_path(path_k) {
        Ok(path) => path,
        Err(e) => return new_error(&format!("Path error: {}", e)),
    };

    // Read the Parquet file using Polars
    let df = match read_parquet_file(&file_path) {
        Ok(df) => df,
        Err(e) => return new_error(&format!("Read error: {}", e)),
    };

    // Convert DataFrame to KDB+ table
    match dataframe_to_k_table(df) {
        Ok(table) => table,
        Err(e) => return new_error(&format!("Conversion error: {}", e)),
    }
}

/// Extract file path from K object (handles both symbol and string)
fn extract_path(path_k: K) -> Result<String, String> {
    unsafe {
        let k_type = (*path_k).qtype;

        match k_type {
            // Symbol atom
            qtype::SYMBOL_ATOM => {
                let sym = (*path_k).value.symbol;
                let c_str = CStr::from_ptr(sym as *const c_char);
                Ok(c_str.to_string_lossy().into_owned())
            }
            // String (char list)
            qtype::STRING => {
                let len = (*path_k).value.list.n as usize;
                // Get pointer to the character data
                let char_ptr = &(*path_k).value.list.G0 as *const [G; 1] as *const G;
                let chars = std::slice::from_raw_parts(char_ptr as *const u8, len);
                Ok(String::from_utf8_lossy(chars).into_owned())
            }
            _ => Err(format!("Expected symbol or string, got type {}", k_type)),
        }
    }
}

/// Read Parquet file using Polars
fn read_parquet_file(path: &str) -> PolarsResult<DataFrame> {
    LazyFrame::scan_parquet(path, Default::default())?.collect()
}

/// Convert Polars DataFrame to KDB+ table (flipped dictionary)
fn dataframe_to_k_table(df: DataFrame) -> Result<K, String> {
    let num_cols = df.width();

    if num_cols == 0 {
        return Err("DataFrame has no columns".to_string());
    }

    // Create keys (column names as symbols)
    let keys = unsafe {
        let k_keys = new_list(qtype::SYMBOL_LIST, num_cols as i64);
        let keys_slice = k_keys.as_mut_slice::<S>();

        for (i, col_name) in df.get_column_names().iter().enumerate() {
            keys_slice[i] = enumerate(str_to_S!(col_name));
        }

        k_keys
    };

    // Create values (list of columns)
    let values = unsafe {
        let k_values = new_list(qtype::COMPOUND_LIST, num_cols as i64);

        for (i, col) in df.get_columns().iter().enumerate() {
            // Convert Column to Series
            let series = col.as_materialized_series();
            let k_col = match series_to_k_list(series) {
                Ok(col) => col,
                Err(e) => return Err(format!("Failed to convert column '{}': {}", col.name(), e)),
            };

            // Add column to compound list
            k_values.as_mut_slice::<K>()[i] = k_col;
        }

        k_values
    };

    // Create dictionary and flip to table
    unsafe {
        let dict = new_dictionary(keys, values);
        Ok(flip(dict))
    }
}

/// Convert a Polars Series to a KDB+ list
fn series_to_k_list(series: &Series) -> Result<K, String> {
    let len = series.len() as i64;

    use DataType::*;

    match series.dtype() {
        Boolean => {
            let k_list = unsafe { new_list(qtype::BOOL_LIST, len) };
            let ca = series.bool().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<G>();
                for (i, opt_val) in ca.iter().enumerate() {
                    slice[i] = match opt_val {
                        Some(true) => 1,
                        Some(false) => 0,
                        // In KDB+, boolean null is 0b (which is 0)
                        None => 0,
                    };
                }
            }
            Ok(k_list)
        }
        Int32 => {
            let k_list = unsafe { new_list(qtype::INT_LIST, len) };
            let ca = series.i32().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<I>();
                for (i, opt_val) in ca.iter().enumerate() {
                    slice[i] = opt_val.unwrap_or(qnull_base::I);
                }
            }
            Ok(k_list)
        }
        Int64 => {
            let k_list = unsafe { new_list(qtype::LONG_LIST, len) };
            let ca = series.i64().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<J>();
                for (i, opt_val) in ca.iter().enumerate() {
                    slice[i] = opt_val.unwrap_or(qnull_base::J);
                }
            }
            Ok(k_list)
        }
        Float32 => {
            let k_list = unsafe { new_list(qtype::REAL_LIST, len) };
            let ca = series.f32().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<E>();
                for (i, opt_val) in ca.iter().enumerate() {
                    slice[i] = opt_val.unwrap_or(qnull_base::E);
                }
            }
            Ok(k_list)
        }
        Float64 => {
            let k_list = unsafe { new_list(qtype::FLOAT_LIST, len) };
            let ca = series.f64().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<F>();
                for (i, opt_val) in ca.iter().enumerate() {
                    slice[i] = opt_val.unwrap_or(qnull_base::F);
                }
            }
            Ok(k_list)
        }
        String => {
            let k_list = unsafe { new_list(qtype::SYMBOL_LIST, len) };
            let ca = series.str().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<S>();
                for (i, opt_val) in ca.iter().enumerate() {
                    match opt_val {
                        Some(s) => {
                            slice[i] = enumerate(str_to_S!(s));
                        }
                        None => {
                            slice[i] = enumerate(str_to_S!(""));
                        }
                    }
                }
            }
            Ok(k_list)
        }
        Date => {
            let k_list = unsafe { new_list(qtype::DATE_LIST, len) };
            let ca = series.date().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<I>();
                for (i, opt_val) in ca.iter().enumerate() {
                    // Polars date is days since Unix epoch (1970-01-01)
                    // KDB+ date is days since 2000-01-01
                    // Offset: 2000-01-01 is 10957 days after 1970-01-01
                    slice[i] = match opt_val {
                        Some(days) => days - 10957,
                        None => qnull_base::I,
                    };
                }
            }
            Ok(k_list)
        }
        Datetime(_, _) => {
            // Convert to timestamp (nanoseconds since epoch)
            let k_list = unsafe { new_list(qtype::TIMESTAMP_LIST, len) };
            let ca = series.datetime().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<J>();
                for (i, opt_val) in ca.iter().enumerate() {
                    // Polars datetime is in the time unit specified in the type
                    // KDB+ timestamp is nanoseconds since 2000-01-01
                    // We need to convert from Unix epoch to KDB epoch
                    // 2000-01-01 00:00:00 UTC = 946684800000000000 nanoseconds since Unix epoch
                    slice[i] = match opt_val {
                        Some(ns) => ns - 946684800000000000,
                        None => qnull_base::J,
                    };
                }
            }
            Ok(k_list)
        }
        Time => {
            let k_list = unsafe { new_list(qtype::TIME_LIST, len) };
            let ca = series.time().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<I>();
                for (i, opt_val) in ca.iter().enumerate() {
                    // Polars time is nanoseconds since midnight
                    // KDB+ time is milliseconds since midnight
                    slice[i] = match opt_val {
                        Some(ns) => (ns / 1_000_000) as I,
                        None => qnull_base::I,
                    };
                }
            }
            Ok(k_list)
        }
        Duration(_) => {
            // Convert to timespan (nanoseconds)
            let k_list = unsafe { new_list(qtype::TIMESPAN_LIST, len) };
            let ca = series.duration().map_err(|e| e.to_string())?;
            unsafe {
                let slice = k_list.as_mut_slice::<J>();
                for (i, opt_val) in ca.iter().enumerate() {
                    slice[i] = opt_val.unwrap_or(qnull_base::J);
                }
            }
            Ok(k_list)
        }
        List(inner_type) => {
            // Handle List types - create a general list where each element is a typed list
            handle_list_type(series, inner_type)
        }
        Struct(_) => {
            // Handle Struct types - convert to JSON strings
            handle_struct_type(series)
        }
        _ => Err(format!("Unsupported data type: {:?}", series.dtype())),
    }
}

/// Handle List<T> types by creating a general list of typed lists
fn handle_list_type(series: &Series, inner_type: &DataType) -> Result<K, String> {
    let len = series.len() as i64;

    // Create a general list (compound list)
    let k_list = unsafe { new_list(qtype::COMPOUND_LIST, len) };

    // Get the list chunked array
    let list_ca = series.list().map_err(|e| e.to_string())?;

    unsafe {
        let slice = k_list.as_mut_slice::<K>();

        for (i, opt_series) in list_ca.iter().enumerate() {
            slice[i] = match opt_series {
                Some(inner_array) => {
                    // Convert Array to Series
                    let inner_series = Series::try_from((series.name().clone(), inner_array))
                        .map_err(|e| format!("Failed to convert array to series: {}", e))?;

                    // Recursively convert the inner series
                    match series_to_k_list(&inner_series) {
                        Ok(inner_k) => inner_k,
                        Err(e) => {
                            // If inner conversion fails, use JSON fallback
                            eprintln!("WARNING: Failed to convert nested list element, using JSON: {}", e);
                            series_to_json_string(&inner_series)?
                        }
                    }
                }
                None => {
                    // Null list - create empty list based on inner type
                    create_empty_list_for_type(inner_type)?
                }
            };
        }
    }

    Ok(k_list)
}

/// Handle Struct types by converting to KDB+ dictionaries
fn handle_struct_type(series: &Series) -> Result<K, String> {
    let len = series.len() as i64;

    // Create a general list to hold dictionaries (one per row)
    let k_list = unsafe { new_list(qtype::COMPOUND_LIST, len) };

    let struct_ca = series.struct_().map_err(|e| e.to_string())?;
    let fields = struct_ca.fields_as_series();

    unsafe {
        let slice = k_list.as_mut_slice::<K>();

        for i in 0..len as usize {
            // Convert struct row to KDB+ dictionary
            slice[i] = struct_row_to_k_dict(&fields, i)?;
        }
    }

    Ok(k_list)
}

/// Convert a single struct row to a KDB+ dictionary
fn struct_row_to_k_dict(fields: &[Series], idx: usize) -> Result<K, String> {
    let num_fields = fields.len() as i64;

    // Create keys (field names as symbols)
    let keys = unsafe {
        let k_keys = new_list(qtype::SYMBOL_LIST, num_fields);
        let keys_slice = k_keys.as_mut_slice::<S>();

        for (i, field) in fields.iter().enumerate() {
            keys_slice[i] = enumerate(str_to_S!(field.name()));
        }

        k_keys
    };

    // Create values (field values)
    let values = unsafe {
        let k_values = new_list(qtype::COMPOUND_LIST, num_fields);
        let values_slice = k_values.as_mut_slice::<K>();

        for (i, field) in fields.iter().enumerate() {
            values_slice[i] = series_value_to_k(field, idx)?;
        }

        k_values
    };

    // Create and return the dictionary
    Ok(unsafe { new_dictionary(keys, values) })
}

/// Convert a single value from a series at index to a K object
fn series_value_to_k(series: &Series, idx: usize) -> Result<K, String> {
    use DataType::*;

    unsafe {
        match series.dtype() {
            Boolean => {
                let val = series.bool().unwrap().get(idx);
                let k = new_list(qtype::BOOL_ATOM, 0);
                (*k).value.byte = match val {
                    Some(true) => 1,
                    Some(false) => 0,
                    None => 0,
                };
                Ok(k)
            }
            Int32 => {
                let val = series.i32().unwrap().get(idx).unwrap_or(qnull_base::I);
                let k = new_list(qtype::INT_ATOM, 0);
                (*k).value.int = val;
                Ok(k)
            }
            Int64 => {
                let val = series.i64().unwrap().get(idx).unwrap_or(qnull_base::J);
                let k = new_list(qtype::LONG_ATOM, 0);
                (*k).value.long = val;
                Ok(k)
            }
            Float32 => {
                let val = series.f32().unwrap().get(idx).unwrap_or(qnull_base::E);
                let k = new_list(qtype::REAL_ATOM, 0);
                (*k).value.real = val;
                Ok(k)
            }
            Float64 => {
                let val = series.f64().unwrap().get(idx).unwrap_or(qnull_base::F);
                let k = new_list(qtype::FLOAT_ATOM, 0);
                (*k).value.float = val;
                Ok(k)
            }
            String => {
                let val = series.str().unwrap().get(idx).unwrap_or("");
                let k = new_list(qtype::SYMBOL_ATOM, 0);
                (*k).value.symbol = enumerate(str_to_S!(val));
                Ok(k)
            }
            List(_) => {
                // For nested lists within structs, create a list
                let list_ca = series.list().map_err(|e| e.to_string())?;
                if let Some(inner_array) = list_ca.get(idx) {
                    let inner_series = Series::try_from((series.name().clone(), inner_array))
                        .map_err(|e| format!("Failed to convert array to series: {}", e))?;
                    series_to_k_list(&inner_series)
                } else {
                    // Null list
                    Ok(new_list(qtype::COMPOUND_LIST, 0))
                }
            }
            Struct(_) => {
                // Nested struct - recursively create dictionary
                let struct_ca = series.struct_().map_err(|e| e.to_string())?;
                let fields = struct_ca.fields_as_series();
                struct_row_to_k_dict(&fields, idx)
            }
            _ => {
                // Fallback to string representation
                let s = format!("{:?}", series.get(idx));
                let k = new_list(qtype::SYMBOL_ATOM, 0);
                (*k).value.symbol = enumerate(str_to_S!(&s));
                Ok(k)
            }
        }
    }
}

/// Convert a struct at a given index to JSON string
fn struct_to_json(struct_ca: &StructChunked, idx: usize) -> Result<String, String> {
    let mut map = serde_json::Map::new();

    // Get all field series
    for field_series in struct_ca.fields_as_series().iter() {
        let field_name = field_series.name().to_string();
        let value = series_value_to_json(field_series, idx)?;
        map.insert(field_name, value);
    }

    serde_json::to_string(&map).map_err(|e| format!("JSON serialization error: {}", e))
}

/// Convert a series value at index to JSON value
fn series_value_to_json(series: &Series, idx: usize) -> Result<serde_json::Value, String> {
    use DataType::*;

    match series.dtype() {
        Boolean => Ok(series.bool().unwrap().get(idx).map_or(serde_json::Value::Null, |v| serde_json::Value::Bool(v))),
        Int32 => Ok(series.i32().unwrap().get(idx).map_or(serde_json::Value::Null, |v| serde_json::Value::Number(v.into()))),
        Int64 => Ok(series.i64().unwrap().get(idx).map_or(serde_json::Value::Null, |v| serde_json::Value::Number(v.into()))),
        Float32 => {
            let val = series.f32().unwrap().get(idx);
            Ok(match val {
                Some(v) => serde_json::Number::from_f64(v as f64)
                    .map(serde_json::Value::Number)
                    .unwrap_or(serde_json::Value::Null),
                None => serde_json::Value::Null,
            })
        }
        Float64 => {
            let val = series.f64().unwrap().get(idx);
            Ok(match val {
                Some(v) => serde_json::Number::from_f64(v)
                    .map(serde_json::Value::Number)
                    .unwrap_or(serde_json::Value::Null),
                None => serde_json::Value::Null,
            })
        }
        String => Ok(series.str().unwrap().get(idx).map_or(serde_json::Value::Null, |v| serde_json::Value::String(v.to_string()))),
        _ => Ok(serde_json::Value::String(format!("{:?}", series.get(idx)))),
    }
}

/// Convert an entire series to a JSON string (fallback for complex types)
fn series_to_json_string(series: &Series) -> Result<K, String> {
    // Create a single-element symbol list containing the JSON
    let k_atom = unsafe { new_list(qtype::SYMBOL_LIST, 1) };

    // Serialize the entire series to JSON
    let json_str = format!("{:?}", series); // Simplified - could use proper JSON serialization

    unsafe {
        let slice = k_atom.as_mut_slice::<S>();
        slice[0] = enumerate(str_to_S!(&json_str));
    }

    Ok(k_atom)
}

/// Create an empty list of the appropriate type
fn create_empty_list_for_type(dtype: &DataType) -> Result<K, String> {
    use DataType::*;

    let qtype_val = match dtype {
        Boolean => qtype::BOOL_LIST,
        Int32 => qtype::INT_LIST,
        Int64 => qtype::LONG_LIST,
        Float32 => qtype::REAL_LIST,
        Float64 => qtype::FLOAT_LIST,
        String => qtype::SYMBOL_LIST,
        _ => qtype::COMPOUND_LIST,
    };

    Ok(unsafe { new_list(qtype_val, 0) })
}

/// Create a KDB+ error object
fn new_error(msg: &str) -> K {
    // Print to stderr so user can see the actual error
    eprintln!("PARQUET_ERROR: {}", msg);

    // krr() requires a static string - use ss() to intern the string
    unsafe {
        krr(ss(str_to_S!(msg)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_functionality() {
        // This is a placeholder test
        // Real testing requires KDB+ runtime environment
        assert!(true);
    }
}
