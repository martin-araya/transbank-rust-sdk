use serde_json::json;
use std::time::Duration;
use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails as OneclickMallDetails;
use transbank_rust_sdk::{
    api_constants, integration_api_keys, integration_commerce_codes, HttpClient, IntegrationType,
    OneclickMallBinInfo, OneclickMallInscription, OneclickMallTransaction, WebpayErrorKind,
    WebpayOptions,
};
use wiremock::matchers::{any, body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const INSCRIPTION_TOKEN: &str = "e128a9c24c0a3cbc09223973327b97c8c474f6b74be509196cce4caf162a016a";
const ALIAS_TOKEN: &str = "f128a9c24c0a3cbc09223973327b97c8c474f6b74be509196cce4caf162a016b";
const TBK_USER: &str = "b6bd6ba3-e718-4107-9386-d2b099a8dd42";

fn mock_options(uri: &str, timeout_ms: Option<u64>) -> WebpayOptions {
    match timeout_ms {
        Some(ms) => WebpayOptions::with_timeout(
            integration_commerce_codes::ONECLICK_MALL,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
            ms,
        )
        .with_base_url(uri),
        None => WebpayOptions::new(
            integration_commerce_codes::ONECLICK_MALL,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(uri),
    }
}

#[tokio::test]
async fn referencia_oneclick_builders_headers_and_zero_http_validation() {
    // Constructors & environments
    let ins_int = OneclickMallInscription::build_for_integration("597055555541", "key");
    let ins_prod = OneclickMallInscription::build_for_production("597055555541", "key");
    let tx_int = OneclickMallTransaction::build_for_integration("597055555541", "key");
    let tx_prod = OneclickMallTransaction::build_for_production("597055555541", "key");
    let bin_int = OneclickMallBinInfo::build_for_integration("597055555541", "key");
    let bin_prod = OneclickMallBinInfo::build_for_production("597055555541", "key");

    assert_eq!(
        ins_int.options().as_options().integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        ins_prod.options().as_options().integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        tx_int.options().as_options().integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        tx_prod.options().as_options().integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        bin_int.options().as_options().integration_type,
        IntegrationType::Test
    );
    assert_eq!(
        bin_prod.options().as_options().integration_type,
        IntegrationType::Live
    );

    // Mock without base_url must fail locally without hitting network
    let mock_no_url = WebpayOptions::new(
        integration_commerce_codes::ONECLICK_MALL,
        integration_api_keys::WEBPAY,
        IntegrationType::Mock,
    );
    let ins_mock = OneclickMallInscription::with_client(mock_no_url.clone(), HttpClient::new());
    let err = ins_mock
        .start("user", "u@test.cl", "https://ret.cl")
        .await
        .expect_err("Mock without base_url must fail");
    assert!(err.is_validation());
    assert_eq!(err.kind, WebpayErrorKind::InscriptionStart);

    let bin_mock = OneclickMallBinInfo::with_client(mock_no_url, HttpClient::new());
    let err = bin_mock
        .query_bin(TBK_USER)
        .await
        .expect_err("Mock without base_url on bin must fail");
    assert!(err.is_validation());
    assert_eq!(err.kind, WebpayErrorKind::QueryBin);

    // Unused MockServer verifies local validation across all 8 endpoints triggers 0 HTTP requests.
    let unused = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused)
        .await;

    let opts = mock_options(&unused.uri(), None);
    let ins = OneclickMallInscription::new(opts.clone());
    let tx = OneclickMallTransaction::new(opts.clone());
    let bin = OneclickMallBinInfo::new(opts);

    assert!(ins
        .start(" user", "a@b.cl", "https://r.cl")
        .await
        .unwrap_err()
        .is_validation());
    assert!(ins.finish(" ").await.unwrap_err().is_validation());
    assert!(ins
        .delete(TBK_USER, "user ")
        .await
        .unwrap_err()
        .is_validation());
    assert!(tx
        .authorize("user", TBK_USER, "bo", &OneclickMallDetails::build())
        .await
        .unwrap_err()
        .is_validation());
    assert!(tx
        .status(&"b".repeat(27))
        .await
        .unwrap_err()
        .is_validation());
    assert!(tx
        .refund("bo", "597055555542", &"c".repeat(27), 100.0)
        .await
        .unwrap_err()
        .is_validation());
    assert!(tx
        .capture("597055555542", "cbo", "1234567", 100.0)
        .await
        .unwrap_err()
        .is_validation());
    assert!(bin.query_bin(" tbk").await.unwrap_err().is_validation());

    // Verify exact headers sent on POST, PUT, DELETE, GET
    let hdr_server = MockServer::start().await;
    let base = format!("/{}", api_constants::ONECLICK_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/bin_info")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::ONECLICK_MALL,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(header("content-type", "application/json;charset=utf-8"))
        .and(body_json(json!({ "tbk_user": TBK_USER })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "bin_issuer": "BANCO TEST",
            "bin_payment_type": "CREDITO",
            "bin_brand": "VISA"
        })))
        .expect(1)
        .mount(&hdr_server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/{INSCRIPTION_TOKEN}")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::ONECLICK_MALL,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(header("content-type", "application/json;charset=utf-8"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "response_code": 0 })))
        .expect(1)
        .mount(&hdr_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::ONECLICK_MALL,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(header("content-type", "application/json;charset=utf-8"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&hdr_server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/bo-hdr")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::ONECLICK_MALL,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "buy_order": "bo-hdr" })))
        .expect(1)
        .mount(&hdr_server)
        .await;

    let hdr_opts = mock_options(&hdr_server.uri(), None);
    OneclickMallBinInfo::new(hdr_opts.clone())
        .query_bin(TBK_USER)
        .await
        .expect("query_bin headers");
    OneclickMallInscription::new(hdr_opts.clone())
        .finish(INSCRIPTION_TOKEN)
        .await
        .expect("finish headers");
    OneclickMallInscription::new(hdr_opts.clone())
        .delete(TBK_USER, "juanperez")
        .await
        .expect("delete headers");
    OneclickMallTransaction::new(hdr_opts)
        .status("bo-hdr")
        .await
        .expect("status headers");
}

#[tokio::test]
async fn referencia_oneclick_all_eight_endpoints_async() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::ONECLICK_ENDPOINT);

    // 1. POST /inscriptions
    Mock::given(method("POST"))
        .and(path(format!("{base}/inscriptions")))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::ONECLICK_MALL,
        ))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .and(header("content-type", "application/json;charset=utf-8"))
        .and(body_json(json!({
            "username": "juanperez",
            "email": "juan.perez@gmail.com",
            "response_url": "http://www.comercio.cl/return_inscription"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": INSCRIPTION_TOKEN,
            "url_webpay": "https://webpay3g.transbank.cl/webpayserver/bp_inscription.cgi"
        })))
        .mount(&server)
        .await;

    // 2a. PUT /inscriptions/{token} (tbk_user)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/{INSCRIPTION_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response_code": 0,
            "tbk_user": TBK_USER,
            "authorization_code": "123456",
            "card_type": "Visa",
            "card_number": "XXXXXXXXXXXX6623"
        })))
        .mount(&server)
        .await;

    // 2b. PUT /inscriptions/{token} (alias transbank_user)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/{ALIAS_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response_code": 0,
            "transbank_user": TBK_USER,
            "authorization_code": "123456",
            "card_type": "Visa",
            "card_number": "XXXXXXXXXXXX6623"
        })))
        .mount(&server)
        .await;

    // 3a. DELETE /inscriptions (204 No Content)
    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .and(body_json(json!({
            "tbk_user": TBK_USER,
            "username": "juanperez"
        })))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    // 3b. DELETE /inscriptions (200 empty body)
    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .and(body_json(json!({
            "tbk_user": TBK_USER,
            "username": "user200"
        })))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;

    // 4. POST /transactions (cuotas opcional omitida en segunda tienda + rechazo parcial + commerce_code numérico/string)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "username": "juanperez",
            "tbk_user": TBK_USER,
            "buy_order": "ordenCompra123456789",
            "details": [
                {
                    "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
                    "buy_order": "ordenCompra123445",
                    "amount": 1000.0,
                    "installments_number": 5
                },
                {
                    "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD2,
                    "buy_order": "ordenCompra123446",
                    "amount": 2000.0
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "ordenCompra123456789",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0321",
            "transaction_date": "2019-03-21T15:43:48.523Z",
            "details": [
                {
                    "amount": 1000,
                    "status": "AUTHORIZED",
                    "authorization_code": "1213",
                    "payment_type_code": "VC",
                    "response_code": 0,
                    "installments_number": 5,
                    "installments_amount": 210.5,
                    "commerce_code": 597055555542u64,
                    "buy_order": "ordenCompra123445"
                },
                {
                    "amount": 2000,
                    "status": "FAILED",
                    "authorization_code": "",
                    "payment_type_code": "VN",
                    "response_code": -1,
                    "installments_number": 0,
                    "commerce_code": "597055555543",
                    "buy_order": "ordenCompra123446"
                }
            ]
        })))
        .mount(&server)
        .await;

    // 5. GET /transactions/{buyOrder} (multi-tienda con balance Some y None)
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/ordenCompra123456789")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "ordenCompra123456789",
            "card_detail": { "card_number": "6623" },
            "accounting_date": "0321",
            "transaction_date": "2019-03-21T15:43:48.523Z",
            "details": [
                {
                    "amount": 1000,
                    "status": "PARTIALLY_NULLIFIED",
                    "authorization_code": "1213",
                    "payment_type_code": "VN",
                    "response_code": 0,
                    "installments_number": 5,
                    "installments_amount": 210.5,
                    "commerce_code": 597055555542u64,
                    "buy_order": "ordenCompra123445",
                    "balance": 500.0
                },
                {
                    "amount": 2000,
                    "status": "FAILED",
                    "response_code": -1,
                    "installments_number": 0,
                    "commerce_code": "597055555543",
                    "buy_order": "ordenCompra123446"
                }
            ]
        })))
        .mount(&server)
        .await;

    // 6a. POST /transactions/{buyOrder}/refunds (NULLIFIED con buy_order + prepaid_balance)
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/ordenCompra123456789/refunds"
        )))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "detail_buy_order": "ordenCompra123445",
            "amount": 500.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "nullified_amount": 500.0,
            "balance": 500.0,
            "prepaid_balance": 250.0,
            "response_code": 0,
            "buy_order": "ordenCompra123445"
        })))
        .mount(&server)
        .await;

    // 6b. POST /transactions/{buyOrder}/refunds (REVERSED mínimo)
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/ordenCompra123456789/refunds"
        )))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD2,
            "detail_buy_order": "ordenCompra123446",
            "amount": 2000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSED"
        })))
        .mount(&server)
        .await;

    // 7. PUT /transactions/capture
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/capture")))
        .and(body_json(json!({
            "commerce_code": integration_commerce_codes::ONECLICK_MALL_DEFERRED_CHILD1,
            "buy_order": "OCDT12345678",
            "capture_amount": 50.0,
            "authorization_code": "1213"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "152759",
            "authorization_date": "2020-04-03T01:49:50.181Z",
            "captured_amount": 50,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    // 8. POST /bin_info
    Mock::given(method("POST"))
        .and(path(format!("{base}/bin_info")))
        .and(body_json(json!({ "tbk_user": TBK_USER })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "bin_issuer": "BANCO DE CHILE",
            "bin_payment_type": "CREDITO",
            "bin_brand": "VISA"
        })))
        .mount(&server)
        .await;

    let opts = mock_options(&server.uri(), None);
    let ins = OneclickMallInscription::new(opts.clone());
    let tx = OneclickMallTransaction::new(opts.clone());
    let bin = OneclickMallBinInfo::new(opts);

    let started = ins
        .start(
            "juanperez",
            "juan.perez@gmail.com",
            "http://www.comercio.cl/return_inscription",
        )
        .await
        .expect("oneclick start");
    assert_eq!(started.token.as_deref(), Some(INSCRIPTION_TOKEN));
    assert!(started
        .url_webpay
        .as_deref()
        .is_some_and(|u| u.contains("bp_inscription")));

    let finished = ins
        .finish(INSCRIPTION_TOKEN)
        .await
        .expect("oneclick finish");
    assert_eq!(finished.tbk_user.as_deref(), Some(TBK_USER));
    assert_eq!(finished.response_code, 0);

    let finished_alias = ins
        .finish(ALIAS_TOKEN)
        .await
        .expect("oneclick finish alias");
    assert_eq!(finished_alias.tbk_user.as_deref(), Some(TBK_USER));

    let bin_info = bin.query_bin(TBK_USER).await.expect("oneclick query_bin");
    assert_eq!(bin_info.bin_issuer.as_deref(), Some("BANCO DE CHILE"));
    assert_eq!(bin_info.bin_payment_type.as_deref(), Some("CREDITO"));
    assert_eq!(bin_info.bin_brand.as_deref(), Some("VISA"));

    let details = OneclickMallDetails::build_with(
        1000.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD1,
        "ordenCompra123445",
        5,
    )
    .add_without_installments(
        2000.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD2,
        "ordenCompra123446",
    );

    let authorized = tx
        .authorize("juanperez", TBK_USER, "ordenCompra123456789", &details)
        .await
        .expect("oneclick authorize");
    assert_eq!(
        authorized.details[0].commerce_code.as_deref(),
        Some("597055555542")
    );
    assert_eq!(authorized.details[0].installments_amount, 210.5);
    assert_eq!(authorized.details[0].response_code, 0);
    assert_eq!(
        authorized.details[1].commerce_code.as_deref(),
        Some("597055555543")
    );
    assert_eq!(authorized.details[1].status.as_deref(), Some("FAILED"));
    assert_eq!(authorized.details[1].response_code, -1);

    let status = tx
        .status("ordenCompra123456789")
        .await
        .expect("oneclick status");
    assert_eq!(
        status.details[0].commerce_code.as_deref(),
        Some("597055555542")
    );
    assert_eq!(status.details[0].balance, Some(500.0));
    assert_eq!(status.details[0].installments_amount, 210.5);
    assert_eq!(status.details[1].balance, None);
    assert_eq!(status.details[1].response_code, -1);

    let nullify = tx
        .refund(
            "ordenCompra123456789",
            integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "ordenCompra123445",
            500.0,
        )
        .await
        .expect("oneclick nullify");
    assert_eq!(nullify.refund_type.as_deref(), Some("NULLIFIED"));
    assert_eq!(nullify.buy_order.as_deref(), Some("ordenCompra123445"));
    assert_eq!(nullify.balance, 500.0);
    assert_eq!(nullify.prepaid_balance, Some(250.0));

    let reverse = tx
        .refund(
            "ordenCompra123456789",
            integration_commerce_codes::ONECLICK_MALL_CHILD2,
            "ordenCompra123446",
            2000.0,
        )
        .await
        .expect("oneclick reverse");
    assert_eq!(reverse.refund_type.as_deref(), Some("REVERSED"));
    assert_eq!(reverse.buy_order, None);
    assert_eq!(reverse.prepaid_balance, None);

    let captured = tx
        .capture(
            integration_commerce_codes::ONECLICK_MALL_DEFERRED_CHILD1,
            "OCDT12345678",
            "1213",
            50.0,
        )
        .await
        .expect("oneclick capture");
    assert_eq!(captured.captured_amount, 50.0);

    assert!(ins.delete(TBK_USER, "juanperez").await.expect("delete 204"));
    assert!(ins.delete(TBK_USER, "user200").await.expect("delete 200"));
}

#[tokio::test]
async fn referencia_oneclick_null_safety_and_business_rejections() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::ONECLICK_ENDPOINT);

    // Finish: response_code null -> 0, and explicit rejection -1
    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/tok_null")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response_code": null,
            "tbk_user": null,
            "authorization_code": null,
            "card_type": null,
            "card_number": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/tok_rej")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response_code": -1,
            "card_type": "Visa"
        })))
        .mount(&server)
        .await;

    // Authorize with details: null and numeric nulls inside details
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "username": "null_user",
            "tbk_user": TBK_USER,
            "buy_order": "bo-null-list",
            "details": [{
                "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
                "buy_order": "c1",
                "amount": 100.0
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "bo-null-list",
            "details": null
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "username": "null_nums",
            "tbk_user": TBK_USER,
            "buy_order": "bo-null-nums",
            "details": [{
                "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
                "buy_order": "c2",
                "amount": 100.0
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "details": [{
                "amount": null,
                "installments_number": null,
                "response_code": null,
                "installments_amount": null,
                "commerce_code": null
            }]
        })))
        .mount(&server)
        .await;

    // Status with details: null and numeric nulls
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/bo-status-null")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "details": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/bo-status-detail-null")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "details": [{
                "amount": null,
                "response_code": null,
                "installments_number": null,
                "balance": null,
                "installments_amount": null
            }]
        })))
        .mount(&server)
        .await;

    // Refund & Capture numeric nulls
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/bo-null/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": null,
            "balance": null,
            "response_code": null,
            "nullified_amount": null,
            "prepaid_balance": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "captured_amount": null,
            "response_code": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/bin_info")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&server)
        .await;

    let opts = mock_options(&server.uri(), None);
    let ins = OneclickMallInscription::new(opts.clone());
    let tx = OneclickMallTransaction::new(opts.clone());
    let bin = OneclickMallBinInfo::new(opts);

    let fin_null = ins.finish("tok_null").await.expect("finish null safety");
    assert_eq!(fin_null.response_code, 0);
    assert_eq!(fin_null.tbk_user, None);

    let fin_rej = ins.finish("tok_rej").await.expect("finish rejection 200");
    assert_eq!(fin_rej.response_code, -1);

    let d1 = OneclickMallDetails::build_without_installments(
        100.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD1,
        "c1",
    );
    let auth_null_list = tx
        .authorize("null_user", TBK_USER, "bo-null-list", &d1)
        .await
        .expect("authorize null details");
    assert!(auth_null_list.details.is_empty());

    let d2 = OneclickMallDetails::build_without_installments(
        100.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD1,
        "c2",
    );
    let auth_null_nums = tx
        .authorize("null_nums", TBK_USER, "bo-null-nums", &d2)
        .await
        .expect("authorize numeric nulls");
    assert_eq!(auth_null_nums.details[0].amount, 0.0);
    assert_eq!(auth_null_nums.details[0].installments_number, 0);
    assert_eq!(auth_null_nums.details[0].response_code, 0);
    assert_eq!(auth_null_nums.details[0].installments_amount, 0.0);
    assert_eq!(auth_null_nums.details[0].commerce_code, None);

    assert!(tx
        .status("bo-status-null")
        .await
        .expect("status null list")
        .details
        .is_empty());
    let st_null_detail = tx
        .status("bo-status-detail-null")
        .await
        .expect("status detail numeric nulls");
    assert_eq!(st_null_detail.details[0].amount, 0.0);
    assert_eq!(st_null_detail.details[0].balance, None);
    assert_eq!(st_null_detail.details[0].installments_amount, 0.0);

    let ref_null = tx
        .refund(
            "bo-null",
            integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "c1",
            10.0,
        )
        .await
        .expect("refund numeric nulls");
    assert_eq!(ref_null.balance, 0.0);
    assert_eq!(ref_null.nullified_amount, 0.0);
    assert_eq!(ref_null.prepaid_balance, None);

    let cap_null = tx
        .capture(
            integration_commerce_codes::ONECLICK_MALL_DEFERRED_CHILD1,
            "c1",
            "1213",
            10.0,
        )
        .await
        .expect("capture numeric nulls");
    assert_eq!(cap_null.captured_amount, 0.0);
    assert_eq!(cap_null.response_code, 0);

    let bin_empty = bin.query_bin(TBK_USER).await.expect("bin empty json");
    assert_eq!(bin_empty.bin_issuer, None);
    assert_eq!(bin_empty.bin_payment_type, None);
    assert_eq!(bin_empty.bin_brand, None);
}

