mod common;

use common::*;
use httpmock::prelude::*;
use serde_json::json;

#[test]
fn auth_status_shows_the_account_and_where_the_token_came_from() {
    let server = MockServer::start();
    let user = json!({"id": 1, "site_url": "kago.bcart.jp", "company_name": "かご商店"});
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/user")
            .header("authorization", format!("Bearer {TOKEN}"));
        then.status(200).json_body(json!({"user": user}));
    });

    let out = kago_with_token(&server)
        .args(["auth", "status"])
        .assert()
        .success();

    mock.assert();
    let status = stdout_json(&out);
    assert_eq!(status["user"], user);
    assert_eq!(status["token_source"], "KAGO_TOKEN");
    assert_token_hidden(&out);
}

#[test]
fn auth_status_without_a_token_exits_3_and_sends_nothing() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago(&server).args(["auth", "status"]).assert().code(3);

    any.assert_calls(0);
    assert!(stderr(&out).contains("kago auth login"), "{}", stderr(&out));
}

#[test]
fn auth_status_with_a_rejected_token_exits_3() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/user");
        then.status(401)
            .json_body(json!({"error": "Unauthenticated."}));
    });

    let out = kago_with_token(&server)
        .args(["auth", "status"])
        .assert()
        .code(3);

    assert!(stderr(&out).contains("user-read"), "{}", stderr(&out));
    assert_token_hidden(&out);
}
