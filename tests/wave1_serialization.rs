use serde_json::json;
use transbank_rust_sdk::patpass::requests::PatpassComercioInscriptionStartRequest;
use transbank_rust_sdk::patpass::responses::PatpassComercioTransactionStatusResponse;
use transbank_rust_sdk::webpay::exception::{WebpayError, WebpayErrorKind};
use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails as OneclickMallDetails;
use transbank_rust_sdk::webpay::oneclick::requests::{
    InscriptionStartRequest, TransactionAuthorizeRequest,
};
use transbank_rust_sdk::webpay::oneclick::responses::{
    OneclickMallInscriptionFinishResponse, OneclickMallTransactionAuthorizeResponse,
};
use transbank_rust_sdk::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
use transbank_rust_sdk::webpay::transaccioncompleta::requests::{
    MallFullTransactionCreateRequest, TransactionCreateRequest as FullTransactionCreateRequest,
};
use transbank_rust_sdk::webpay::webpayplus::requests::MallTransactionCreateRequest;
use transbank_rust_sdk::webpay::webpayplus::responses::{
    WebpayPlusMallTransactionStatusResponse, WebpayPlusTransactionStatusResponse,
};
use transbank_rust_sdk::{
    IntegrationType, MallTransactionCreateDetails, PatpassOptions, WebpayOptions,
};

#[test]
fn patpass_inscription_request_uses_exact_camel_case_keys_and_skips_none() {
    let req = PatpassComercioInscriptionStartRequest {
        url: "https://commerce.cl/return".into(),
        nombre: Some("Juan".into()),
        p_apellido: Some("Perez".into()),
        service_id: "svc-1".into(),
        final_url: "https://commerce.cl/final".into(),
        commerce_code: "28299257".into(),
        monto_maximo: Some(50_000.0),
        ..Default::default()
    };

    let val = serde_json::to_value(&req).expect("patpass request must serialize");
    assert_eq!(
        val,
        json!({
            "url": "https://commerce.cl/return",
            "nombre": "Juan",
            "pApellido": "Perez",
            "serviceId": "svc-1",
            "finalUrl": "https://commerce.cl/final",
            "commerceCode": "28299257",
            "montoMaximo": 50_000.0
        })
    );

    let status: PatpassComercioTransactionStatusResponse =
        serde_json::from_str(r#"{"authorized":true,"voucherUrl":"https://tbk.cl/v/1"}"#)
            .expect("patpass status must deserialize");
    assert!(status.authorized);
    assert_eq!(status.voucher_url.as_deref(), Some("https://tbk.cl/v/1"));
}

#[test]
fn webpay_plus_requests_and_responses_match_gson_snake_case() {
    let details = MallTransactionCreateDetails::build_with(1500.0, "597055555536", "child-1");
    let req = MallTransactionCreateRequest {
        buy_order: "mall-1".into(),
        session_id: "sess-1".into(),
        return_url: "https://commerce.cl/ok".into(),
        details: details.details().to_vec(),
    };
    let val = serde_json::to_value(&req).expect("mall request must serialize");
    assert_eq!(
        val,
        json!({
            "buy_order": "mall-1",
            "session_id": "sess-1",
            "return_url": "https://commerce.cl/ok",
            "details": [{
                "amount": 1500.0,
                "commerce_code": "597055555536",
                "buy_order": "child-1"
            }]
        })
    );

    let status: WebpayPlusTransactionStatusResponse = serde_json::from_str(
        r#"{
            "vci":"TSY",
            "amount":1000,
            "status":"AUTHORIZED",
            "buy_order":"bo-1",
            "session_id":"s-1",
            "card_detail":{"card_number":"6623"},
            "accounting_date":"0520",
            "transaction_date":"2026-11-29T20:00:00.000Z",
            "authorization_code":"1213",
            "payment_type_code":"VN",
            "response_code":0,
            "installments_amount":0,
            "installments_number":0,
            "balance":0
        }"#,
    )
    .expect("status must deserialize");
    assert_eq!(status.vci.as_deref(), Some("TSY"));
    assert_eq!(
        status
            .card_detail
            .as_ref()
            .and_then(|c| c.card_number.as_deref()),
        Some("6623")
    );

    let mall_status: WebpayPlusMallTransactionStatusResponse = serde_json::from_str(
        r#"{"buy_order":"m-1","details":[{"amount":500,"commerce_code":"597055555536","buy_order":"c-1","prepaid_balance":100.0}]}"#,
    )
    .expect("mall status must deserialize");
    assert_eq!(mall_status.details.len(), 1);
    assert_eq!(mall_status.details[0].prepaid_balance, Some(100.0));
}

