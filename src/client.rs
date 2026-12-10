//! Sends requests to the API and returns the responses as JSON.

use std::thread::sleep;
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::Response;
use reqwest::header::{ACCEPT, CONTENT_TYPE, RETRY_AFTER};
use serde_json::Value;

use crate::auth::{self, Token, TokenSource};
use crate::error::Error;
use crate::request::{Method, Request};

const DEFAULT_API_URL: &str = "https://api.bcart.jp/api/v1";
const MAX_RETRIES: u32 = 3;
const MAX_WAIT_SECS: u64 = 300;
const DEFAULT_WAIT_SECS: u64 = 60;
const MAX_ERROR_BODY_CHARS: usize = 2000;

/// The base URL to send to. The KAGO_API_URL environment variable overrides it.
pub fn base_url() -> Result<String, Error> {
    let url = std::env::var("KAGO_API_URL").unwrap_or_else(|_| DEFAULT_API_URL.to_string());
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(Error::Usage(format!(
            "KAGO_API_URL は http:// か https:// で始めてください: {url}"
        )));
    }
    Ok(url)
}

pub struct Client {
    http: reqwest::blocking::Client,
    base: String,
    token: Token,
}

impl Client {
    /// Builds a client from the environment variables and the keyring.
    pub fn from_env() -> Result<Self, Error> {
        let base = base_url()?;
        let token = auth::load_token()?;
        // ring is used because it builds for Windows ARM with only a C compiler.
        // rustls deprecates it because it lacks post-quantum key exchange.
        // install_default fails only when a default provider is already installed.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let http = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(120))
            .user_agent(concat!("kago/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| Error::Network(format!("HTTP クライアントを作れませんでした: {e}")))?;
        Ok(Client { http, base, token })
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn token_source(&self) -> TokenSource {
        self.token.source()
    }

    pub fn send(&self, request: &Request) -> Result<Value, Error> {
        let url = request.url(&self.base);
        let method = match request.method() {
            Method::Get => reqwest::Method::GET,
            Method::Patch => reqwest::Method::PATCH,
            Method::Post => reqwest::Method::POST,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut retries = 0;
        loop {
            let mut builder = self
                .http
                .request(method.clone(), &url)
                .header(ACCEPT, "application/json")
                .bearer_auth(self.token.expose());
            if let Some(body) = &request.body {
                builder = builder
                    .header(CONTENT_TYPE, "application/json")
                    .body(body.to_string());
            }
            let response = builder.send().map_err(network_error)?;
            if response.status() == StatusCode::TOO_MANY_REQUESTS && retries < MAX_RETRIES {
                retries += 1;
                let wait = retry_after(&response);
                eprintln!(
                    "kago: API の利用制限に達しました。{wait} 秒待ってから再送信します（{retries}/{MAX_RETRIES} 回目）。"
                );
                sleep(Duration::from_secs(wait));
                continue;
            }
            let status = response.status();
            let text = response.text().map_err(network_error)?;
            return interpret(status, &text);
        }
    }
}

fn retry_after(response: &Response) -> u64 {
    response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(DEFAULT_WAIT_SECS)
        .min(MAX_WAIT_SECS)
}

fn interpret(status: StatusCode, text: &str) -> Result<Value, Error> {
    let body = if text.trim().is_empty() {
        Value::Null
    } else {
        serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_string()))
    };
    if status.is_success() {
        return Ok(body);
    }
    let shown = shorten(&match &body {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    });
    let code = status.as_u16();
    Err(match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Error::Auth(format!(
            "API が認証を受け付けませんでした (HTTP {code}): {shown}\nトークンが正しいか、必要なスコープがトークンにあるかを確認してください。"
        )),
        StatusCode::TOO_MANY_REQUESTS => Error::Api(format!(
            "API の利用制限が続いています (HTTP {code})。300 秒ほど待ってから実行してください。"
        )),
        s if s.is_redirection() => Error::Api(format!(
            "API がリダイレクトを返しました (HTTP {code})。KAGO_API_URL とリソース名を確認してください。"
        )),
        _ => Error::Api(format!("API がエラーを返しました (HTTP {code}): {shown}")),
    })
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_ERROR_BODY_CHARS {
        return text.to_string();
    }
    let head: String = text.chars().take(MAX_ERROR_BODY_CHARS).collect();
    format!("{head}…（以下省略）")
}

fn network_error(err: reqwest::Error) -> Error {
    let mut message = format!("API に接続できませんでした: {err}");
    let mut source = std::error::Error::source(&err);
    while let Some(cause) = source {
        message.push_str(&format!(": {cause}"));
        source = cause.source();
    }
    Error::Network(message)
}
