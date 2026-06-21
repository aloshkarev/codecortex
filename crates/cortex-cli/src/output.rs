//! Output formatting for the CLI (JSON, pretty JSON, YAML, table).
//! Pure functions extracted from main.rs to shrink the god module and centralize formatting.

use anyhow;
use clap::ValueEnum;
use serde_json::Value;

#[cfg(feature = "rich-formats")]
use comfy_table::{Cell, Color, ContentArrangement, Table, presets::UTF8_FULL};

/// Output format for CLI commands
#[derive(Debug, Clone, Copy, Default, ValueEnum)]
pub(crate) enum OutputFormat {
    /// JSON output (default)
    #[default]
    Json,
    /// Pretty JSON with indentation
    JsonPretty,
    /// YAML output
    Yaml,
    /// Table format for tabular data
    Table,
}

pub(crate) fn print_formatted(format: OutputFormat, value: &Value) -> anyhow::Result<()> {
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string(value)?);
        }
        OutputFormat::JsonPretty => {
            println!("{}", serde_json::to_string_pretty(value)?);
        }
        OutputFormat::Yaml => {
            #[cfg(feature = "rich-formats")]
            println!("{}", serde_yml::to_string(value)?);
            #[cfg(not(feature = "rich-formats"))]
            anyhow::bail!(
                "YAML output requires the `rich-formats` feature (enabled by default via `full`)"
            );
        }
        OutputFormat::Table => {
            #[cfg(feature = "rich-formats")]
            print_as_table(value)?;
            #[cfg(not(feature = "rich-formats"))]
            anyhow::bail!(
                "table output requires the `rich-formats` feature (enabled by default via `full`)"
            );
        }
    }
    Ok(())
}

/// Try to print JSON value as a table. Falls back to pretty JSON if not tabular.
#[cfg(feature = "rich-formats")]
fn print_as_table(value: &Value) -> anyhow::Result<()> {
    match value {
        Value::Array(items) if !items.is_empty() => {
            // Try to print array of objects as table
            if let Some(first) = items.first()
                && let Value::Object(_) = first
            {
                print_objects_as_table(items)?;
                return Ok(());
            }
            // Fallback for non-object arrays
            println!("{}", serde_json::to_string_pretty(value)?);
        }
        Value::Object(map) => {
            // Single object - print as key-value table
            let mut table = Table::new();
            table.load_preset(UTF8_FULL);
            table.set_content_arrangement(ContentArrangement::Dynamic);
            table.set_header(vec![
                Cell::new("Key").fg(Color::Cyan),
                Cell::new("Value").fg(Color::Green),
            ]);
            for (k, v) in map {
                let value_str = match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    Value::Null => "null".to_string(),
                    _ => serde_json::to_string_pretty(v).unwrap_or_default(),
                };
                table.add_row(vec![k, &value_str]);
            }
            println!("{table}");
        }
        _ => {
            // Fallback to pretty JSON
            println!("{}", serde_json::to_string_pretty(value)?);
        }
    }
    Ok(())
}

/// Print an array of objects as a table
#[cfg(feature = "rich-formats")]
fn print_objects_as_table(items: &[Value]) -> anyhow::Result<()> {
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_content_arrangement(ContentArrangement::Dynamic);

    // Collect all unique keys from all objects
    let mut headers: Vec<&str> = Vec::new();
    for item in items {
        if let Value::Object(map) = item {
            for key in map.keys() {
                if !headers.contains(&key.as_str()) {
                    headers.push(key);
                }
            }
        }
    }

    // Set headers with styling
    let header_cells: Vec<Cell> = headers
        .iter()
        .map(|h| Cell::new(*h).fg(Color::Cyan))
        .collect();
    table.set_header(header_cells);

    // Add rows
    for item in items {
        if let Value::Object(map) = item {
            let row: Vec<String> = headers
                .iter()
                .map(|h| {
                    map.get(*h)
                        .map(|v| match v {
                            Value::String(s) => s.clone(),
                            Value::Number(n) => n.to_string(),
                            Value::Bool(b) => b.to_string(),
                            Value::Null => "null".to_string(),
                            Value::Array(_) | Value::Object(_) => {
                                serde_json::to_string(v).unwrap_or_default()
                            }
                        })
                        .unwrap_or_default()
                })
                .collect();
            table.add_row(row);
        }
    }

    println!("{table}");
    Ok(())
}
