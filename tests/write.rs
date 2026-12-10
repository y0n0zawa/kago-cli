mod common;

use common::*;
use httpmock::prelude::*;
use serde_json::json;

#[test]
fn update_without_yes_prints_the_plan_and_sends_nothing() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago_with_token(&server)
        .args([
            "update",
            "products",
            "12",
            "--data",
            r#"{"name":"新しい名前"}"#,
        ])
        .assert()
        .success();

    any.assert_calls(0);
    assert_eq!(
        stdout_json(&out),
        json!({
            "dry_run": true,
            "method": "PATCH",
            "url": server.url("/api/v1/products/12"),
            "body": {"name": "新しい名前"}
        })
    );
    assert!(stderr(&out).contains("--yes"), "{}", stderr(&out));
}

#[test]
fn dry_run_needs_no_token() {
    let server = MockServer::start();
    let any = catch_all(&server);
    let webhook = json!({
        "name": "受注通知",
        "uri": "https://example.com/hook",
        "secret": "0123456789abcdefghijklmnopqrstuvwxyz",
        "events": ["order.created"],
        "enabled": true
    });

    let out = kago(&server)
        .args(["create", "webhooks", "--data", &webhook.to_string()])
        .assert()
        .success();

    any.assert_calls(0);
    assert_eq!(
        stdout_json(&out),
        json!({
            "dry_run": true,
            "method": "POST",
            "url": server.url("/api/v1/webhooks"),
            "body": webhook
        })
    );
}

#[test]
fn delete_without_yes_prints_the_plan_and_sends_nothing() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago_with_token(&server)
        .args(["delete", "script_tags", "3"])
        .assert()
        .success();

    any.assert_calls(0);
    assert_eq!(
        stdout_json(&out),
        json!({
            "dry_run": true,
            "method": "DELETE",
            "url": server.url("/api/v1/script_tags/3"),
            "body": null
        })
    );
}

#[test]
fn update_with_yes_sends_patch_with_the_body() {
    let server = MockServer::start();
    let response = json!({"product": {"id": 12, "name": "新しい名前"}});
    let mock = server.mock(|when, then| {
        when.method(PATCH)
            .path("/api/v1/products/12")
            .header("authorization", format!("Bearer {TOKEN}"))
            .header("accept", "application/json")
            .header("content-type", "application/json")
            .json_body(json!({"name": "新しい名前"}));
        then.status(200).json_body(response.clone());
    });

    let out = kago_with_token(&server)
        .args(["update", "products", "12", "--yes"])
        .args(["--data", r#"{"name":"新しい名前"}"#])
        .assert()
        .success();

    mock.assert();
    assert_eq!(stdout_json(&out), response);
    assert_token_hidden(&out);
}

#[test]
fn update_reads_data_from_a_file_saved_with_a_bom() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(PATCH)
            .path("/api/v1/product_stock/AK-M")
            .json_body(json!({"stock": "+-2"}));
        then.status(200)
            .json_body(json!({"product_stock": [{"product_no": "AK-M", "stock": 48}]}));
    });
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("stock.json");
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(br#"{"stock": "+-2"}"#);
    std::fs::write(&file, bytes).unwrap();

    kago_with_token(&server)
        .args(["update", "product_stock", "AK-M", "--yes", "--data"])
        .arg(format!("@{}", file.display()))
        .assert()
        .success();

    mock.assert();
}

#[test]
fn update_many_sends_the_bulk_body_as_given() {
    let server = MockServer::start();
    let body = json!({"orders": [
        {"id": 1, "status": "完了"},
        {"id": 2, "status": "完了"}
    ]});
    let mock = server.mock(|when, then| {
        when.method(PATCH)
            .path("/api/v1/orders")
            .json_body(body.clone());
        then.status(200).json_body(body.clone());
    });

    kago_with_token(&server)
        .args([
            "update-many",
            "orders",
            "--yes",
            "--data",
            &body.to_string(),
        ])
        .assert()
        .success();

    mock.assert();
}

