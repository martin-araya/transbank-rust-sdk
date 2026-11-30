use serde_json::json;
use std::time::Duration;
use transbank_rust_sdk::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
use transbank_rust_sdk::webpay::transaccioncompleta::responses::{
    FullTransactionStatusResponse, MallFullTransactionInstallmentsDetails,
    MallFullTransactionStatusResponse,
};
use transbank_rust_sdk::{
    api_constants, get_webpay_integration_url, integration_api_keys, integration_commerce_codes,
    FullTransaction, HttpClient, IntegrationType, MallFullTransaction,
    MallTransactionCreateDetails, WebpayErrorKind, WebpayOptions,
};
use wiremock::matchers::{any, body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const REF_TOKEN: &str = "e074d38c628122c63e5c0986368ece22974d6fee1440617d85873b7b4efa48a3";
const NO_CVV_TOKEN: &str = "a074d38c628122c63e5c0986368ece22974d6fee1440617d85873b7b4efa48a4";

#[tokio::test]
async fn referencia_transaccion_completa_builders_options_and_mock_validation() {
    let tx_int = FullTransaction::build_for_integration(
        integration_commerce_codes::TRANSACCION_COMPLETA,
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

    let tx_prod = FullTransaction::build_for_production("597000000010", "prod-secret");
    assert_eq!(
        tx_prod.options().as_options().integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        get_webpay_integration_url(tx_prod.options().as_options().integration_type),
        "https://webpay3g.transbank.cl"
    );

    let mall_int = MallFullTransaction::build_for_integration(
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL,
        integration_api_keys::WEBPAY,
    );
    assert_eq!(
        mall_int.options().as_options().commerce_code,
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL
    );

    let mall_prod = MallFullTransaction::build_for_production("597000000020", "prod-key");
    assert_eq!(
        mall_prod.options().as_options().integration_type,
        IntegrationType::Live
    );

    // IntegrationType::Mock without base_url must fail locally on all 12 endpoints
    let mock_opts = WebpayOptions::new("597055555530", "key", IntegrationType::Mock);
    let tx = FullTransaction::with_client(mock_opts.clone(), HttpClient::new());
    let mall = MallFullTransaction::with_client(mock_opts, HttpClient::new());
    let mall_create_d = MallTransactionCreateDetails::build_with(1000.0, "597055555574", "c-1");
    let mall_inst_d = MallFullTransactionInstallmentsDetails::build_with("597055555574", "c-1", 3);
    let mall_commit_d =
        MallTransactionCommitDetails::build_without_installments("597055555574", "c-1");

    for (err, expected_kind) in [
        (
            tx.create("bo", "s", 100.0, 123, "4239000000000000", "22/10")
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCreate,
        ),
        (
            tx.installments(REF_TOKEN, 3).await.unwrap_err(),
            WebpayErrorKind::TransactionInstallment,
        ),
        (
            tx.commit(REF_TOKEN, None, None, None).await.unwrap_err(),
            WebpayErrorKind::TransactionCommit,
        ),
        (
            tx.status(REF_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionStatus,
        ),
        (
            tx.refund(REF_TOKEN, 100.0).await.unwrap_err(),
            WebpayErrorKind::TransactionRefund,
        ),
        (
            tx.capture(REF_TOKEN, "bo", "123456", 100.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCapture,
        ),
        (
            mall.create("bo", "s", "4239000000000000", "22/10", &mall_create_d, None)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCreate,
        ),
        (
            mall.installments(REF_TOKEN, &mall_inst_d)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionInstallment,
        ),
        (
            mall.commit(REF_TOKEN, &mall_commit_d).await.unwrap_err(),
            WebpayErrorKind::TransactionCommit,
        ),
        (
            mall.status(REF_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionStatus,
        ),
        (
            mall.refund(REF_TOKEN, "c-1", "597055555574", 100.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionRefund,
        ),
        (
            mall.capture(REF_TOKEN, "597055555574", "c-1", "123456", 100.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCapture,
        ),
    ] {
        assert!(err.is_validation());
        assert_eq!(err.kind, expected_kind);
    }
}

#[tokio::test]
async fn referencia_full_transaction_normal_and_sin_cvv_all_six_endpoints() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    // 1a. Transaction.create (con CVV)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::TRANSACCION_COMPLETA,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(header("accept", "application/json"))
        .and(header("accept-charset", "UTF-8"))
        .and(header("content-type", "application/json;charset=utf-8"))
        .and(body_json(json!({
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234564",
            "amount": 10000.0,
            "cvv": 123,
            "card_number": "4239000000000000",
            "card_expiration_date": "22/10"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN
        })))
        .mount(&server)
        .await;

    // 1b. Transaction.create (modalidad sin CVV: "cvv" no debe enviarse)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::TRANSACCION_COMPLETA_SIN_CVV,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(body_json(json!({
            "buy_order": "ordenCompraSinCvv",
            "session_id": "sesion1234564",
            "amount": 10000.0,
            "card_number": "4239000000000000",
            "card_expiration_date": "22/10"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": NO_CVV_TOKEN
        })))
        .mount(&server)
        .await;

    // 2. Transaction.installments (con periodos diferidos y con null)
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{REF_TOKEN}/installments"
        )))
        .and(body_json(json!({ "installments_number": 10 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 3334,
            "id_query_installments": 11,
            "deferred_periods": [{ "amount": 1000, "period": 1 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{NO_CVV_TOKEN}/installments"
        )))
        .and(body_json(json!({ "installments_number": 3 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": null,
            "id_query_installments": 12,
            "deferred_periods": null
        })))
        .mount(&server)
        .await;

    // 3. Transaction.commit (en cuotas y sin cuotas + camelCase installmentsAmount del ejemplo doc)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .and(body_json(json!({
            "id_query_installments": 15,
            "deferred_period_index": 1,
            "grace_period": false
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 10000,
            "status": "AUTHORIZED",
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "card_detail": { "card_number": "1234" },
            "accounting_date": "0320",
            "transaction_date": "2019-03-20T20:18:20Z",
            "authorization_code": "877550",
            "payment_type_code": "VN",
            "response_code": 0,
            "installments_number": 0,
            "installmentsAmount": 3334
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{NO_CVV_TOKEN}")))
        .and(body_json(json!({})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 10000,
            "status": "AUTHORIZED",
            "buy_order": "ordenCompraSinCvv",
            "session_id": "sesion1234564",
            "card_detail": { "card_number": "0000" },
            "accounting_date": "0320",
            "transaction_date": "2019-03-20T20:18:20Z",
            "authorization_code": "877550",
            "payment_type_code": "VN",
            "response_code": 0,
            "installments_number": 0
        })))
        .mount(&server)
        .await;

    // 4. Transaction.status (balance como Number JSON, String JSON y null)
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 10000,
            "status": "PARTIALLY_NULLIFIED",
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234557545",
            "card_detail": { "card_number": "1234" },
            "accounting_date": "0320",
            "transaction_date": "2019-03-20T20:18:20Z",
            "authorization_code": "877550",
            "payment_type_code": "VN",
            "response_code": 0,
            "installments_number": 0,
            "balance": 5000.0,
            "prepaid_balance": null
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{NO_CVV_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 10000,
            "status": "AUTHORIZED",
            "balance": "7500.5",
            "prepaid_balance": 1500.0
        })))
        .mount(&server)
        .await;

    // 5. Transaction.refund (NULLIFY y REVERSED mínimo)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .and(body_json(json!({ "amount": 1000.0 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFY",
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "nullified_amount": 1000.0,
            "balance": 0.0,
            "response_code": 0,
            "prepaid_balance": 8000.0
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{NO_CVV_TOKEN}/refunds")))
        .and(body_json(json!({ "amount": 10000.0 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSED"
        })))
        .mount(&server)
        .await;

    // 6. Transaction.capture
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

    let tx = FullTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(server.uri()),
    );
    let tx_no_cvv = FullTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA_SIN_CVV,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(server.uri()),
    );

    let created = tx
        .create(
            "ordenCompra12345678",
            "sesion1234564",
            10000.0,
            123,
            "4239000000000000",
            "22/10",
        )
        .await
        .expect("create with cvv must succeed");
    assert_eq!(created.token.as_deref(), Some(REF_TOKEN));

    let created_no_cvv = tx_no_cvv
        .create_without_cvv(
            "ordenCompraSinCvv",
            "sesion1234564",
            10000.0,
            "4239000000000000",
            "22/10",
        )
        .await
        .expect("create without cvv must succeed");
    assert_eq!(created_no_cvv.token.as_deref(), Some(NO_CVV_TOKEN));

    let inst = tx
        .installments(REF_TOKEN, 10)
        .await
        .expect("installments must succeed");
    assert_eq!(inst.id_query_installments, Some(11));
    assert_eq!(inst.deferred_periods.len(), 1);

    let inst_empty = tx_no_cvv
        .installments(NO_CVV_TOKEN, 3)
        .await
        .expect("installments with nulls must succeed");
    assert_eq!(inst_empty.installments_amount, 0.0);
    assert!(inst_empty.deferred_periods.is_empty());

    let committed = tx
        .commit(REF_TOKEN, Some(15), Some(1), Some(false))
        .await
        .expect("commit with installments must succeed");
    assert_eq!(committed.installments_amount, 3334.0);
    assert_eq!(committed.status.as_deref(), Some("AUTHORIZED"));

    let committed_no_inst = tx_no_cvv
        .commit(NO_CVV_TOKEN, None, None, None)
        .await
        .expect("commit without installments must succeed");
    assert_eq!(committed_no_inst.status.as_deref(), Some("AUTHORIZED"));

    let status = tx.status(REF_TOKEN).await.expect("status must succeed");
    assert_eq!(status.balance_as_f64(), Some(5000.0));
    assert_eq!(status.prepaid_balance, None);

    let status_str_balance = tx_no_cvv
        .status(NO_CVV_TOKEN)
        .await
        .expect("status with string balance");
    assert_eq!(status_str_balance.balance.as_deref(), Some("7500.5"));
    assert_eq!(status_str_balance.balance_as_f64(), Some(7500.5));
    assert_eq!(status_str_balance.prepaid_balance, Some(1500.0));

    let non_numeric_balance: FullTransactionStatusResponse =
        serde_json::from_str(r#"{"balance":"N/A"}"#).expect("non-numeric string balance");
    assert_eq!(non_numeric_balance.balance_as_f64(), None);

    let nullify = tx
        .refund(REF_TOKEN, 1000.0)
        .await
        .expect("nullify must succeed");
    assert_eq!(nullify.refund_type.as_deref(), Some("NULLIFY"));
    assert_eq!(nullify.nullified_amount, 1000.0);
    assert_eq!(nullify.prepaid_balance, Some(8000.0));

    let reverse = tx_no_cvv
        .refund(NO_CVV_TOKEN, 10000.0)
        .await
        .expect("reverse without optional fields must succeed");
    assert_eq!(reverse.refund_type.as_deref(), Some("REVERSED"));
    assert_eq!(reverse.nullified_amount, 0.0);

    let capture = tx
        .capture(REF_TOKEN, "415034240", "12345", 1000.0)
        .await
        .expect("capture must succeed");
    assert_eq!(capture.captured_amount, 1000.0);

    // Zero-HTTP validation guard across all 6 endpoints
    let unused = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused)
        .await;
    let guard = FullTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(unused.uri()),
    );
    assert!(guard
        .create("bo", "s", 100.0, 123, &"4".repeat(20), "22/10")
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .installments(&"t".repeat(65), 3)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .commit("  ", None, None, None)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .status(&"t".repeat(65))
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard.refund("", 10.0).await.unwrap_err().is_validation());
    assert!(guard
        .capture(REF_TOKEN, "bo", "1234567", 10.0)
        .await
        .unwrap_err()
        .is_validation());
}

