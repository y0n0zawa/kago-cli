//! Builds API requests as values. The client sends them.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::Value;

use crate::error::Error;
use crate::registry::{Op, Resource};

/// Encodes everything except RFC 3986 unreserved characters, including multibyte characters and `[` `]`.
const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Patch,
    Post,
    Delete,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Patch => "PATCH",
            Method::Post => "POST",
            Method::Delete => "DELETE",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Request {
    pub op: Op,
    /// Path segments after the base URL, before encoding.
    pub segments: Vec<String>,
    pub query: Vec<(String, String)>,
    pub body: Option<Value>,
}

impl Request {
    pub fn method(&self) -> Method {
        match self.op {
            Op::List | Op::Get => Method::Get,
            Op::Update | Op::UpdateMany => Method::Patch,
            Op::Create => Method::Post,
            Op::Delete => Method::Delete,
        }
    }

    pub fn url(&self, base: &str) -> String {
        let mut url = base.trim_end_matches('/').to_string();
        for segment in &self.segments {
            url.push('/');
            url.extend(utf8_percent_encode(segment, COMPONENT));
        }
        for (i, (key, value)) in self.query.iter().enumerate() {
            url.push(if i == 0 { '?' } else { '&' });
            url.extend(utf8_percent_encode(key, COMPONENT));
            url.push('=');
            url.extend(utf8_percent_encode(value, COMPONENT));
        }
        url
    }
}

/// Turns only the operations the table allows into a request.
pub fn plan(
    resource: &Resource,
    op: Op,
    key: Option<&str>,
    query: Vec<(String, String)>,
    body: Option<Value>,
) -> Result<Request, Error> {
    resource.require(op)?;
    let key = key.filter(|k| !k.trim().is_empty());
    let mut segments = vec![resource.name.to_string()];
    match (op.takes_key(), resource.key.field(), key) {
        (true, Some(_), Some(key)) => segments.push(key.to_string()),
        (true, Some(field), None) => {
            return Err(Error::Usage(format!(
                "{} の {} には対象の {field} を指定してください。",
                resource.name,
                op.name()
            )));
        }
        (_, _, Some(_)) => {
            return Err(Error::Usage(format!(
                "{} の {} はキーを取りません。",
                resource.name,
                op.name()
            )));
        }
        _ => {}
    }
    match (op, &body) {
        (Op::UpdateMany, Some(body)) => check_bulk_body(resource, body)?,
        (_, Some(body)) if !body.is_object() => {
            return Err(Error::Usage(
                "--data には JSON のオブジェクト（{ で始まる値）を指定してください。".to_string(),
            ));
        }
        _ => {}
    }
    Ok(Request {
        op,
        segments,
        query,
        body,
    })
}

/// A bulk update body must have the shape `{"<resource>": [{"<key>": ..}, ..]}`.
fn check_bulk_body(resource: &Resource, body: &Value) -> Result<(), Error> {
    let name = resource.name;
    let field = resource.key.field().unwrap_or("id");
    let Some(items) = body
        .get(name)
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
    else {
        return Err(Error::Usage(format!(
            "update-many の --data は {{\"{name}\": [{{\"{field}\": ..., 更新する項目}}, ...]}} の形にしてください。"
        )));
    };
    match items.iter().position(|item| item.get(field).is_none()) {
        Some(i) => Err(Error::Usage(format!(
            "update-many の --data の {name} の {} 件目に {field} がありません。",
            i + 1
        ))),
        None => Ok(()),
    }
}