#[test]
fn update_many_rejects_a_body_without_the_resource_list() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let bare_list = kago_with_token(&server)
        .args(["update-many", "orders", "--yes", "--data", r#"[{"id":1}]"#])
        .assert()
        .code(2);
    let wrong_key = kago_with_token(&server)
        .args(["update-many", "orders", "--yes"])
        .args(["--data", r#"{"products":[{"id":1}]}"#])
        .assert()
        .code(2);
    let missing_key = kago_with_token(&server)
        .args(["update-many", "product_stock", "--yes"])
        .args(["--data", r#"{"product_stock":[{"stock":5}]}"#])
        .assert()
        .code(2);

    any.assert_calls(0);
    assert!(
        stderr(&wrong_key).contains("orders"),
        "{}",
        stderr(&wrong_key)
    );
    assert!(
        stderr(&bare_list).contains("orders"),
        "{}",
        stderr(&bare_list)
    );
    assert!(
        stderr(&missing_key).contains("product_no"),
        "{}",
        stderr(&missing_key)
    );
}

#[test]
fn create_with_yes_posts_the_body_read_from_stdin() {
    let server = MockServer::start();
    let body = json!({"categories": [{"name": "季節の茶"}]});
    let mock = server.mock(|when, then| {
        when.method(POST)
            .path("/api/v1/categories")
            .header("content-type", "application/json")
            .json_body(body.clone());
        then.status(201)
            .json_body(json!({"categories": [{"id": 31, "name": "季節の茶"}]}));
    });

    let out = kago_with_token(&server)
        .args(["create", "categories", "--yes", "--data", "-"])
        .write_stdin(body.to_string())
        .assert()
        .success();

    mock.assert();
    assert_eq!(
        stdout_json(&out),
        json!({"categories": [{"id": 31, "name": "季節の茶"}]})
    );
}

#[test]
fn delete_with_yes_sends_delete_for_webhooks_and_script_tags() {
    let server = MockServer::start();
    let webhook = server.mock(|when, then| {
        when.method(DELETE)
            .path("/api/v1/webhooks/139104dd-b020-4cb5-80a2-3cc9205a1166");
        then.status(200).body("{}");
    });
    let script_tag = server.mock(|when, then| {
        when.method(DELETE).path("/api/v1/script_tags/3");
        then.status(200).body("{}");
    });

    kago_with_token(&server)
        .args(["delete", "webhooks", "139104dd-b020-4cb5-80a2-3cc9205a1166"])
        .arg("--yes")
        .assert()
        .success();
    kago_with_token(&server)
        .args(["delete", "script_tags", "3", "--yes"])
        .assert()
        .success();

    webhook.assert();
    script_tag.assert();
}

#[test]
fn ops_missing_from_the_table_are_rejected_before_sending() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let delete_product = kago_with_token(&server)
        .args(["delete", "products", "1", "--yes"])
        .assert()
        .code(2);
    kago_with_token(&server)
        .args(["create", "orders", "--yes", "--data", r#"{"orders":[{}]}"#])
        .assert()
        .code(2);
    kago_with_token(&server)
        .args([
            "update-many",
            "webhooks",
            "--yes",
            "--data",
            r#"{"webhooks":[{"id":"a"}]}"#,
        ])
        .assert()
        .code(2);
    kago_with_token(&server)
        .args([
            "update",
            "estimates",
            "1",
            "--yes",
            "--data",
            r#"{"memo":"x"}"#,
        ])
        .assert()
        .code(2);
    kago_with_token(&server)
        .args(["update", "user", "1", "--yes", "--data", r#"{"email":"x"}"#])
        .assert()
        .code(2);

    any.assert_calls(0);
    let err = stderr(&delete_product);
    assert!(
        err.contains("list, get, update, update-many, create"),
        "{err}"
    );
}

#[test]
fn data_must_be_a_json_object() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let not_json = kago_with_token(&server)
        .args(["update", "products", "1", "--yes", "--data", "name=x"])
        .assert()
        .code(2);
    kago_with_token(&server)
        .args(["update", "products", "1", "--yes", "--data", "[1]"])
        .assert()
        .code(2);
    kago_with_token(&server)
        .args([
            "update",
            "products",
            "1",
            "--yes",
            "--data",
            "@missing.json",
        ])
        .assert()
        .code(2);

    any.assert_calls(0);
    assert!(stderr(&not_json).contains("JSON"), "{}", stderr(&not_json));
}

#[test]
fn write_with_yes_and_no_token_exits_3_and_sends_nothing() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago(&server)
        .args([
            "update",
            "products",
            "1",
            "--yes",
            "--data",
            r#"{"name":"x"}"#,
        ])
        .assert()
        .code(3);

    any.assert_calls(0);
    assert!(stderr(&out).contains("KAGO_TOKEN"), "{}", stderr(&out));
}
