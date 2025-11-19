# Stringify WASM Module

A WebAssembly module for converting any value to its JSON string representation, built with Rust.

## Prerequisites

- wasmtime (install with `brew install wasmtime` on macOS, or download from [wasmtime.dev](https://wasmtime.dev/))
- Rust with nightly toolchain

## Quick Start

1. Install wasmtime: `brew install wasmtime`
2. Build the WASM module: `cargo +nightly component build --release`
3. Run a test: `echo '[{"key": "value"}]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm`

## Building

```bash
cargo +nightly component build --release
```

## Usage

### With wasmtime (Simplified Array Format)

```bash
echo '[{"key": "value"}]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm
```

### Stringifying an object

```bash
echo '[{"name": "John", "age": 30}]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm
```

### Stringifying an array

```bash
echo '[[1, 2, 3, 4, 5]]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm
```

### Stringifying a string

```bash
echo '["hello world"]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm
```

### Stringifying a number

```bash
echo '[42]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm
```

### Stringifying a boolean

```bash
echo '[true]' | wasmtime ./target/wasm32-wasip1/release/stringify.wasm
```

## Input Format

The module expects a simplified JSON array:
- **Position 0**: Any JSON value (object, array, string, number, boolean, null) to stringify

Examples:
```json
[{"key": "value"}]
```

```json
[["nested", "array"]]
```

```json
["simple string"]
```

```json
[42]
```

```json
[true]
```

```json
[null]
```

## Output Format

Returns a simplified JSON array:
- **Position 0**: JSON string representation of the input value

Example:
```json
["{\"key\":\"value\"}"]
```

## Error Handling

If the value cannot be stringified, the module outputs an error to stderr:

```json
[
  {
    "error": "failed to stringify value: ..."
  }
]
```

## Implementation Notes

This is a pure WebAssembly module built with Rust:
- **Rust implementation** - compiled to WebAssembly for cross-platform execution
- **wasmtime execution** - requires wasmtime runtime
- **JSON I/O** - reads JSON from stdin, outputs results to stdout
- **Any type support** - accepts any JSON value type (object, array, string, number, boolean, null)
- **JSON stringification** - converts any value to its JSON string representation using `serde_json::to_string`

The module outputs results in the format: `::starthub:state::{json}` for integration with the StarHub platform.