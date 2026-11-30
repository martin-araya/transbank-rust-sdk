use serde_json::json;
use transbank_rust_sdk::patpass::PatpassStartInput;
use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails as OneclickMallDetails;
use transbank_rust_sdk::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
use transbank_rust_sdk::webpay::transaccioncompleta::responses::MallFullTransactionInstallmentsDetails;
use transbank_rust_sdk::{
    api_constants, get_patpass_integration_url, get_webpay_integration_url, integration_api_keys,
    integration_commerce_codes, FullTransaction, IntegrationType, MallFullTransaction,
    MallTransactionCreateDetails, OneclickMallBinInfo, OneclickMallInscription,
    OneclickMallTransaction, PatpassInscription, PatpassOptions, WebpayErrorKind, WebpayOptions,
    WebpayPlusMallTransaction, WebpayPlusTransaction,
};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TEST_TOKEN: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

#[test]
fn builders_set_expected_environments_and_credentials() {
    let wp_int = WebpayPlusTransaction::build_for_integration("597012345678", "wp-key");
    assert_eq!(wp_int.options().as_options().commerce_code, "597012345678");
    assert_eq!(
        wp_int.options().as_options().integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        get_webpay_integration_url(wp_int.options().as_options().integration_type),
        "https://webpay3gint.transbank.cl"
    );

    let wp_prod = WebpayPlusTransaction::build_for_production("597012345678", "wp-key");
    assert_eq!(
        wp_prod.options().as_options().integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        get_webpay_integration_url(wp_prod.options().as_options().integration_type),
        "https://webpay3g.transbank.cl"
    );

    let pp_int = PatpassInscription::build_for_integration("28299257", "pp-key");
    assert_eq!(
        get_patpass_integration_url(pp_int.options().as_options().integration_type),
        "https://pagoautomaticocontarjetasint.transbank.cl"
    );
    let pp_prod = PatpassInscription::build_for_production("28299257", "pp-key");
    assert_eq!(
        get_patpass_integration_url(pp_prod.options().as_options().integration_type),
        "https://www.pagoautomaticocontarjetas.cl"
    );

    assert_eq!(
        OneclickMallInscription::build_for_integration("1", "k")
            .options()
            .as_options()
            .integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        OneclickMallTransaction::build_for_production("1", "k")
            .options()
            .as_options()
            .integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        OneclickMallBinInfo::build_for_integration("1", "k")
            .options()
            .as_options()
            .integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        FullTransaction::build_for_production("1", "k")
            .options()
            .as_options()
            .integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        MallFullTransaction::build_for_integration("1", "k")
            .options()
            .as_options()
            .integration_type,
        IntegrationType::Test
    );
}

