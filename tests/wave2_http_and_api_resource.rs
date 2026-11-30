use std::collections::BTreeMap;
use transbank_rust_sdk::util::api_resource::{
    build_headers, build_patpass_headers, execute, execute_no_content, execute_to_list,
};
use transbank_rust_sdk::util::http::redact_headers;
use transbank_rust_sdk::webpay::transaccioncompleta::responses::{
    DeferredPeriod, FullTransactionInstallmentResponse, FullTransactionStatusResponse,
    MallFullTransactionInstallmentsDetails, MallFullTransactionInstallmentsResponse,
    MallFullTransactionStatusResponse,
};
use transbank_rust_sdk::webpay::webpayplus::requests::TransactionCreateRequest;
use transbank_rust_sdk::webpay::webpayplus::responses::WebpayPlusTransactionCreateResponse;
use transbank_rust_sdk::{
    HttpClient, IntegrationType, PatpassOptions, RequestMethod, WebpayErrorKind, WebpayOptions,
};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn header_builders_and_redaction_match_java() {
    assert!(build_headers(None).is_empty());
    assert!(build_patpass_headers(None).is_empty());

    let wp = WebpayOptions::new("597012345678", "secret-key", IntegrationType::Test);
    let mut headers = build_headers(Some(wp.as_options()));
    assert_eq!(
        headers.get("Tbk-Api-Key-Id").map(String::as_str),
        Some("597012345678")
    );
    assert_eq!(
        headers.get("Tbk-Api-Key-Secret").map(String::as_str),
        Some("secret-key")
    );

    let redacted = redact_headers(&headers);
    assert_eq!(
        redacted.get("Tbk-Api-Key-Secret").map(String::as_str),
        Some("NOT DISPLAYED BY SECURITY REASON")
    );
    assert_eq!(
        redacted.get("Tbk-Api-Key-Id").map(String::as_str),
        Some("597012345678")
    );

    headers.insert("Authorization".into(), "patpass-secret".into());
    let redacted_patpass = redact_headers(&headers);
    assert_eq!(
        redacted_patpass.get("Authorization").map(String::as_str),
        Some("NOT DISPLAYED BY SECURITY REASON")
    );
}

#[tokio::test]
async fn execute_sends_webpay_headers_and_decodes_response() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/rswebpaytransaction/api/webpay/v1.2/transactions"))
        .and(header("Tbk-Api-Key-Id", "597012345678"))
        .and(header("Tbk-Api-Key-Secret", "webpay-api-key"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(202).set_body_json(serde_json::json!({
            "token": "tok-123",
            "url": "https://webpay3gint.transbank.cl/init"
        })))
        .mount(&server)
        .await;

    let options = WebpayOptions::new(
        "597012345678",
        "webpay-api-key",
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let req = TransactionCreateRequest {
        buy_order: "bo-1".into(),
        session_id: "sess-1".into(),
        amount: 1000.0,
        return_url: "https://commerce.cl/return".into(),
    };
    let client = HttpClient::new();
    let resp: WebpayPlusTransactionCreateResponse = execute(
        &client,
        "rswebpaytransaction/api/webpay/v1.2/transactions",
        RequestMethod::Post,
        Some(&req),
        &options,
    )
    .await
    .expect("execute should succeed");

    assert_eq!(resp.token.as_deref(), Some("tok-123"));
    assert_eq!(
        resp.url.as_deref(),
        Some("https://webpay3gint.transbank.cl/init")
    );
}

#[tokio::test]
async fn execute_to_list_and_patpass_headers_work_and_empty_returns_empty_vec() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/restpatpass/v1/services/list"))
        .and(header("Commercecode", "28299257"))
        .and(header("Authorization", "patpass-api-key"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!(["first", "second"])),
        )
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/restpatpass/v1/services/empty"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    let options = PatpassOptions::new("28299257", "patpass-api-key", IntegrationType::ServerMock)
        .with_base_url(server.uri());
    let client = HttpClient::new();

    let list: Vec<String> = execute_to_list(
        &client,
        "restpatpass/v1/services/list",
        RequestMethod::Post,
        Option::<&()>::None,
        &options,
    )
    .await
    .expect("list request should succeed");
    assert_eq!(list, vec!["first".to_string(), "second".to_string()]);

    let empty: Vec<String> = execute_to_list(
        &client,
        "restpatpass/v1/services/empty",
        RequestMethod::Get,
        Option::<&()>::None,
        &options,
    )
    .await
    .expect("204 list request should return empty vec");
    assert!(empty.is_empty());
}