#[tokio::test]
async fn referencia_mall_full_transaction_all_six_endpoints_and_validations() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    // 7a. MallFullTransaction.create sin CVV
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV,
        ))
        .and(body_json(json!({
            "buy_order": "ordenCompra12345678",
            "session_id": "sesion1234564",
            "card_number": "4239000000000000",
            "card_expiration_date": "22/10",
            "details": [
                {
                    "amount": 10000.0,
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
                    "buy_order": "123456789"
                },
                {
                    "amount": 10000.0,
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
                    "buy_order": "123456790"
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": NO_CVV_TOKEN
        })))
        .mount(&server)
        .await;

    // 7b. MallFullTransaction.create CON CVV
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL,
        ))
        .and(body_json(json!({
            "buy_order": "mallConCvv",
            "session_id": "sesionCvv",
            "card_number": "4239000000000000",
            "card_expiration_date": "22/10",
            "cvv": 456,
            "details": [
                {
                    "amount": 5000.0,
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
                    "buy_order": "c-cvv-1"
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": REF_TOKEN
        })))
        .mount(&server)
        .await;

    // 8. MallFullTransaction.installments (1 POST por tienda hija)
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{REF_TOKEN}/installments"
        )))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
            "buy_order": "123456789",
            "installments_number": 10
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 1000,
            "id_query_installments": 11,
            "deferred_periods": [{ "amount": 1000, "period": 1 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{REF_TOKEN}/installments"
        )))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
            "buy_order": "123456790",
            "installments_number": 2
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 5000,
            "id_query_installments": 12,
            "deferred_periods": []
        })))
        .mount(&server)
        .await;

    // 9. MallFullTransaction.commit (2 detalles: AUTHORIZED + FAILED y aliases)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .and(body_json(json!({
            "details": [
                {
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
                    "buy_order": "123456789",
                    "id_query_installments": 11,
                    "deferred_period_index": 1,
                    "grace_period": false
                },
                {
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
                    "buy_order": "123456790"
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "ordenCompra12345678",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0321",
            "transaction_date": "2019-03-21T15:43:48.523Z",
            "details": [
                {
                    "amount": 10000,
                    "status": "AUTHORIZED",
                    "authorization_code": "1213",
                    "payment_type_code": "VN",
                    "responseCode": 0,
                    "installments_number": 0,
                    "installmentsAmount": 1000,
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
                    "buy_order": "123456789"
                },
                {
                    "amount": 10000,
                    "status": "FAILED",
                    "authorization_code": null,
                    "payment_type_code": "VN",
                    "response_code": -3,
                    "installments_number": null,
                    "installments_amount": null,
                    "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
                    "buy_order": "123456790",
                    "balance": null
                }
            ]
        })))
        .mount(&server)
        .await;

    // 10. MallFullTransaction.status
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "ordenCompra12345678",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0321",
            "transaction_date": "2019-03-21T15:43:48.523Z",
            "details": [{
                "amount": 10000,
                "status": "PARTIALLY_NULLIFIED",
                "authorization_code": "1213",
                "payment_type_code": "VN",
                "response_code": 0,
                "installments_number": 0,
                "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
                "buy_order": "123456789",
                "balance": 9000
            }],
            "prepaid_balance": 25000.0
        })))
        .mount(&server)
        .await;

    // 11. MallFullTransaction.refund (NULLIFY y REVERSE)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .and(body_json(json!({
            "buy_order": "123456789",
            "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
            "amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFY",
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "nullified_amount": 1000.0,
            "balance": 9000.0,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .and(body_json(json!({
            "buy_order": "123456790",
            "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
            "amount": 10000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSE"
        })))
        .mount(&server)
        .await;

    // 12. MallFullTransaction.capture
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/capture")))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
            "buy_order": "123456789",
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

    let mall_no_cvv = MallFullTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(server.uri()),
    );
    let mall_cvv = MallFullTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(server.uri()),
    );

    let create_details = MallTransactionCreateDetails::build_with(
        10000.0,
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
        "123456789",
    )
    .add(
        10000.0,
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
        "123456790",
    );

    let created_no_cvv = mall_no_cvv
        .create(
            "ordenCompra12345678",
            "sesion1234564",
            "4239000000000000",
            "22/10",
            &create_details,
            None,
        )
        .await
        .expect("mall create without cvv must succeed");
    assert_eq!(created_no_cvv.token.as_deref(), Some(NO_CVV_TOKEN));

    let created_cvv = mall_cvv
        .create(
            "mallConCvv",
            "sesionCvv",
            "4239000000000000",
            "22/10",
            &MallTransactionCreateDetails::build_with(
                5000.0,
                integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
                "c-cvv-1",
            ),
            Some(456),
        )
        .await
        .expect("mall create with cvv must succeed");
    assert_eq!(created_cvv.token.as_deref(), Some(REF_TOKEN));

    let inst_details = MallFullTransactionInstallmentsDetails::build_with(
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
        "123456789",
        10,
    )
    .add(
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
        "123456790",
        2,
    );
    let inst_res = mall_no_cvv
        .installments(REF_TOKEN, &inst_details)
        .await
        .expect("mall installments must succeed");
    assert_eq!(inst_res.response_list().len(), 2);

    let commit_details = MallTransactionCommitDetails::build_with(
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
        "123456789",
        Some(11),
        Some(1),
        false,
    )
    .add_without_installments(
        integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
        "123456790",
    );
    let committed = mall_no_cvv
        .commit(REF_TOKEN, &commit_details)
        .await
        .expect("mall commit must succeed");
    assert_eq!(committed.details.len(), 2);
    assert_eq!(committed.details[0].status.as_deref(), Some("AUTHORIZED"));
    assert_eq!(committed.details[0].installments_amount, 1000.0);
    assert_eq!(committed.details[1].status.as_deref(), Some("FAILED"));
    assert_eq!(committed.details[1].response_code, -3);
    assert_eq!(committed.details[1].balance, 0.0);

    let status = mall_no_cvv
        .status(REF_TOKEN)
        .await
        .expect("mall status must pass");
    assert_eq!(status.details[0].balance, 9000.0);
    assert_eq!(status.prepaid_balance, Some(25000.0));

    let null_details: MallFullTransactionStatusResponse =
        serde_json::from_str(r#"{"buy_order":"bo","details":null}"#).expect("null mall details");
    assert!(null_details.details.is_empty());

    let nullify = mall_no_cvv
        .refund(
            REF_TOKEN,
            "123456789",
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
            1000.0,
        )
        .await
        .expect("mall nullify must pass");
    assert_eq!(nullify.refund_type.as_deref(), Some("NULLIFY"));

    let reverse = mall_no_cvv
        .refund(
            REF_TOKEN,
            "123456790",
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2,
            10000.0,
        )
        .await
        .expect("mall reverse must pass");
    assert_eq!(reverse.refund_type.as_deref(), Some("REVERSE"));

    let capture = mall_no_cvv
        .capture(
            REF_TOKEN,
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1,
            "123456789",
            "12345",
            1000.0,
        )
        .await
        .expect("mall capture must pass");
    assert_eq!(capture.captured_amount, 1000.0);

    // Zero-HTTP validation guard across all 6 Mall endpoints
    let unused = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused)
        .await;
    let guard = MallFullTransaction::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(unused.uri()),
    );
    let bad_second = MallTransactionCreateDetails::build_with(100.0, "597055555574", "ok-1").add(
        200.0,
        "1234567890123",
        "ok-2",
    );
    assert!(guard
        .create("bo", "s", "4239000000000000", "22/10", &bad_second, None)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .installments(REF_TOKEN, &MallFullTransactionInstallmentsDetails::build())
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .commit(REF_TOKEN, &MallTransactionCommitDetails::build())
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .status(&"t".repeat(65))
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .refund(REF_TOKEN, "bo", "1234567890123", 10.0)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .capture(REF_TOKEN, "597055555574", "bo", "1234567", 10.0)
        .await
        .unwrap_err()
        .is_validation());
}

