use serde_json::json;
use std::time::Duration;
use transbank_rust_sdk::{
    api_constants, get_webpay_integration_url, integration_api_keys, integration_commerce_codes,
    HttpClient, IntegrationType, MallTransactionCreateDetails, WebpayErrorKind, WebpayOptions,
    WebpayPlusMallTransaction, WebpayPlusTransaction,
};
use wiremock::matchers::{any, body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const REF_TOKEN: &str = "e9d555262db0f989e49d724b4db0b0af367cc415cde41f500a776550fc5fddd3";

#[tokio::test]
async fn referencia_webpay_plus_builders_options_and_headers() {
    let tx_int = WebpayPlusTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
    );
    assert_eq!(
        tx_int.options().as_options().integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        get_webpay_integration_url(tx_int.options().as_options().integration_type),
        "https://webpay3gint.transbank.cl"
    );

    let tx_prod = WebpayPlusTransaction::build_for_production("597000000001", "prod-secret");
    assert_eq!(
        tx_prod.options().as_options().integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        get_webpay_integration_url(tx_prod.options().as_options().integration_type),
        "https://webpay3g.transbank.cl"
    );

    let mall_int = WebpayPlusMallTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS_MALL,
        integration_api_keys::WEBPAY,
    );
    assert_eq!(
        mall_int.options().as_options().commerce_code,
        integration_commerce_codes::WEBPAY_PLUS_MALL
    );

    let mall_prod = WebpayPlusMallTransaction::build_for_production("597000000002", "prod-key");
    assert_eq!(
        mall_prod.options().as_options().integration_type,
        IntegrationType::Live
    );

    // Mock without base_url must reject before any HTTP across all 10 endpoints
    let mock_opts = WebpayOptions::new("597055555532", "key", IntegrationType::Mock);
    let tx_mock = WebpayPlusTransaction::with_client(mock_opts.clone(), HttpClient::new());
    let mall_mock = WebpayPlusMallTransaction::with_client(mock_opts, HttpClient::new());
    let details = MallTransactionCreateDetails::build_with(1000.0, "597055555536", "c-1");

    for (err, kind) in [
        (
            tx_mock
                .create("bo", "s", 100.0, "https://a.cl")
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCreate,
        ),
        (
            tx_mock.commit(REF_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionCommit,
        ),
        (
            tx_mock.status(REF_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionStatus,
        ),
        (
            tx_mock.refund(REF_TOKEN, 100.0).await.unwrap_err(),
            WebpayErrorKind::TransactionRefund,
        ),
        (
            tx_mock
                .capture(REF_TOKEN, "bo", "123456", 100.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCapture,
        ),
        (
            mall_mock
                .create("bo", "s", "https://a.cl", &details)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCreate,
        ),
        (
            mall_mock.commit(REF_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionCommit,
        ),
        (
            mall_mock.status(REF_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionStatus,
        ),
        (
            mall_mock
                .refund(REF_TOKEN, "c-1", "597055555536", 100.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionRefund,
        ),
        (
            mall_mock
                .capture("597055555536", REF_TOKEN, "c-1", "123456", 100.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCapture,
        ),
    ] {
        assert!(err.is_validation());
        assert_eq!(err.kind, kind);
    }
}

#[tokio::test]
async fn referencia_webpay_plus_normal_all_five_endpoints_and_null_safety() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    // 1. Transaction.create
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::WEBPAY_PLUS,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(header("accept", "application/json"))
        .and(header("accept-charset", "UTF-8"))
        .and(header("content-type", "application/json;charset=utf-8"))
        .and(body_json(json!({
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "amount": 10000.0,
            "return_url": "http://www.comercio.cl/webpay/retorno"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN,
            "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
        })))
        .mount(&server)
        .await;

    // 2. Transaction.commit (full deferred + installments response)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::WEBPAY_PLUS,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSY",
            "amount": 10000,
            "status": "AUTHORIZED",
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0522",
            "transaction_date": "2019-05-22T16:41:21.063Z",
            "authorization_code": "1213",
            "payment_type_code": "SI",
            "response_code": 0,
            "installments_amount": 3334.0,
            "installments_number": 3,
            "balance": 10000.0
        })))
        .mount(&server)
        .await;

    // 3. Transaction.status (explicit JSON nulls on optional/numeric fields)
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::WEBPAY_PLUS,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSN",
            "amount": 10000,
            "status": "FAILED",
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "card_detail": null,
            "accounting_date": "0522",
            "transaction_date": "2019-05-22T16:41:21.063Z",
            "authorization_code": null,
            "payment_type_code": "VN",
            "response_code": -1,
            "installments_amount": null,
            "installments_number": null,
            "balance": null
        })))
        .mount(&server)
        .await;

    // 4a. Transaction.refund REVERSED
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .and(body_json(json!({ "amount": 1000.0 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSED"
        })))
        .mount(&server)
        .await;

    // 4b. Transaction.refund partial NULLIFIED with prepaid_balance
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .and(body_json(json!({ "amount": 2500.5 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "authorization_code": "654321",
            "authorization_date": "2026-11-29T18:00:00Z",
            "nullified_amount": 2500.5,
            "balance": 7499.5,
            "response_code": 0,
            "prepaid_balance": 12000.0
        })))
        .mount(&server)
        .await;

    // 5. Transaction.capture (partial capture)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/capture")))
        .and(body_json(json!({
            "buy_order": "415034240",
            "authorization_code": "12345",
            "capture_amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "captured_amount": 1000,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    let opts = WebpayOptions::new(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let tx = WebpayPlusTransaction::new(opts);

    let created = tx
        .create(
            "ordenCompra12345678",
            "sesion1234557545",
            10000.0,
            "http://www.comercio.cl/webpay/retorno",
        )
        .await
        .expect("create must succeed");
    assert_eq!(created.token.as_deref(), Some(REF_TOKEN));

    let committed = tx.commit(REF_TOKEN).await.expect("commit must succeed");
    assert_eq!(committed.status.as_deref(), Some("AUTHORIZED"));
    assert_eq!(committed.payment_type_code.as_deref(), Some("SI"));
    assert_eq!(committed.installments_amount, 3334.0);
    assert_eq!(committed.installments_number, 3);
    assert_eq!(committed.balance, 10000.0);

    let status = tx
        .status(REF_TOKEN)
        .await
        .expect("status with nulls must deserialize");
    assert_eq!(status.status.as_deref(), Some("FAILED"));
    assert_eq!(status.response_code, -1);
    assert_eq!(status.installments_amount, 0.0);
    assert_eq!(status.balance, 0.0);

    let reversed = tx
        .refund(REF_TOKEN, 1000.0)
        .await
        .expect("REVERSED refund must deserialize");
    assert_eq!(reversed.refund_type.as_deref(), Some("REVERSED"));
    assert_eq!(reversed.authorization_code, None);
    assert_eq!(reversed.balance, 0.0);

    let nullified = tx
        .refund(REF_TOKEN, 2500.5)
        .await
        .expect("partial NULLIFIED refund must deserialize");
    assert_eq!(nullified.refund_type.as_deref(), Some("NULLIFIED"));
    assert_eq!(nullified.nullified_amount, 2500.5);
    assert_eq!(nullified.balance, 7499.5);
    assert_eq!(nullified.prepaid_balance, Some(12000.0));

    let captured = tx
        .capture(REF_TOKEN, "415034240", "12345", 1000.0)
        .await
        .expect("capture must succeed");
    assert_eq!(captured.authorization_code.as_deref(), Some("123456"));
    assert_eq!(captured.captured_amount, 1000.0);

    // return_url length 256 allowed vs 257 rejected
    let url_256 = format!("https://example.com/{}", "a".repeat(256 - 20));
    assert_eq!(url_256.len(), 256);
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "amount": 10000.0,
            "return_url": url_256
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN,
            "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
        })))
        .mount(&server)
        .await;
    assert!(tx
        .create("ordenCompra12345678", "sesion1234557545", 10000.0, &url_256)
        .await
        .is_ok());

    // Zero-HTTP validation guard: invalid parameters across all 5 endpoints never call server
    let unused_server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused_server)
        .await;
    let guard_tx = WebpayPlusTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::WEBPAY_PLUS,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(unused_server.uri()),
    );

    assert!(guard_tx
        .create(&"b".repeat(27), "s", 100.0, "https://a.cl")
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_tx
        .create("bo", &"s".repeat(62), 100.0, "https://a.cl")
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_tx
        .create(
            "bo",
            "s",
            100.0,
            &format!("https://a.cl/{}", "x".repeat(250))
        )
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_tx
        .commit(&"t".repeat(65))
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_tx.status("   ").await.unwrap_err().is_validation());
    assert!(guard_tx
        .refund("", 100.0)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_tx
        .capture(REF_TOKEN, "bo", "1234567", 100.0)
        .await
        .unwrap_err()
        .is_validation());
}

