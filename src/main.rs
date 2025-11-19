use std::io::{self, Read};

use serde_json::{json, Value};

fn main() {
    // ---- read stdin ----
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    let input: Value = serde_json::from_str(&buf)
        .unwrap_or_else(|_| json!([]));

    // ---- parse new simplified array format inputs ----
    let Some(input_array) = input.as_array() else {
        eprintln!(r#"{{"error": "input must be a JSON array"}}"#);
        return;
    };
    
    // Extract value from position 0 (can be any type)
    let Some(value) = input_array.get(0) else {
        eprintln!(r#"{{"error": "missing required value parameter at position 0"}}"#);
        return;
    };

    // ---- Stringify the value ----
    match serde_json::to_string(value) {
        Ok(stringified) => {
            // Success: output the stringified value as array
            let output = json!([stringified]);
            println!("{}", output.to_string());
        }
        Err(e) => {
            // Error: output to stderr as simplified array format
            let error_output = json!([
                {
                    "error": format!("failed to stringify value: {}", e)
                }
            ]);
            eprintln!("{}", error_output.to_string());
        }
    }
}