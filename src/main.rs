mod auth;
mod cli;
mod client;
mod error;
mod output;
mod registry;
mod request;

use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use serde_json::{Map, Value, json};

use cli::{AuthCommand, Cli, Command, ListArgs, ResourcesFormat};
use client::Client;
use error::Error;
use output::{Format, pretty};
use registry::{Op, RESOURCES, Resource};
use request::{Request, plan};

/// Records fetched per request with --all. The API maximum.
const PAGE_SIZE: usize = 100;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("kago: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}

fn run(command: Command) -> Result<(), Error> {
    match command {
        Command::Resources { format } => print_resources(format),
        Command::List(args) => list(args),
        Command::Get { resource, key } => run_op(&resource, Op::Get, key.as_deref(), None, false),
        Command::Update {
            resource,
            key,
            write,
        } => run_op(
            &resource,
            Op::Update,
            Some(&key),
            Some(&write.data),
            write.yes,
        ),
        Command::UpdateMany { resource, write } => run_op(
            &resource,
            Op::UpdateMany,
            None,
            Some(&write.data),
            write.yes,
        ),
        Command::Create { resource, write } => {
            run_op(&resource, Op::Create, None, Some(&write.data), write.yes)
        }
        Command::Delete { resource, key, yes } => {
            run_op(&resource, Op::Delete, Some(&key), None, yes)
        }
        Command::Auth { command } => match command {
            AuthCommand::Login { token_stdin } => auth_login(token_stdin),
            AuthCommand::Status => auth_status(),
            AuthCommand::Logout => auth_logout(),
        },
    }
}

/// Operations other than list. Errors in the operation, key, or body stop before the token is read.
fn run_op(
    resource: &str,
    op: Op,
    key: Option<&str>,
    data: Option<&str>,
    yes: bool,
) -> Result<(), Error> {
    let resource = registry::find(resource)?;
    resource.require(op)?;
    let body = data.map(read_data).transpose()?;
    let request = plan(resource, op, key, Vec::new(), body)?;
    execute(&request, yes)
}

/// Without --yes, a write sends nothing and only shows what it would send. It does not read the token either.
fn execute(request: &Request, yes: bool) -> Result<(), Error> {
    if request.op.is_write() && !yes {
        let dry_run = json!({
            "dry_run": true,
            "method": request.method().as_str(),
            "url": request.url(&client::base_url()?),
            "body": request.body,
        });
        write_stdout(pretty(&dry_run).as_bytes())?;
        eprintln!(
            "kago: まだ送信していません。この内容で送信するには、同じコマンドに --yes を付けて実行してください。"
        );
        return Ok(());
    }
    let response = Client::from_env()?.send(request)?;
    write_stdout(pretty(&response).as_bytes())
}

/// Reads the --data value as JSON. A leading @ reads a file, and - reads standard input.
fn read_data(source: &str) -> Result<Value, Error> {
    let text = if source == "-" {
        read_stdin()?
    } else if let Some(path) = source.strip_prefix('@') {
        std::fs::read_to_string(path).map_err(|e| {
            let hint = if e.kind() == std::io::ErrorKind::InvalidData {
                "ファイルを UTF-8 で保存してください。"
            } else {
                ""
            };
            Error::Usage(format!("{path} を読めませんでした: {e}。{hint}"))
        })?
    } else {
        source.to_string()
    };
    // Windows Notepad and similar editors put a BOM at the start of UTF-8 files.
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| Error::Usage(format!("--data を JSON として読めませんでした: {e}")))
}

fn read_stdin() -> Result<String, Error> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| Error::Usage(format!("標準入力を読めませんでした: {e}")))?;
    Ok(text)
}

