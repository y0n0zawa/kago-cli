mod common;

use std::net::TcpListener;
use std::time::{Duration, Instant};

use common::*;
use httpmock::prelude::*;
use serde_json::{Value, json};

#[test]
fn list_sends_token_and_encoded_filters() {
    let server = MockServer::start();
    let body = json!({"orders": [{"id": 1, "code": "A-1"}], "meta": {"total": 1}});
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/orders")
            .header("authorization", format!("Bearer {TOKEN}"))
            .header("accept", "application/json")
            .query_param("status", "完了")
            .query_param("ordered_at__gte", "2026-12-01 00:00:00")
            .query_param("customs[6]", "x,y")
            .query_param("limit", "5")
            .query_param("offset", "10")
            .query_param("fields", "id,code")
            // 完了 is sent URL-encoded
            .is_true(|req| {
                req.uri()
                    .query()
                    .unwrap_or("")
                    .contains("%E5%AE%8C%E4%BA%86")
            });
        then.status(200).json_body(body.clone());
    });

    let out = kago_with_token(&server)
        .args(["list", "orders"])
        .args(["--param", "status=完了"])
        .args(["--param", "ordered_at__gte=2026-12-01 00:00:00"])
        .args(["--param", "customs[6]=x,y"])
        .args(["--limit", "5", "--offset", "10", "--fields", "id,code"])
        .assert()
        .success();

    mock.assert();
    assert_eq!(stdout_json(&out), body);
    assert_token_hidden(&out);
}

#[test]
fn list_all_follows_pages_until_a_short_page() {
    let server = MockServer::start();
    let first: Vec<Value> = (1..=100).map(|i| json!({"id": i})).collect();
    let second: Vec<Value> = (101..=102).map(|i| json!({"id": i})).collect();
    let page1 = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/products")
            .query_param("category_id", "3")
            .query_param("limit", "100")
            .query_param("offset", "0");
        then.status(200)
            .json_body(json!({"products": first, "meta": {"total": 102}}));
    });
    let page2 = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/products")
            .query_param("category_id", "3")
            .query_param("limit", "100")
            .query_param("offset", "100");
        then.status(200)
            .json_body(json!({"products": second, "meta": {"total": 102}}));
    });

    let out = kago_with_token(&server)
        .args(["list", "products", "--all", "--param", "category_id=3"])
        .assert()
        .success();

    page1.assert();
    page2.assert();
    let all: Vec<Value> = (1..=102).map(|i| json!({"id": i})).collect();
    assert_eq!(stdout_json(&out), json!({"products": all}));
}

#[test]
fn list_all_stops_after_an_empty_page() {
    let server = MockServer::start();
    let full: Vec<Value> = (1..=100).map(|i| json!({"id": i})).collect();
    let page1 = server.mock(|when, then| {
        when.path("/api/v1/customers").query_param("offset", "0");
        then.status(200).json_body(json!({"customers": full}));
    });
    let page2 = server.mock(|when, then| {
        when.path("/api/v1/customers").query_param("offset", "100");
        then.status(200).json_body(json!({"customers": []}));
    });

    let out = kago_with_token(&server)
        .args(["list", "customers", "--all", "--format", "ndjson"])
        .assert()
        .success();

    page1.assert();
    page2.assert();
    assert_eq!(stdout(&out).lines().count(), 100);
}

#[test]
fn list_csv_uses_union_of_keys_in_first_seen_order() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/products");
        then.status(200).json_body(json!({"products": [
            {"id": 1, "name": "りんご", "tags": ["a", "b"], "memo": null},
            {"id": 2, "price": 120, "name": "みかん, 大", "is_set": true}
        ]}));
    });

    let out = kago_with_token(&server)
        .args(["list", "products", "--format", "csv"])
        .assert()
        .success();

    assert_eq!(
        stdout(&out),
        "id,name,tags,memo,price,is_set\r\n\
         1,りんご,\"[\"\"a\"\",\"\"b\"\"]\",,,\r\n\
         2,\"みかん, 大\",,,120,true\r\n"
    );
}

#[test]
fn list_csv_with_bom_to_file_for_excel() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(200)
            .json_body(json!({"orders": [{"id": 7, "customer_comp_name": "株式会社かご"}]}));
    });
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("orders.csv");

    let out = kago_with_token(&server)
        .args(["list", "orders", "--format", "csv", "--bom", "--out"])
        .arg(&file)
        .assert()
        .success();

    let bytes = std::fs::read(&file).unwrap();
    let mut expected = b"\xEF\xBB\xBF".to_vec();
    expected.extend_from_slice("id,customer_comp_name\r\n7,株式会社かご\r\n".as_bytes());
    assert_eq!(bytes, expected);
    assert_eq!(stdout(&out), "");
}

#[test]
fn list_ndjson_prints_one_record_per_line() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/categories");
        then.status(200)
            .json_body(json!({"categories": [{"id": 1, "name": "茶"}, {"id": 2, "name": "菓子"}]}));
    });

    let out = kago_with_token(&server)
        .args(["list", "categories", "--format", "ndjson"])
        .assert()
        .success();

    let lines: Vec<Value> = stdout(&out)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(
        lines,
        vec![
            json!({"id": 1, "name": "茶"}),
            json!({"id": 2, "name": "菓子"})
        ]
    );
}

#[test]
fn list_rejects_paging_keys_in_param() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago_with_token(&server)
        .args(["list", "orders", "--all", "--param", "limit=5"])
        .assert()
        .code(2);

    any.assert_calls(0);
    assert!(stderr(&out).contains("--limit"), "{}", stderr(&out));
}