#[tokio::test]
async fn referencia_webpay_plus_mall_all_five_endpoints_and_capture_token() {
    let server = MockServer::start().await;
    let base = format!("/{}/transactions", api_constants::WEBPAY_ENDPOINT);

    // 6. MallTransaction.create
    Mock::given(method("POST"))
        .and(path(&base))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::WEBPAY_PLUS_MALL,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(body_json(json!({
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "return_url": "http://www.comercio.cl/webpay/retorno",
            "details": [
                {
                    "amount": 10000.0,
                    "commerce_code": "597055555536",
                    "buy_order": "ordenCompraDetalle1234"
                },
                {
                    "amount": 12000.0,
                    "commerce_code": "597055555537",
                    "buy_order": "ordenCompraDetalle4321"
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN,
            "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
        })))
        .mount(&server)
        .await;

    // 7. MallTransaction.commit (2 child stores: AUTHORIZED + FAILED, installments, prepaid, balance)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSY",
            "buy_order": "415034240",
            "session_id": "sesion1234557545",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0321",
            "transaction_date": "2019-03-21T15:43:48.523Z",
            "details": [
                {
                    "amount": 10000,
                    "status": "AUTHORIZED",
                    "authorization_code": "1213",
                    "payment_type_code": "VC",
                    "response_code": 0,
                    "installments_amount": 2500.0,
                    "installments_number": 4,
                    "commerce_code": "597055555536",
                    "buy_order": "ordenCompraDetalle1234",
                    "prepaid_balance": null,
                    "balance": 10000.0
                },
                {
                    "amount": 12000,
                    "status": "FAILED",
                    "authorization_code": null,
                    "payment_type_code": "VP",
                    "response_code": -3,
                    "installments_amount": null,
                    "installments_number": null,
                    "commerce_code": "597055555537",
                    "buy_order": "ordenCompraDetalle4321",
                    "prepaid_balance": 5000.0,
                    "balance": null
                }
            ]
        })))
        .mount(&server)
        .await;

    // 8a. MallTransaction.status
    Mock::given(method("GET"))
        .and(path(format!("{base}/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "415034240",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0321",
            "transaction_date": "2019-03-21T15:43:48.523Z",
            "vci": "TSY",
            "details": [{
                "amount": 10000,
                "status": "AUTHORIZED",
                "authorization_code": "1213",
                "payment_type_code": "VN",
                "response_code": 0,
                "installments_number": null,
                "installments_amount": null,
                "commerce_code": "597055555536",
                "buy_order": "505479072",
                "balance": null
            }]
        })))
        .mount(&server)
        .await;

    // 8b. MallTransaction.status with `details: null`
    let null_details_tok = "n".repeat(64);
    Mock::given(method("GET"))
        .and(path(format!("{base}/{null_details_tok}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "415034240",
            "details": null
        })))
        .mount(&server)
        .await;

    // 9a. MallTransaction.refund (NULLIFIED full response)
    Mock::given(method("POST"))
        .and(path(format!("{base}/{REF_TOKEN}/refunds")))
        .and(body_json(json!({
            "commerce_code": "597055555536",
            "buy_order": "ordenCompra12345678",
            "amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "nullified_amount": 1000.00,
            "balance": 9000.00,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    // 9b. MallTransaction.refund (REVERSED for second child)
    Mock::given(method("POST"))
        .and(path(format!("{base}/{REF_TOKEN}/refunds")))
        .and(body_json(json!({
            "commerce_code": "597055555537",
            "buy_order": "ordenCompraDetalle4321",
            "amount": 12000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSED"
        })))
        .mount(&server)
        .await;

    // 10. MallTransaction.capture (with token present vs omitted)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/{REF_TOKEN}/capture")))
        .and(body_json(json!({
            "commerce_code": "597055555582",
            "buy_order": "your_buy_order_here",
            "authorization_code": "123456",
            "capture_amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN,
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "captured_amount": 1000,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    let opts = WebpayOptions::new(
        integration_commerce_codes::WEBPAY_PLUS_MALL,
        integration_api_keys::WEBPAY,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let mall = WebpayPlusMallTransaction::new(opts);

    let details = MallTransactionCreateDetails::build_with(
        10000.0,
        integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
        "ordenCompraDetalle1234",
    )
    .add(
        12000.0,
        integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD2,
        "ordenCompraDetalle4321",
    );

    let created = mall
        .create(
            "ordenCompra12345678",
            "sesion1234557545",
            "http://www.comercio.cl/webpay/retorno",
            &details,
        )
        .await
        .expect("mall create must succeed");
    assert_eq!(created.token.as_deref(), Some(REF_TOKEN));

    let committed = mall
        .commit(REF_TOKEN)
        .await
        .expect("mall commit must succeed");
    assert_eq!(committed.details.len(), 2);
    assert_eq!(committed.details[0].status.as_deref(), Some("AUTHORIZED"));
    assert_eq!(committed.details[0].installments_number, 4);
    assert_eq!(committed.details[0].balance, Some(10000.0));
    assert_eq!(committed.details[1].status.as_deref(), Some("FAILED"));
    assert_eq!(committed.details[1].response_code, -3);
    assert_eq!(committed.details[1].prepaid_balance, Some(5000.0));

    let status = mall
        .status(REF_TOKEN)
        .await
        .expect("mall status with nulls must succeed");
    assert_eq!(status.vci.as_deref(), Some("TSY"));
    assert_eq!(status.details[0].installments_number, 0);
    assert_eq!(status.details[0].balance, None);

    let empty_status = mall
        .status(&null_details_tok)
        .await
        .expect("mall status with null details must deserialize empty vec");
    assert!(empty_status.details.is_empty());

    let refunded = mall
        .refund(
            REF_TOKEN,
            "ordenCompra12345678",
            integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
            1000.0,
        )
        .await
        .expect("mall refund must succeed");
    assert_eq!(refunded.refund_type.as_deref(), Some("NULLIFIED"));
    assert_eq!(refunded.nullified_amount, 1000.0);
    assert_eq!(refunded.balance, 9000.0);

    let rev_child2 = mall
        .refund(
            REF_TOKEN,
            "ordenCompraDetalle4321",
            integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD2,
            12000.0,
        )
        .await
        .expect("mall child2 REVERSED refund");
    assert_eq!(rev_child2.refund_type.as_deref(), Some("REVERSED"));

    let captured = mall
        .capture(
            integration_commerce_codes::WEBPAY_PLUS_MALL_DEFERRED_CHILD1,
            REF_TOKEN,
            "your_buy_order_here",
            "123456",
            1000.0,
        )
        .await
        .expect("mall capture must succeed");
    assert_eq!(captured.token.as_deref(), Some(REF_TOKEN));
    assert_eq!(captured.captured_amount, 1000.0);

    // Zero-HTTP validation guard for MallTransaction
    let unused_server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused_server)
        .await;
    let guard_mall = WebpayPlusMallTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::WEBPAY_PLUS_MALL,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(unused_server.uri()),
    );

    let bad_second = MallTransactionCreateDetails::build_with(100.0, "597055555536", "ok-1").add(
        200.0,
        "1234567890123",
        "ok-2",
    );
    assert!(guard_mall
        .create("bo", "s", "https://a.cl", &bad_second)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_mall
        .refund(REF_TOKEN, "bo", "1234567890123", 10.0)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard_mall
        .capture("597055555536", REF_TOKEN, "bo", "1234567", 10.0)
        .await
        .unwrap_err()
        .is_validation());
}

#[tokio::test]
async fn referencia_http_error_status_matrix_is_preserved() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    for status_code in [
        400u16, 401, 403, 404, 405, 406, 409, 415, 422, 429, 500, 502, 503,
    ] {
        let token = format!("tok_{status_code}");
        Mock::given(method("GET"))
            .and(path(format!("{base}/transactions/{token}")))
            .respond_with(
                ResponseTemplate::new(status_code)
                    .set_body_json(json!({ "error_message": format!("err_{status_code}") })),
            )
            .mount(&server)
            .await;
    }

    // Also test HTTP 200 business error, empty body, malformed JSON, and delayed timeout
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "mensaje": "Campos inválidos" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/tok_200_biz")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "error_message": "Transaction already committed" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/tok_empty/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_string(""))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/tok_badjson/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not_json"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/tok_slow")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({}))
                .set_delay(Duration::from_millis(200)),
        )
        .mount(&server)
        .await;

    let opts = WebpayOptions::new(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let tx = WebpayPlusTransaction::new(opts.clone());
    let mall = WebpayPlusMallTransaction::new(opts);

    for status_code in [
        400u16, 401, 403, 404, 405, 406, 409, 415, 422, 429, 500, 502, 503,
    ] {
        let tok = format!("tok_{status_code}");
        let err = tx.status(&tok).await.expect_err("error status must fail");
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);
        assert_eq!(err.http_status(), Some(status_code));
        assert_eq!(err.message(), format!("err_{status_code}"));

        let mall_err = mall
            .status(&tok)
            .await
            .expect_err("mall error status must fail");
        assert_eq!(mall_err.kind, WebpayErrorKind::TransactionStatus);
        assert_eq!(mall_err.http_status(), Some(status_code));
    }

    let create_err = tx
        .create("bo", "s", 100.0, "https://a.cl")
        .await
        .expect_err("422 mensaje");
    assert_eq!(create_err.kind, WebpayErrorKind::TransactionCreate);
    assert_eq!(create_err.http_status(), Some(422));
    assert_eq!(create_err.message(), "Campos inválidos");

    let biz_err = tx
        .commit("tok_200_biz")
        .await
        .expect_err("HTTP 200 error_message must fail");
    assert_eq!(biz_err.kind, WebpayErrorKind::TransactionCommit);
    assert!(!biz_err.is_http_api());
    assert_eq!(biz_err.code(), -1);
    assert_eq!(biz_err.message(), "Transaction already committed");

    let empty_err = tx
        .refund("tok_empty", 100.0)
        .await
        .expect_err("empty body must fail");
    assert_eq!(empty_err.kind, WebpayErrorKind::TransactionRefund);

    let json_err = tx
        .capture("tok_badjson", "bo", "123456", 100.0)
        .await
        .expect_err("bad json must fail");
    assert_eq!(json_err.kind, WebpayErrorKind::TransactionCapture);

    let slow_tx = WebpayPlusTransaction::new(
        WebpayOptions::with_timeout(
            integration_commerce_codes::WEBPAY_PLUS,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
            50,
        )
        .with_base_url(server.uri()),
    );
    let timeout_err = slow_tx
        .status("tok_slow")
        .await
        .expect_err("timeout must fail");
    assert!(timeout_err.is_transport());
    assert_eq!(timeout_err.kind, WebpayErrorKind::TransactionStatus);
}

#[cfg(feature = "blocking")]
#[tokio::test]
async fn referencia_all_ten_endpoints_work_in_blocking_mode() {
    use transbank_rust_sdk::blocking;

    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN,
            "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSY",
            "amount": 10000,
            "status": "AUTHORIZED",
            "buy_order": "bo",
            "details": [{ "commerce_code": "597055555536", "buy_order": "c-1", "amount": 10000 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSY",
            "amount": 10000,
            "status": "AUTHORIZED",
            "buy_order": "bo",
            "details": [{ "commerce_code": "597055555536", "buy_order": "c-1", "amount": 10000 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "authorization_code": "123456",
            "nullified_amount": 1000,
            "balance": 0,
            "response_code": 0
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN,
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "captured_amount": 1000,
            "response_code": 0
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/tok_err")))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "error_message": "Invalid token" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/tok_slow")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({}))
                .set_delay(Duration::from_millis(200)),
        )
        .mount(&server)
        .await;

    let unused_server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused_server)
        .await;

    let uri = server.uri();
    let unused_uri = unused_server.uri();
    tokio::task::spawn_blocking(move || {
        assert_eq!(
            blocking::WebpayPlusTransaction::build_for_integration("597055555532", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Test
        );
        assert_eq!(
            blocking::WebpayPlusMallTransaction::build_for_production("597055555535", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Live
        );

        let opts = WebpayOptions::new(
            integration_commerce_codes::WEBPAY_PLUS,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(&uri);

        let tx = blocking::WebpayPlusTransaction::new(opts.clone());
        assert_eq!(
            tx.create("bo", "s", 10000.0, "https://a.cl")
                .expect("blocking create")
                .token
                .as_deref(),
            Some(REF_TOKEN)
        );
        assert_eq!(
            tx.commit(REF_TOKEN)
                .expect("blocking commit")
                .status
                .as_deref(),
            Some("AUTHORIZED")
        );
        assert_eq!(
            tx.status(REF_TOKEN).expect("blocking status").amount,
            10000.0
        );
        assert_eq!(
            tx.refund(REF_TOKEN, 1000.0)
                .expect("blocking refund")
                .refund_type
                .as_deref(),
            Some("NULLIFIED")
        );
        assert_eq!(
            tx.capture(REF_TOKEN, "bo", "123456", 1000.0)
                .expect("blocking capture")
                .captured_amount,
            1000.0
        );

        let mall = blocking::WebpayPlusMallTransaction::new(opts);
        let details = MallTransactionCreateDetails::build_with(10000.0, "597055555536", "c-1");
        assert_eq!(
            mall.create("bo", "s", "https://a.cl", &details)
                .expect("blocking mall create")
                .token
                .as_deref(),
            Some(REF_TOKEN)
        );
        assert_eq!(
            mall.commit(REF_TOKEN)
                .expect("blocking mall commit")
                .details
                .len(),
            1
        );
        assert_eq!(
            mall.status(REF_TOKEN)
                .expect("blocking mall status")
                .buy_order
                .as_deref(),
            Some("bo")
        );
        assert_eq!(
            mall.refund(REF_TOKEN, "c-1", "597055555536", 1000.0)
                .expect("blocking mall refund")
                .nullified_amount,
            1000.0
        );
        assert_eq!(
            mall.capture("597055555536", REF_TOKEN, "c-1", "123456", 1000.0)
                .expect("blocking mall capture")
                .token
                .as_deref(),
            Some(REF_TOKEN)
        );

        // Blocking error & timeout checks
        let err = tx.status("tok_err").expect_err("422 blocking");
        assert_eq!(err.http_status(), Some(422));
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);

        let slow_mall = blocking::WebpayPlusMallTransaction::new(
            WebpayOptions::with_timeout("597055555535", "key", IntegrationType::ServerMock, 50)
                .with_base_url(&uri),
        );
        let slow_err = slow_mall.status("tok_slow").expect_err("blocking timeout");
        assert!(slow_err.is_transport());

        // Blocking validation checks never touch HTTP (`unused_server` expects 0 calls)
        let guard_tx = blocking::WebpayPlusTransaction::new(
            WebpayOptions::new("597055555532", "key", IntegrationType::ServerMock)
                .with_base_url(unused_uri),
        );
        assert!(guard_tx
            .create(" ", "s", 100.0, "https://a.cl")
            .expect_err("blocking validation")
            .is_validation());
    })
    .await
    .expect("blocking task panicked");
}