fn auth_login(token_stdin: bool) -> Result<(), Error> {
    let raw = if token_stdin {
        read_stdin()?
    } else {
        rpassword::prompt_password(
            "Bカートのアクセストークンを貼り付けて Enter を押してください（画面には表示されません）: ",
        )
        .map_err(|e| {
            Error::Usage(format!(
                "トークンを入力できませんでした: {e}。--token-stdin を付けると標準入力から読みます。"
            ))
        })?
    };
    auth::save_token(&raw)?;
    eprintln!(
        "kago: トークンを OS のキーリングに保存しました。kago auth status で接続を確認できます。"
    );
    note_env_token();
    Ok(())
}

fn auth_status() -> Result<(), Error> {
    let client = Client::from_env()?;
    let request = plan(registry::find("user")?, Op::Get, None, Vec::new(), None)?;
    let response = client.send(&request).map_err(|err| match err {
        Error::Auth(message) => Error::Auth(format!(
            "{message}\nkago auth status はアカウント情報を取得するため、トークンに user-read スコープが必要です。"
        )),
        other => other,
    })?;
    let status = json!({
        "token_source": client.token_source().as_str(),
        "api_url": client.base(),
        "user": response.get("user").unwrap_or(&response),
    });
    write_stdout(pretty(&status).as_bytes())
}

fn auth_logout() -> Result<(), Error> {
    if auth::delete_token()? {
        eprintln!("kago: キーリングからトークンを削除しました。");
    } else {
        eprintln!("kago: キーリングに保存されたトークンはありません。");
    }
    note_env_token();
    Ok(())
}

fn note_env_token() {
    if std::env::var_os("KAGO_TOKEN").is_some_and(|v| !v.is_empty()) {
        eprintln!(
            "kago: 環境変数 KAGO_TOKEN が設定されています。kago はキーリングより KAGO_TOKEN を先に使います。"
        );
    }
}

fn list(args: ListArgs) -> Result<(), Error> {
    let resource = registry::find(&args.resource)?;
    if args.bom && args.format != Format::Csv {
        return Err(Error::Usage(
            "--bom は --format csv と一緒に指定してください。".to_string(),
        ));
    }
    let mut query = parse_params(&args.params)?;
    if let Some(fields) = args.fields {
        query.push(("fields".to_string(), fields));
    }
    let response = if args.all {
        list_all(resource, query)?
    } else {
        if let Some(limit) = args.limit {
            query.push(("limit".to_string(), limit.to_string()));
        }
        if let Some(offset) = args.offset {
            query.push(("offset".to_string(), offset.to_string()));
        }
        let request = plan(resource, Op::List, None, query, None)?;
        let response = Client::from_env()?.send(&request)?;
        note_remaining(resource, &response, args.offset.unwrap_or(0));
        response
    };
    let bytes = output::render(args.format, resource.name, &response, args.bom)?;
    match args.out {
        Some(path) => write_file(&path, &bytes, resource, &response),
        None => write_stdout(&bytes),
    }
}

/// Fetches 100 records at a time and stops at a page with fewer than 100. Leaves out meta.
fn list_all(resource: &Resource, query: Vec<(String, String)>) -> Result<Value, Error> {
    let page = |offset: usize| {
        let mut query = query.clone();
        query.push(("limit".to_string(), PAGE_SIZE.to_string()));
        query.push(("offset".to_string(), offset.to_string()));
        plan(resource, Op::List, None, query, None)
    };
    let first = page(0)?;
    let client = Client::from_env()?;
    let mut records = Vec::new();
    let mut request = first;
    loop {
        let response = client.send(&request)?;
        let rows = output::records(resource.name, &response)?;
        let count = rows.len();
        records.extend(rows.into_iter().cloned());
        if count < PAGE_SIZE {
            break;
        }
        request = page(records.len())?;
    }
    let mut merged = Map::new();
    merged.insert(resource.name.to_string(), Value::Array(records));
    Ok(Value::Object(merged))
}

