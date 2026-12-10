#![allow(dead_code)]

use assert_cmd::Command;
use assert_cmd::assert::Assert;
use httpmock::{Mock, MockServer};
use serde_json::Value;

pub const TOKEN: &str = "kago-test-token-7f3a9c";

pub fn kago(server: &MockServer) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kago"));
    cmd.env("KAGO_API_URL", server.url("/api/v1"))
        .env_remove("KAGO_TOKEN")
        .env("KAGO_NO_KEYRING", "1");
    cmd
}

pub fn kago_with_token(server: &MockServer) -> Command {
    let mut cmd = kago(server);
    cmd.env("KAGO_TOKEN", TOKEN);
    cmd
}

pub fn catch_all(server: &MockServer) -> Mock<'_> {
    server.mock(|_, then| {
        then.status(200).body("{}");
    })
}

pub fn stdout(assert: &Assert) -> String {
    String::from_utf8(assert.get_output().stdout.clone()).expect("stdout is UTF-8")
}

pub fn stderr(assert: &Assert) -> String {
    String::from_utf8(assert.get_output().stderr.clone()).expect("stderr is UTF-8")
}

pub fn stdout_json(assert: &Assert) -> Value {
    serde_json::from_str(&stdout(assert)).expect("stdout is JSON")
}

pub fn assert_token_hidden(assert: &Assert) {
    assert!(!stdout(assert).contains(TOKEN), "token leaked to stdout");
    assert!(!stderr(assert).contains(TOKEN), "token leaked to stderr");
}