#[tokio::test]
async fn http_error_and_api_error_message_handling_match_java() {
    let server = MockServer::start().await;

    Mock::given(method("DELETE"))
        .and(path("/rswebpaytransaction/api/oneclick/v1.2/inscriptions"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/err-422"))
        .respond_with(
            ResponseTemplate::new(422)
                .set_body_json(serde_json::json!({"error_message": "Invalid token"})),
        )
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/err-empty"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/err-200"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"error_message": "Business error"})),
        )
        .mount(&server)
        .await;

    let options = WebpayOptions::new("597055555532", "key", IntegrationType::ServerMock)
        .with_base_url(server.uri());
    let client = HttpClient::new();

    execute_no_content(
        &client,
        "rswebpaytransaction/api/oneclick/v1.2/inscriptions",
        RequestMethod::Delete,
        Some(&BTreeMap::from([("username", "u"), ("tbk_user", "t")])),
        &options,
    )
    .await
    .expect("204 DELETE should succeed");

    let err_422 =
        execute::<(), serde_json::Value>(&client, "err-422", RequestMethod::Get, None, &options)
            .await
            .expect_err("422 must fail");
    assert_eq!(err_422.kind, WebpayErrorKind::HttpApi);
    assert_eq!(err_422.code(), 422);
    assert_eq!(err_422.to_string(), "Invalid token | code : 422");

    let err_empty =
        execute::<(), serde_json::Value>(&client, "err-empty", RequestMethod::Get, None, &options)
            .await
            .expect_err("404 without body must fail");
    assert_eq!(err_empty.code(), 404);
    assert!(err_empty
        .to_string()
        .contains("Could not obtain a response message from Webpay API"));

    let err_200 =
        execute::<(), serde_json::Value>(&client, "err-200", RequestMethod::Get, None, &options)
            .await
            .expect_err("200 with error_message must fail");
    assert_eq!(err_200.code(), -1);
    assert!(err_200.to_string().contains("Business error"));
}

#[test]
fn transaccion_completa_responses_deserialize_and_containers_work() {
    let status: FullTransactionStatusResponse = serde_json::from_str(
        r#"{"vci":"TSY","amount":1000,"balance":"0","card_detail":{"card_number":"6623"}}"#,
    )
    .expect("full status should deserialize");
    assert_eq!(status.balance.as_deref(), Some("0"));

    let mall_status: MallFullTransactionStatusResponse = serde_json::from_str(
        r#"{"buy_order":"parent","details":[{"commerce_code":"597055555574","buy_order":"c-1","amount":500,"balance":500}]}"#,
    )
    .expect("mall full status should deserialize");
    assert_eq!(mall_status.details[0].balance, 500.0);

    let inst = FullTransactionInstallmentResponse {
        installments_amount: 333.3,
        id_query_installments: Some(99),
        deferred_periods: vec![DeferredPeriod {
            amount: 333.3,
            period: 3,
        }],
    };
    let mut inst_list = MallFullTransactionInstallmentsResponse::build_with(inst.clone());
    assert_eq!(inst_list.response_list().len(), 1);
    assert!(inst_list.remove(&inst));
    assert!(inst_list.response_list().is_empty());

    let mut inst_details =
        MallFullTransactionInstallmentsDetails::build_with("597055555574", "c-1", 3);
    assert_eq!(inst_details.details().len(), 1);
    assert!(inst_details.remove("597055555574", "c-1", 3));
    assert!(inst_details.details().is_empty());
}