/// When the returned count is below meta.total, explains how to fetch the rest.
fn note_remaining(resource: &Resource, response: &Value, offset: u64) {
    let Some(total) = response.pointer("/meta/total").and_then(Value::as_u64) else {
        return;
    };
    let Ok(rows) = output::records(resource.name, response) else {
        return;
    };
    if offset + (rows.len() as u64) < total {
        eprintln!(
            "kago: 全 {total} 件のうち {} 件を出力しました。すべて取得するには --all を付けてください。",
            rows.len()
        );
    }
}

/// Turns `--param KEY=VALUE` into query pairs. Values stay unencoded.
fn parse_params(params: &[String]) -> Result<Vec<(String, String)>, Error> {
    params
        .iter()
        .map(|param| {
            let Some((key, value)) = param.split_once('=').filter(|(k, _)| !k.is_empty()) else {
                return Err(Error::Usage(format!(
                    "--param は KEY=VALUE の形で指定してください: {param}"
                )));
            };
            if let Some(flag) = dedicated_flag(key) {
                return Err(Error::Usage(format!(
                    "{key} は --param ではなく {flag} で指定してください。"
                )));
            }
            Ok((key.to_string(), value.to_string()))
        })
        .collect()
}

fn dedicated_flag(key: &str) -> Option<&'static str> {
    match key {
        "limit" => Some("--limit（すべて取得するときは --all）"),
        "offset" => Some("--offset"),
        "fields" => Some("--fields"),
        _ => None,
    }
}

fn write_file(
    path: &Path,
    bytes: &[u8],
    resource: &Resource,
    response: &Value,
) -> Result<(), Error> {
    std::fs::write(path, bytes)
        .map_err(|e| Error::Usage(format!("{} に書き込めませんでした: {e}", path.display())))?;
    match output::records(resource.name, response) {
        Ok(rows) => eprintln!(
            "kago: {} 件を {} に書き出しました。",
            rows.len(),
            path.display()
        ),
        Err(_) => eprintln!("kago: {} に書き出しました。", path.display()),
    }
    Ok(())
}

fn print_resources(format: ResourcesFormat) -> Result<(), Error> {
    let rows: Vec<Value> = RESOURCES
        .iter()
        .map(|r| {
            json!({
                "name": r.name,
                "label": r.label,
                "key": r.key.field(),
                "ops": r.ops.iter().map(|op| op.name()).collect::<Vec<_>>(),
                "read_scope": r.read_scope.as_str(),
                "write_scope": r.write_scope.map(|s| s.as_str()),
            })
        })
        .collect();
    let text = match format {
        ResourcesFormat::Json => pretty(&Value::Array(rows)),
        ResourcesFormat::Table => resources_table(&rows),
    };
    write_stdout(text.as_bytes())
}

fn resources_table(rows: &[Value]) -> String {
    let columns = ["name", "key", "ops", "read_scope", "write_scope", "label"];
    let cells: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|c| match &row[c] {
                    Value::String(s) => s.clone(),
                    Value::Array(items) => items
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(","),
                    _ => "-".to_string(),
                })
                .collect()
        })
        .collect();
    let widths: Vec<usize> = (0..columns.len())
        .map(|i| {
            cells
                .iter()
                .map(|row| row[i].len())
                .chain([columns[i].len()])
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |row: Vec<&str>| {
        let last = row.len() - 1;
        row.iter()
            .enumerate()
            .map(|(i, cell)| {
                if i == last {
                    cell.to_string()
                } else {
                    format!("{cell:<width$}", width = widths[i])
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
    };
    let mut out = line(columns.to_vec());
    for row in &cells {
        out.push('\n');
        out.push_str(&line(row.iter().map(String::as_str).collect()));
    }
    out.push('\n');
    out
}

fn write_stdout(bytes: &[u8]) -> Result<(), Error> {
    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(bytes)
        .and_then(|()| stdout.flush())
        .map_err(|e| Error::Usage(format!("標準出力に書き込めませんでした: {e}")))
}
