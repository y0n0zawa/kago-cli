//! Writes list responses as json, ndjson, or csv.

use clap::ValueEnum;
use serde_json::Value;

use crate::error::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Format {
    Json,
    Ndjson,
    Csv,
}

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// The rows under the resource-name key of a response. A single object instead of an array counts as one row.
pub fn records<'a>(resource: &str, response: &'a Value) -> Result<Vec<&'a Value>, Error> {
    match response.get(resource) {
        Some(Value::Array(items)) => Ok(items.iter().collect()),
        Some(item @ Value::Object(_)) => Ok(vec![item]),
        _ => Err(Error::Api(format!(
            "応答に {resource} がありません: {}",
            pretty(response).trim_end()
        ))),
    }
}

pub fn render(
    format: Format,
    resource: &str,
    response: &Value,
    bom: bool,
) -> Result<Vec<u8>, Error> {
    let mut out = if bom { BOM.to_vec() } else { Vec::new() };
    match format {
        Format::Json => out.extend(pretty(response).into_bytes()),
        Format::Ndjson => {
            for record in records(resource, response)? {
                out.extend(record.to_string().into_bytes());
                out.push(b'\n');
            }
        }
        Format::Csv => out.extend(csv(&records(resource, response)?)?),
    }
    Ok(out)
}

pub fn pretty(value: &Value) -> String {
    let mut text = serde_json::to_string_pretty(value).expect("a JSON value always serializes");
    text.push('\n');
    text
}

/// Columns are the keys of all rows in the order they first appear. Nested values become JSON strings.
fn csv(records: &[&Value]) -> Result<Vec<u8>, Error> {
    let mut columns: Vec<&str> = Vec::new();
    let mut rows = Vec::with_capacity(records.len());
    for record in records {
        let Value::Object(fields) = record else {
            return Err(Error::Api(format!("CSV にできない行があります: {record}")));
        };
        for key in fields.keys() {
            if !columns.contains(&key.as_str()) {
                columns.push(key);
            }
        }
        rows.push(fields);
    }
    let mut writer = ::csv::WriterBuilder::new()
        .terminator(::csv::Terminator::CRLF)
        .from_writer(Vec::new());
    let write_error = |e: ::csv::Error| Error::Api(format!("CSV を書けませんでした: {e}"));
    writer.write_record(&columns).map_err(write_error)?;
    for fields in rows {
        let cells = columns.iter().map(|c| match fields.get(*c) {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        });
        writer.write_record(cells).map_err(write_error)?;
    }
    writer
        .into_inner()
        .map_err(|e| Error::Api(format!("CSV を書けませんでした: {e}")))
}