#[tokio::test]
async fn referencia_transaccion_completa_http_error_status_matrix() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);
    let matrix = [
        (400u16, "JSON inválido"),
        (401u16, "No autorizado"),
        (403u16, "Prohibido"),
        (404u16, "Transacción no encontrada"),
        (405u16, "Método no permitido"),
        (406u16, "Formato no aceptado"),
        (409u16, "Conflicto"),
        (415u16, "Content-Type no soportado"),
        (422u16, "token is required"),
        (429u16, "Demasiadas solicitudes"),
        (500u16, "Error interno"),
        (502u16, "Bad gateway"),
        (503u16, "No disponible"),
    ];

    for (code, message) in matrix {
        Mock::given(method("GET"))
            .and(path(format!("{base}/transactions/tok_{code}")))
            .respond_with(
                ResponseTemplate::new(code).set_body_json(json!({ "error_message": message })),
            )
            .mount(&server)
            .await;
    }

    // Mall installments failing on the 2nd child request after 1st succeeds
    let partial_tok = "p".repeat(64);
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{partial_tok}/installments"
        )))
        .and(body_json(json!({
            "commerce_code": "597055555574",
            "buy_order": "child-1",
            "installments_number": 3
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 1000,
            "id_query_installments": 1
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{partial_tok}/installments"
        )))
        .and(body_json(json!({
            "commerce_code": "597055555575",
            "buy_order": "child-2",
            "installments_number": 6
        })))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "mensaje": "Comercio sin cuotas" })),
        )
        .mount(&server)
        .await;

    // HTTP 200 business error, empty body, malformed JSON, and delayed timeout
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/tok_biz_200")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "error_message": "Transaction expired" })),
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
        .respond_with(ResponseTemplate::new(200).set_body_string("{broken"))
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
        integration_commerce_codes::TRANSACCION_COMPLETA,
        integration_api_keys::WEBPAY,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let tx = FullTransaction::new(opts.clone());
    let mall = MallFullTransaction::new(opts);

    for (code, message) in matrix {
        let tok = format!("tok_{code}");
        let err = tx
            .status(&tok)
            .await
            .expect_err("non-2xx HTTP status must fail");
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);
        assert_eq!(err.code(), i32::from(code));
        assert_eq!(err.message(), message);

        let mall_err = mall.status(&tok).await.expect_err("mall non-2xx must fail");
        assert_eq!(mall_err.kind, WebpayErrorKind::TransactionStatus);
        assert_eq!(mall_err.http_status(), Some(code));
    }

    let partial_details = MallFullTransactionInstallmentsDetails::build_with(
        "597055555574",
        "child-1",
        3,
    )
    .add("597055555575", "child-2", 6);
    let partial_err = mall
        .installments(&partial_tok, &partial_details)
        .await
        .expect_err("2nd child failure must fail whole mall installments");
    assert_eq!(partial_err.kind, WebpayErrorKind::TransactionInstallment);
    assert_eq!(partial_err.http_status(), Some(422));
    assert_eq!(partial_err.message(), "Comercio sin cuotas");

    let biz_err = tx
        .commit("tok_biz_200", None, None, None)
        .await
        .expect_err("200 business error");
    assert_eq!(biz_err.kind, WebpayErrorKind::TransactionCommit);
    assert_eq!(biz_err.code(), -1);
    assert_eq!(biz_err.message(), "Transaction expired");

    let empty_err = tx.refund("tok_empty", 10.0).await.expect_err("empty body");
    assert_eq!(empty_err.kind, WebpayErrorKind::TransactionRefund);

    let json_err = tx
        .capture("tok_badjson", "bo", "123456", 10.0)
        .await
        .expect_err("bad json");
    assert_eq!(json_err.kind, WebpayErrorKind::TransactionCapture);

    let slow_tx = FullTransaction::new(
        WebpayOptions::with_timeout(
            integration_commerce_codes::TRANSACCION_COMPLETA,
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
async fn referencia_transaccion_completa_blocking_supports_sin_cvv_and_mall() {
    use transbank_rust_sdk::blocking;

    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "token": REF_TOKEN })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{REF_TOKEN}/installments"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 1667,
            "id_query_installments": 7,
            "deferred_periods": []
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 5000,
            "status": "AUTHORIZED",
            "buy_order": "mall-blocking",
            "details": [{
                "commerce_code": integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
                "buy_order": "child-blocking",
                "amount": 5000,
                "response_code": 0
            }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 5000,
            "status": "AUTHORIZED",
            "buy_order": "mall-blocking",
            "balance": 0,
            "details": [{ "commerce_code": "597055555574", "buy_order": "child-blocking", "amount": 5000 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFY",
            "nullified_amount": 5000,
            "balance": 0,
            "response_code": 0
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{REF_TOKEN}/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "654321",
            "captured_amount": 5000,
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

    let unused = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused)
        .await;

    let uri = server.uri();
    let unused_uri = unused.uri();
    tokio::task::spawn_blocking(move || {
        assert_eq!(
            blocking::FullTransaction::build_for_integration("597055555530", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Test
        );
        assert_eq!(
            blocking::MallFullTransaction::build_for_production("597055555573", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Live
        );

        let opts = WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA_SIN_CVV,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(&uri);

        // All 6 endpoints on blocking::FullTransaction (+ create with CVV & create_without_cvv)
        let tx = blocking::FullTransaction::new(opts.clone());
        assert_eq!(
            tx.create(
                "with-cvv-blocking",
                "sess-blocking",
                5000.0,
                123,
                "4239000000000000",
                "22/10",
            )
            .expect("blocking create with cvv")
            .token
            .as_deref(),
            Some(REF_TOKEN)
        );
        assert_eq!(
            tx.create_without_cvv(
                "sin-cvv-blocking",
                "sess-blocking",
                5000.0,
                "4239000000000000",
                "22/10",
            )
            .expect("blocking create_without_cvv")
            .token
            .as_deref(),
            Some(REF_TOKEN)
        );
        assert_eq!(
            tx.installments(REF_TOKEN, 3)
                .expect("blocking installments")
                .id_query_installments,
            Some(7)
        );
        assert_eq!(
            tx.commit(REF_TOKEN, Some(7), None, Some(false))
                .expect("blocking commit")
                .status
                .as_deref(),
            Some("AUTHORIZED")
        );
        assert_eq!(
            tx.status(REF_TOKEN)
                .expect("blocking status")
                .balance_as_f64(),
            Some(0.0)
        );
        assert_eq!(
            tx.refund(REF_TOKEN, 5000.0)
                .expect("blocking refund")
                .refund_type
                .as_deref(),
            Some("NULLIFY")
        );
        assert_eq!(
            tx.capture(REF_TOKEN, "bo", "654321", 5000.0)
                .expect("blocking capture")
                .captured_amount,
            5000.0
        );

        // All 6 endpoints on blocking::MallFullTransaction
        let mall = blocking::MallFullTransaction::new(opts);
        let mall_d = MallTransactionCreateDetails::build_with(
            5000.0,
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
            "child-blocking",
        );
        assert_eq!(
            mall.create(
                "mall-blocking",
                "sess",
                "4239000000000000",
                "22/10",
                &mall_d,
                Some(123),
            )
            .expect("blocking mall create with cvv")
            .token
            .as_deref(),
            Some(REF_TOKEN)
        );
        assert_eq!(
            mall.installments(
                REF_TOKEN,
                &MallFullTransactionInstallmentsDetails::build_with(
                    integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
                    "child-blocking",
                    3,
                ),
            )
            .expect("blocking mall installments")
            .response_list()
            .len(),
            1
        );
        let commit_details = MallTransactionCommitDetails::build_without_installments(
            integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
            "child-blocking",
        );
        assert_eq!(
            mall.commit(REF_TOKEN, &commit_details)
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
            Some("mall-blocking")
        );
        assert_eq!(
            mall.refund(
                REF_TOKEN,
                "child-blocking",
                integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
                5000.0,
            )
            .expect("blocking mall refund")
            .nullified_amount,
            5000.0
        );
        assert_eq!(
            mall.capture(
                REF_TOKEN,
                integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
                "child-blocking",
                "654321",
                5000.0,
            )
            .expect("blocking mall capture")
            .captured_amount,
            5000.0
        );

        // Blocking error, timeout, and zero-HTTP local validation
        let err = tx.status("tok_err").expect_err("blocking 422");
        assert_eq!(err.http_status(), Some(422));
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);

        let slow_mall = blocking::MallFullTransaction::new(
            WebpayOptions::with_timeout("597055555573", "key", IntegrationType::ServerMock, 50)
                .with_base_url(&uri),
        );
        assert!(slow_mall
            .status("tok_slow")
            .expect_err("blocking timeout")
            .is_transport());

        let guard = blocking::FullTransaction::new(
            WebpayOptions::new("597055555530", "key", IntegrationType::ServerMock)
                .with_base_url(unused_uri),
        );
        assert!(guard
            .create("bo", "s", 100.0, 123, &"4".repeat(20), "22/10")
            .expect_err("blocking validation")
            .is_validation());
    })
    .await
    .expect("blocking worker thread panicked");
}