#[test]
fn oneclick_requests_responses_and_details_match_gson() {
    let start = InscriptionStartRequest {
        username: "user1".into(),
        email: "u@example.com".into(),
        response_url: "https://commerce.cl/finish".into(),
    };
    assert_eq!(
        serde_json::to_value(&start).expect("start must serialize"),
        json!({
            "username": "user1",
            "email": "u@example.com",
            "response_url": "https://commerce.cl/finish"
        })
    );

    let mut details = OneclickMallDetails::build_with(1000.0, "597055555542", "ord-1", 3).add(
        2000.0,
        "597055555543",
        "ord-2",
        1,
    );
    assert!(details.remove(1000.0, "597055555542", "ord-1", 3));
    let auth_req = TransactionAuthorizeRequest {
        username: "user1".into(),
        tbk_user: "tbk-u".into(),
        buy_order: "parent-1".into(),
        details: details.details().to_vec(),
    };
    assert_eq!(auth_req.details.len(), 1);

    let finish: OneclickMallInscriptionFinishResponse = serde_json::from_str(
        r#"{"response_code":0,"tbk_user":"u-1","authorization_code":"1234","card_type":"Visa","card_number":"XXXX1234"}"#,
    )
    .expect("finish must deserialize");
    assert_eq!(finish.tbk_user.as_deref(), Some("u-1"));

    let auth_resp: OneclickMallTransactionAuthorizeResponse = serde_json::from_str(
        r#"{"buy_order":"parent-1","details":[{"amount":2000,"status":"AUTHORIZED","installments_number":1,"response_code":0}]}"#,
    )
    .expect("authorize response must deserialize");
    assert_eq!(auth_resp.details[0].installments_number, 1);
}

#[test]
fn transaccion_completa_and_options_and_exceptions_work() {
    let mut commits = MallTransactionCommitDetails::build_with(
        "597055555574",
        "child-1",
        Some(42),
        Some(2),
        true,
    );
    assert_eq!(commits.details().len(), 1);
    assert!(commits.remove("597055555574", "child-1", Some(42), Some(2), true));
    assert!(commits.details().is_empty());

    let mall_create = MallFullTransactionCreateRequest {
        buy_order: "full-1".into(),
        session_id: "sess-1".into(),
        card_number: "4000000000000000".into(),
        card_expiration_date: "12/28".into(),
        details: MallTransactionCreateDetails::build_with(1000.0, "597055555574", "c-1")
            .details()
            .to_vec(),
        cvv: None,
    };
    let serialized = serde_json::to_value(&mall_create).expect("mall full create must serialize");
    assert!(serialized.get("cvv").is_none());

    let full_create = FullTransactionCreateRequest {
        buy_order: "bo".into(),
        session_id: "sid".into(),
        amount: 990.0,
        card_number: "4000000000000000".into(),
        cvv: Some(123),
        card_expiration_date: "12/28".into(),
    };
    assert_eq!(full_create.cvv, Some(123));

    let full_no_cvv = FullTransactionCreateRequest {
        cvv: None,
        ..full_create
    };
    let no_cvv_json =
        serde_json::to_value(&full_no_cvv).expect("full create sin cvv must serialize");
    assert!(no_cvv_json.get("cvv").is_none());

    let no_inst_commits =
        MallTransactionCommitDetails::build_without_installments("597055555574", "child-2");
    let no_inst_json =
        serde_json::to_value(&no_inst_commits.details()[0]).expect("commit detail must serialize");
    assert!(no_inst_json.get("grace_period").is_none());
    assert!(no_inst_json.get("id_query_installments").is_none());
    assert!(no_inst_json.get("deferred_period_index").is_none());

    let wp = WebpayOptions::new("597055555532", "key", IntegrationType::Test);
    let pp = PatpassOptions::with_timeout("28299257", "key", IntegrationType::Live, 5000);
    assert_eq!(wp.as_options().timeout_ms, 600_000);
    assert_eq!(pp.as_options().timeout_ms, 5000);

    let err = WebpayError::http_api(422, "Invalid token");
    assert_eq!(err.kind, WebpayErrorKind::HttpApi);
    assert_eq!(err.code(), 422);
    assert_eq!(err.to_string(), "Invalid token | code : 422");
}