#[tokio::test]
async fn referencia_oneclick_http_error_status_matrix_and_timeouts() {
    let base = format!("/{}", api_constants::ONECLICK_ENDPOINT);
    let matrix = [
        (400u16, "JSON inválido"),
        (401u16, "No autorizado"),
        (403u16, "Prohibido"),
        (404u16, "No encontrado"),
        (405u16, "Método no permitido"),
        (406u16, "Formato no aceptado"),
        (409u16, "Conflicto"),
        (415u16, "Tipo de contenido inválido"),
        (422u16, "token is required"),
        (500u16, "Error inesperado"),
        (502u16, "Bad Gateway"),
        (503u16, "Servicio no disponible"),
    ];

    for (code, message) in matrix {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("{base}/transactions/bo-err")))
            .respond_with(
                ResponseTemplate::new(code).set_body_json(json!({ "error_message": message })),
            )
            .mount(&server)
            .await;

        let tx = OneclickMallTransaction::new(mock_options(&server.uri(), None));
        let err = tx
            .status("bo-err")
            .await
            .expect_err("non-2xx must return error");
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);
        assert_eq!(err.code(), i32::from(code));
        assert_eq!(err.http_status(), Some(code));
        assert!(err.is_http_api());
        assert_eq!(err.message(), message);
    }

    // Verify exact WebpayErrorKind across all remaining 7 endpoints + non-JSON 500 + malformed 200 JSON
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/inscriptions")))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "error_message": "bad start" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/tok_404")))
        .respond_with(
            ResponseTemplate::new(404).set_body_json(json!({ "error_message": "not found" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .respond_with(ResponseTemplate::new(500).set_body_string("plain text gateway error"))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .respond_with(
            ResponseTemplate::new(409).set_body_json(json!({ "error_message": "dup buy_order" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/bo-ref/refunds")))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "error_message": "cannot refund" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/bin_info")))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "code": 78,
            "message": "User not found"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/bo-slow")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({}))
                .set_delay(Duration::from_millis(200)),
        )
        .mount(&server)
        .await;

    let opts = mock_options(&server.uri(), None);
    let ins = OneclickMallInscription::new(opts.clone());
    let tx = OneclickMallTransaction::new(opts.clone());
    let bin = OneclickMallBinInfo::new(opts);

    let err_start = ins.start("u", "e@t.cl", "https://r.cl").await.unwrap_err();
    assert_eq!(err_start.kind, WebpayErrorKind::InscriptionStart);
    assert_eq!(err_start.http_status(), Some(422));

    let err_finish = ins.finish("tok_404").await.unwrap_err();
    assert_eq!(err_finish.kind, WebpayErrorKind::InscriptionFinish);
    assert_eq!(err_finish.http_status(), Some(404));

    let err_del = ins.delete(TBK_USER, "u").await.unwrap_err();
    assert_eq!(err_del.kind, WebpayErrorKind::InscriptionDelete);
    assert_eq!(err_del.http_status(), Some(500));
    assert_eq!(err_del.message(), "Unspecified message by Webpay API");

    let details = OneclickMallDetails::build_without_installments(10.0, "597055555542", "c1");
    let err_auth = tx
        .authorize("u", TBK_USER, "bo-dup", &details)
        .await
        .unwrap_err();
    assert_eq!(err_auth.kind, WebpayErrorKind::TransactionAuthorize);
    assert_eq!(err_auth.http_status(), Some(409));

    let err_ref = tx
        .refund("bo-ref", "597055555542", "c1", 10.0)
        .await
        .unwrap_err();
    assert_eq!(err_ref.kind, WebpayErrorKind::TransactionRefund);
    assert_eq!(err_ref.http_status(), Some(422));

    let err_cap = tx
        .capture("597055555548", "c1", "123456", 10.0)
        .await
        .unwrap_err();
    assert_eq!(err_cap.kind, WebpayErrorKind::TransactionCapture);
    assert!(!err_cap.is_http_api());
    assert_eq!(err_cap.code(), -1);

    let err_bin = bin.query_bin(TBK_USER).await.unwrap_err();
    assert_eq!(err_bin.kind, WebpayErrorKind::QueryBin);
    assert_eq!(err_bin.http_status(), Some(422));
    assert_eq!(err_bin.message(), "User not found");

    // Timeout transport error
    let slow_tx = OneclickMallTransaction::new(mock_options(&server.uri(), Some(50)));
    let err_timeout = slow_tx.status("bo-slow").await.expect_err("must time out");
    assert_eq!(err_timeout.kind, WebpayErrorKind::TransactionStatus);
    assert!(err_timeout.is_transport());
}

#[cfg(feature = "blocking")]
#[tokio::test]
async fn referencia_oneclick_all_eight_endpoints_blocking() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::ONECLICK_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/inscriptions")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": INSCRIPTION_TOKEN,
            "url_webpay": "https://webpay3gint.transbank.cl/insc"
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/inscriptions/{INSCRIPTION_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response_code": 0,
            "tbk_user": "tbk-u-blk",
            "authorization_code": "123456",
            "card_type": "Visa",
            "card_number": "XXXX6623"
        })))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .and(body_json(json!({
            "tbk_user": "tbk-u-blk",
            "username": "u-blk"
        })))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(format!("{base}/inscriptions")))
        .and(body_json(json!({
            "tbk_user": "tbk-err",
            "username": "u-err"
        })))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "error_message": "delete failed" })),
        )
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "username": "u-blk",
            "tbk_user": "tbk-u-blk",
            "buy_order": "parent-blk",
            "details": [{
                "commerce_code": integration_commerce_codes::ONECLICK_MALL_CHILD1,
                "buy_order": "child-blk",
                "amount": 1500.0
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "parent-blk",
            "details": [{
                "amount": 1500,
                "status": "AUTHORIZED",
                "commerce_code": 597055555542u64,
                "buy_order": "child-blk",
                "response_code": 0
            }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/parent-blk")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "parent-blk",
            "details": [{ "amount": 1500, "status": "AUTHORIZED", "balance": 1500.0 }]
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/parent-blk/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "buy_order": "child-blk",
            "nullified_amount": 500,
            "balance": 1000,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/capture")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorization_code": "1213",
            "captured_amount": 1500,
            "response_code": 0
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("{base}/bin_info")))
        .and(body_json(json!({ "tbk_user": "tbk-u-blk" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "bin_issuer": "SANTANDER",
            "bin_payment_type": "DEBITO",
            "bin_brand": "MASTERCARD"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/bo-slow-blk")))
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
        use transbank_rust_sdk::blocking;

        assert_eq!(
            blocking::OneclickMallInscription::build_for_integration("597055555541", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Test
        );
        assert_eq!(
            blocking::OneclickMallTransaction::build_for_production("597055555541", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Live
        );
        assert_eq!(
            blocking::OneclickMallBinInfo::build_for_integration("597055555541", "key")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Test
        );

        let opts = mock_options(&uri, None);
        let ins = blocking::OneclickMallInscription::new(opts.clone());
        let tx = blocking::OneclickMallTransaction::new(opts.clone());
        let bin = blocking::OneclickMallBinInfo::new(opts);

        assert_eq!(
            ins.start("u-blk", "u@blk.cl", "https://blk.cl/ret")
                .expect("blocking start")
                .token
                .as_deref(),
            Some(INSCRIPTION_TOKEN)
        );
        assert_eq!(
            ins.finish(INSCRIPTION_TOKEN)
                .expect("blocking finish")
                .tbk_user
                .as_deref(),
            Some("tbk-u-blk")
        );

        let bin_resp = bin.query_bin("tbk-u-blk").expect("blocking query_bin");
        assert_eq!(bin_resp.bin_issuer.as_deref(), Some("SANTANDER"));
        assert_eq!(bin_resp.bin_payment_type.as_deref(), Some("DEBITO"));
        assert_eq!(bin_resp.bin_brand.as_deref(), Some("MASTERCARD"));

        let details = OneclickMallDetails::build_without_installments(
            1500.0,
            integration_commerce_codes::ONECLICK_MALL_CHILD1,
            "child-blk",
        );
        let auth = tx
            .authorize("u-blk", "tbk-u-blk", "parent-blk", &details)
            .expect("blocking authorize");
        assert_eq!(
            auth.details[0].commerce_code.as_deref(),
            Some("597055555542")
        );
        assert_eq!(
            tx.status("parent-blk").expect("blocking status").details[0].balance,
            Some(1500.0)
        );
        assert_eq!(
            tx.refund(
                "parent-blk",
                integration_commerce_codes::ONECLICK_MALL_CHILD1,
                "child-blk",
                500.0,
            )
            .expect("blocking refund")
            .buy_order
            .as_deref(),
            Some("child-blk")
        );
        assert_eq!(
            tx.capture(
                integration_commerce_codes::ONECLICK_MALL_DEFERRED_CHILD1,
                "child-blk",
                "1213",
                1500.0,
            )
            .expect("blocking capture")
            .captured_amount,
            1500.0
        );
        assert!(ins.delete("tbk-u-blk", "u-blk").expect("blocking delete"));

        // Blocking error, timeout, and zero-HTTP local validation
        let del_err = ins
            .delete("tbk-err", "u-err")
            .expect_err("blocking delete 422");
        assert_eq!(del_err.http_status(), Some(422));
        assert_eq!(del_err.kind, WebpayErrorKind::InscriptionDelete);

        let slow_tx = blocking::OneclickMallTransaction::new(mock_options(&uri, Some(50)));
        let timeout_err = slow_tx.status("bo-slow-blk").expect_err("blocking timeout");
        assert!(timeout_err.is_transport());

        let guard_bin = blocking::OneclickMallBinInfo::new(mock_options(&unused_uri, None));
        assert!(guard_bin
            .query_bin("bad ")
            .expect_err("blocking query_bin validation")
            .is_validation());
    })
    .await
    .expect("blocking worker panicked");
}