#[tokio::test]
async fn patpass_inscription_start_and_status_flow() {
    let server = MockServer::start().await;
    let start_path = format!(
        "/{}/patInscription",
        api_constants::PATPASS_COMERCIO_ENDPOINT
    );
    let status_path = format!("/{}/status", api_constants::PATPASS_COMERCIO_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(&start_path))
        .and(header(
            "Commercecode",
            integration_commerce_codes::PATPASS_COMERCIO,
        ))
        .and(header(
            "Authorization",
            integration_api_keys::PATPASS_COMERCIO,
        ))
        .and(body_json(json!({
            "url": "https://commerce.cl/commit",
            "nombre": "Ana",
            "serviceId": "svc-1",
            "finalUrl": "https://commerce.cl/final",
            "commerceCode": integration_commerce_codes::PATPASS_COMERCIO
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "token": TEST_TOKEN,
            "url": "https://pagoautomaticocontarjetasint.transbank.cl/login"
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(&status_path))
        .and(header(
            "Commercecode",
            integration_commerce_codes::PATPASS_COMERCIO,
        ))
        .and(header(
            "Authorization",
            integration_api_keys::PATPASS_COMERCIO,
        ))
        .and(body_json(json!({ "token": TEST_TOKEN })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "authorized": true,
            "voucherUrl": "https://pagoautomaticocontarjetasint.transbank.cl/voucher"
        })))
        .mount(&server)
        .await;

    let opts = PatpassOptions::new(
        integration_commerce_codes::PATPASS_COMERCIO,
        integration_api_keys::PATPASS_COMERCIO,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let client = PatpassInscription::new(opts);

    let mut input = PatpassStartInput::new(
        "https://commerce.cl/commit",
        "svc-1",
        "https://commerce.cl/final",
    );
    input.nombre = Some("Ana".into());

    let start = client
        .start(input)
        .await
        .expect("patpass start should succeed");
    assert_eq!(start.token.as_deref(), Some(TEST_TOKEN));

    let status = client
        .status(TEST_TOKEN)
        .await
        .expect("patpass status should succeed");
    assert!(status.authorized);
    assert_eq!(
        status.voucher_url.as_deref(),
        Some("https://pagoautomaticocontarjetasint.transbank.cl/voucher")
    );
}

#[tokio::test]
async fn webpay_plus_normal_and_deferred_full_flow() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::WEBPAY_PLUS,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(body_json(json!({
            "buy_order": "bo-1",
            "session_id": "s-1",
            "amount": 1000.0,
            "return_url": "https://commerce.cl/return"
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "token": TEST_TOKEN,
            "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSY",
            "amount": 1000.0,
            "status": "AUTHORIZED",
            "buy_order": "bo-1",
            "session_id": "s-1",
            "card_detail": { "card_number": "6623" },
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "vci": "TSY",
            "amount": 1000.0,
            "status": "AUTHORIZED",
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{TEST_TOKEN}/refunds")))
        .and(body_json(json!({ "amount": 1000.0 })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "type": "REVERSED",
            "balance": 0.0,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{TEST_TOKEN}/capture")))
        .and(body_json(json!({
            "buy_order": "bo-1",
            "authorization_code": "1213",
            "capture_amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "1213",
            "authorization_date": "2026-11-29T20:00:00Z",
            "captured_amount": 1000.0,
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
        .create("bo-1", "s-1", 1000.0, "https://commerce.cl/return")
        .await
        .expect("create should succeed");
    assert_eq!(created.token.as_deref(), Some(TEST_TOKEN));

    let committed = tx.commit(TEST_TOKEN).await.expect("commit should succeed");
    assert_eq!(committed.status.as_deref(), Some("AUTHORIZED"));
    assert_eq!(
        committed
            .card_detail
            .as_ref()
            .and_then(|c| c.card_number.as_deref()),
        Some("6623")
    );

    let status = tx.status(TEST_TOKEN).await.expect("status should succeed");
    assert_eq!(status.amount, 1000.0);

    let refunded = tx
        .refund(TEST_TOKEN, 1000.0)
        .await
        .expect("refund should succeed");
    assert_eq!(refunded.refund_type.as_deref(), Some("REVERSED"));

    let captured = tx
        .capture(TEST_TOKEN, "bo-1", "1213", 1000.0)
        .await
        .expect("capture should succeed");
    assert_eq!(captured.captured_amount, 1000.0);

    let invalid = tx.create("   ", "s-1", 1000.0, "https://commerce.cl").await;
    assert!(invalid.is_err());
}

#[tokio::test]
async fn webpay_plus_mall_flow() {
    let server = MockServer::start().await;
    let base = format!("/{}/transactions", api_constants::WEBPAY_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(&base))
        .and(body_json(json!({
            "buy_order": "mall-1",
            "session_id": "sess-1",
            "return_url": "https://commerce.cl/ret",
            "details": [{
                "amount": 1000.0,
                "commerce_code": integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
                "buy_order": "child-1"
            }]
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "token": TEST_TOKEN,
            "url": "https://webpay3gint.transbank.cl/init"
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "mall-1",
            "details": [{
                "amount": 1000.0,
                "commerce_code": integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
                "buy_order": "child-1",
                "status": "AUTHORIZED"
            }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "buy_order": "mall-1",
            "details": []
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/{TEST_TOKEN}/refunds")))
        .and(body_json(json!({
            "buy_order": "child-1",
            "commerce_code": integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
            "amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "type": "REVERSED",
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/{TEST_TOKEN}/capture")))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
            "buy_order": "child-1",
            "authorization_code": "1213",
            "capture_amount": 500.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "1213",
            "captured_amount": 500.0,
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
        1000.0,
        integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
        "child-1",
    );
    let created = mall
        .create("mall-1", "sess-1", "https://commerce.cl/ret", &details)
        .await
        .expect("mall create should succeed");
    assert_eq!(created.token.as_deref(), Some(TEST_TOKEN));

    let committed = mall
        .commit(TEST_TOKEN)
        .await
        .expect("mall commit should succeed");
    assert_eq!(committed.details.len(), 1);
    assert_eq!(
        mall.status(TEST_TOKEN)
            .await
            .expect("mall status")
            .buy_order
            .as_deref(),
        Some("mall-1")
    );
    assert_eq!(
        mall.refund(
            TEST_TOKEN,
            "child-1",
            integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
            1000.0
        )
        .await
        .expect("mall refund")
        .refund_type
        .as_deref(),
        Some("REVERSED")
    );
    assert_eq!(
        mall.capture(
            integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
            TEST_TOKEN,
            "child-1",
            "1213",
            500.0
        )
        .await
        .expect("mall capture")
        .captured_amount,
        500.0
    );

    assert!(mall
        .create(
            "mall-1",
            "sess-1",
            "https://commerce.cl/ret",
            &MallTransactionCreateDetails::build()
        )
        .await
        .is_err());
}

#[tokio::test]
async fn oneclick_mall_inscription_transaction_and_bin_info_flow() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::ONECLICK_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/inscriptions")))
        .and(body_json(json!({
            "username": "user1",
            "email": "u@example.com",
            "response_url": "https://commerce.cl/fin"
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "token": TEST_TOKEN,
            "url_webpay": "https://webpay3gint.transbank.cl/inscription"
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response_code": 0,
            "tbk_user": "tbk-user-1",
            "authorization_code": "1213",
            "card_type": "Visa",
            "card_number": "XXXXXXXXXXXX6623"
        })))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .and(body_json(json!({
            "username": "user1",
            "tbk_user": "tbk-user-1"
        })))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "username": "user1",
            "tbk_user": "tbk-user-1",
            "buy_order": "parent-1",
            "details": [{
                "amount": 1500.0,
                "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
                "buy_order": "child-1",
                "installments_number": 1
            }]
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "buy_order": "parent-1",
            "details": [{ "amount": 1500.0, "status": "AUTHORIZED", "response_code": 0 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/parent-1")))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "buy_order": "parent-1",
            "details": [{ "amount": 1500.0, "balance": 1500.0 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/parent-1/refunds")))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "detail_buy_order": "child-1",
            "amount": 1500.0
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "type": "REVERSED",
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/capture")))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "buy_order": "child-1",
            "authorization_code": "1213",
            "capture_amount": 1500.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "1213",
            "captured_amount": 1500.0,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/bin_info")))
        .and(body_json(json!({ "tbk_user": "tbk-user-1" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "bin_issuer": "TEST BANK",
            "bin_payment_type": "CREDIT",
            "bin_brand": "VISA"
        })))
        .mount(&server)
        .await;

    let opts = WebpayOptions::new(
        integration_commerce_codes::ONECLICK_MALL,
        integration_api_keys::WEBPAY,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());

    let ins = OneclickMallInscription::new(opts.clone());
    assert_eq!(
        ins.start("user1", "u@example.com", "https://commerce.cl/fin")
            .await
            .expect("inscription start")
            .token
            .as_deref(),
        Some(TEST_TOKEN)
    );
    assert_eq!(
        ins.finish(TEST_TOKEN)
            .await
            .expect("inscription finish")
            .tbk_user
            .as_deref(),
        Some("tbk-user-1")
    );
    assert!(ins.delete("tbk-user-1", "user1").await.expect("delete"));

    let tx = OneclickMallTransaction::new(opts.clone());
    let details = OneclickMallDetails::build_with(
        1500.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD1,
        "child-1",
        1,
    );
    assert_eq!(
        tx.authorize("user1", "tbk-user-1", "parent-1", &details)
            .await
            .expect("authorize")
            .details[0]
            .status
            .as_deref(),
        Some("AUTHORIZED")
    );
    assert_eq!(
        tx.status("parent-1").await.expect("status").details[0].balance,
        Some(1500.0)
    );
    assert_eq!(
        tx.refund(
            "parent-1",
            integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "child-1",
            1500.0
        )
        .await
        .expect("refund")
        .refund_type
        .as_deref(),
        Some("REVERSED")
    );
    assert_eq!(
        tx.capture(
            integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "child-1",
            "1213",
            1500.0
        )
        .await
        .expect("capture")
        .captured_amount,
        1500.0
    );

    let bin = OneclickMallBinInfo::new(opts);
    assert_eq!(
        bin.query_bin("tbk-user-1")
            .await
            .expect("bin query")
            .bin_brand
            .as_deref(),
        Some("VISA")
    );
    assert!(bin.query_bin(" tbk-user-1").await.is_err());

    let server2 = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server2)
        .await;
    let ins_err = OneclickMallInscription::new(
        WebpayOptions::new("1", "k", IntegrationType::ServerMock).with_base_url(server2.uri()),
    );
    let err = ins_err
        .delete("tbk-user-1", "user1")
        .await
        .expect_err("404 must fail");
    assert_eq!(err.kind, WebpayErrorKind::InscriptionDelete);
    assert_eq!(err.code(), 404);
}

#[tokio::test]
async fn transaccion_completa_normal_and_mall_flow() {
    let server = MockServer::start().await;
    let base = format!("/{}/transactions", api_constants::WEBPAY_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(&base))
        .and(body_json(json!({
            "buy_order": "full-1",
            "session_id": "s-1",
            "amount": 1000.0,
            "card_number": "4000000000000000",
            "cvv": 123,
            "card_expiration_date": "12/28"
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({ "token": TEST_TOKEN })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(&base))
        .and(body_json(json!({
            "buy_order": "mall-full-1",
            "session_id": "s-1",
            "card_number": "4000000000000000",
            "card_expiration_date": "12/28",
            "details": [{
                "amount": 1000.0,
                "commerce_code": "597055555574",
                "buy_order": "c-1"
            }]
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({ "token": TEST_TOKEN })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/{TEST_TOKEN}/installments")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 333.3,
            "id_query_installments": 77,
            "deferred_periods": [{ "amount": 333.3, "period": 3 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "vci": "TSY",
            "amount": 1000.0,
            "buy_order": "full-1",
            "balance": "0",
            "details": [{ "commerce_code": "597055555574", "buy_order": "c-1", "amount": 1000.0, "balance": 0.0 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/{TEST_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "full-1",
            "amount": 1000.0,
            "balance": "0",
            "details": [{ "commerce_code": "597055555574", "buy_order": "c-1", "amount": 1000.0, "balance": 0.0 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/{TEST_TOKEN}/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSED",
            "nullified_amount": 1000.0,
            "balance": 0.0,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/{TEST_TOKEN}/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "1213",
            "captured_amount": 1000.0,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    let opts = WebpayOptions::new(
        integration_commerce_codes::TRANSACCION_COMPLETA,
        integration_api_keys::WEBPAY,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());

    let full = FullTransaction::new(opts.clone());
    assert_eq!(
        full.create("full-1", "s-1", 1000.0, 123, "4000000000000000", "12/28")
            .await
            .expect("full create")
            .token
            .as_deref(),
        Some(TEST_TOKEN)
    );
    assert_eq!(
        full.installments(TEST_TOKEN, 3)
            .await
            .expect("full installments")
            .id_query_installments,
        Some(77)
    );
    assert_eq!(
        full.commit(TEST_TOKEN, Some(77), Some(3), Some(true))
            .await
            .expect("full commit")
            .balance
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        full.status(TEST_TOKEN).await.expect("full status").amount,
        1000.0
    );
    assert_eq!(
        full.refund(TEST_TOKEN, 1000.0)
            .await
            .expect("full refund")
            .nullified_amount,
        1000.0
    );
    assert_eq!(
        full.capture(TEST_TOKEN, "full-1", "1213", 1000.0)
            .await
            .expect("full capture")
            .captured_amount,
        1000.0
    );

    let mall_full = MallFullTransaction::new(opts);
    let details = MallTransactionCreateDetails::build_with(1000.0, "597055555574", "c-1");
    assert_eq!(
        mall_full
            .create(
                "mall-full-1",
                "s-1",
                "4000000000000000",
                "12/28",
                &details,
                None
            )
            .await
            .expect("mall full create")
            .token
            .as_deref(),
        Some(TEST_TOKEN)
    );
    let inst_details = MallFullTransactionInstallmentsDetails::build_with("597055555574", "c-1", 3)
        .add("597055555575", "c-2", 6);
    assert_eq!(
        mall_full
            .installments(TEST_TOKEN, &inst_details)
            .await
            .expect("mall full installments")
            .response_list()
            .len(),
        2
    );
    let commit_details =
        MallTransactionCommitDetails::build_with("597055555574", "c-1", Some(77), Some(3), true);
    assert_eq!(
        mall_full
            .commit(TEST_TOKEN, &commit_details)
            .await
            .expect("mall full commit")
            .details
            .len(),
        1
    );
    assert_eq!(
        mall_full
            .status(TEST_TOKEN)
            .await
            .expect("mall full status")
            .buy_order
            .as_deref(),
        Some("full-1")
    );
    assert_eq!(
        mall_full
            .refund(TEST_TOKEN, "c-1", "597055555574", 1000.0)
            .await
            .expect("mall full refund")
            .refund_type
            .as_deref(),
        Some("REVERSED")
    );
    assert_eq!(
        mall_full
            .capture(TEST_TOKEN, "597055555574", "c-1", "1213", 1000.0)
            .await
            .expect("mall full capture")
            .captured_amount,
        1000.0
    );
}