#[test]
fn bom_is_only_for_csv() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago_with_token(&server)
        .args(["list", "orders", "--bom"])
        .assert()
        .code(2);

    any.assert_calls(0);
    assert!(stderr(&out).contains("csv"), "{}", stderr(&out));
}

#[test]
fn get_product_stock_puts_product_no_in_the_path() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/product_stock/AK-M");
        then.status(200)
            .json_body(json!({"product_stock": [{"product_no": "AK-M", "stock": 4}]}));
    });

    let out = kago_with_token(&server)
        .args(["get", "product_stock", "AK-M"])
        .assert()
        .success();

    mock.assert();
    assert_eq!(
        stdout_json(&out),
        json!({"product_stock": [{"product_no": "AK-M", "stock": 4}]})
    );
}

#[test]
fn get_encodes_a_multibyte_key_as_one_path_segment() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).is_true(|req| {
            req.uri().path() == "/api/v1/order_statuses/%E3%82%AB%E3%82%B9%E3%82%BF%E3%83%A01"
        });
        then.status(200)
            .json_body(json!({"order_status": [{"id": "カスタム1"}]}));
    });

    kago_with_token(&server)
        .args(["get", "order_statuses", "カスタム1"])
        .assert()
        .success();

    mock.assert();
}

#[test]
fn get_user_takes_no_key() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/user");
        then.status(200)
            .json_body(json!({"user": {"id": 1, "company_name": "かご商店"}}));
    });

    kago_with_token(&server)
        .args(["get", "user"])
        .assert()
        .success();
    kago_with_token(&server)
        .args(["get", "user", "1"])
        .assert()
        .code(2);

    mock.assert_calls(1);
}

#[test]
fn get_without_a_key_is_rejected() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago_with_token(&server)
        .args(["get", "products"])
        .assert()
        .code(2);

    any.assert_calls(0);
    assert!(stderr(&out).contains("id"), "{}", stderr(&out));
}

#[test]
fn unknown_resource_is_rejected() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago_with_token(&server)
        .args(["list", "invoices"])
        .assert()
        .code(2);

    any.assert_calls(0);
    assert!(stderr(&out).contains("kago resources"), "{}", stderr(&out));
}

#[test]
fn missing_token_exits_3_with_guidance_and_sends_nothing() {
    let server = MockServer::start();
    let any = catch_all(&server);

    let out = kago(&server).args(["list", "orders"]).assert().code(3);

    any.assert_calls(0);
    let err = stderr(&out);
    assert!(err.contains("kago auth login"), "{err}");
    assert!(err.contains("KAGO_TOKEN"), "{err}");
}

#[test]
fn rate_limit_waits_for_retry_after_then_retries() {
    let server = MockServer::start();
    let limited = server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(429).header("Retry-After", "1").body("{}");
    });
    limited.up_to_n_times(1);
    let ok = server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(200).json_body(json!({"orders": [{"id": 1}]}));
    });

    let started = Instant::now();
    let out = kago_with_token(&server)
        .args(["list", "orders"])
        .assert()
        .success();

    assert!(started.elapsed() >= Duration::from_secs(1));
    limited.assert_calls(1);
    ok.assert_calls(1);
    assert_eq!(stdout_json(&out), json!({"orders": [{"id": 1}]}));
    assert!(stderr(&out).contains("1 秒"), "{}", stderr(&out));
}

#[test]
fn rate_limit_gives_up_after_three_retries() {
    let server = MockServer::start();
    let limited = server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(429).header("Retry-After", "1").body("{}");
    });

    kago_with_token(&server)
        .args(["list", "orders"])
        .assert()
        .code(4);

    limited.assert_calls(4);
}

#[test]
fn api_error_exits_4_and_shows_the_response() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(400)
            .json_body(json!({"errors": [{"status": ["status の値が正しくありません。"]}]}));
    });

    let out = kago_with_token(&server)
        .args(["list", "orders", "--param", "status=x"])
        .assert()
        .code(4);

    assert!(
        stderr(&out).contains("status の値が正しくありません。"),
        "{}",
        stderr(&out)
    );
    assert_token_hidden(&out);
}

#[test]
fn rejected_token_exits_3_without_printing_it() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(401)
            .json_body(json!({"error": "Unauthenticated."}));
    });

    let out = kago_with_token(&server)
        .args(["list", "orders"])
        .assert()
        .code(3);

    assert!(
        stderr(&out).contains("Unauthenticated."),
        "{}",
        stderr(&out)
    );
    assert_token_hidden(&out);
}

#[test]
fn unreachable_api_exits_5() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };

    let out = assert_cmd::Command::new(env!("CARGO_BIN_EXE_kago"))
        .env("KAGO_API_URL", format!("http://127.0.0.1:{port}/api/v1"))
        .env("KAGO_TOKEN", TOKEN)
        .env("KAGO_NO_KEYRING", "1")
        .args(["list", "orders"])
        .assert()
        .code(5);

    assert_token_hidden(&out);
}

#[test]
fn list_tells_how_to_get_the_rest_when_records_remain() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(200)
            .json_body(json!({"orders": [{"id": 1}, {"id": 2}], "meta": {"total": 45}}));
    });

    let out = kago_with_token(&server)
        .args(["list", "orders", "--limit", "2"])
        .assert()
        .success();

    let err = stderr(&out);
    assert!(err.contains("45"), "{err}");
    assert!(err.contains("--all"), "{err}");
}

#[test]
fn list_is_quiet_when_every_record_is_shown() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.path("/api/v1/orders");
        then.status(200)
            .json_body(json!({"orders": [{"id": 1}, {"id": 2}], "meta": {"total": 2}}));
    });

    let out = kago_with_token(&server)
        .args(["list", "orders"])
        .assert()
        .success();

    assert_eq!(stderr(&out), "");
}
