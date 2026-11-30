use std::collections::BTreeMap;
use std::time::Duration;
use transbank_rust_sdk::patpass::requests::PatpassTransactionCreateRequest;
use transbank_rust_sdk::patpass::responses::PatpassTransactionCreateDetails;
use transbank_rust_sdk::patpass::PatpassStartInput;
use transbank_rust_sdk::util::http::ContentType;
use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails as OneclickMallDetails;
use transbank_rust_sdk::{
    api_constants, FullTransaction, HttpClient, IntegrationType, MallFullTransaction,
    MallTransactionCreateDetails, OneclickMallBinInfo, OneclickMallInscription,
    OneclickMallTransaction, PatpassInscription, RequestMethod, WebpayErrorKind, WebpayOptions,
    WebpayPlusMallTransaction, WebpayPlusTransaction,
};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn patpass_request_and_detail_helpers_work() {
    let mut req = PatpassTransactionCreateRequest {
        buy_order: "bo-1".into(),
        session_id: "sess-1".into(),
        amount: 2500.0,
        return_url: "https://commerce.cl/ret".into(),
        wpm_detail: None,
    };
    req.set_details(
        "svc-1",
        "1-9",
        "Ana",
        "Perez",
        "Soto",
        "a@b.cl",
        "912345678",
        "1226",
        "c@d.cl",
        false,
    );
    assert_eq!(
        req.wpm_detail.as_ref().map(|d| d.service_id.as_str()),
        Some("svc-1")
    );

    let mut details = PatpassTransactionCreateDetails::build_with(
        "svc-1",
        "1-9",
        "Ana",
        "Perez",
        "Soto",
        "a@b.cl",
        "912345678",
        "1226",
        "c@d.cl",
        false,
    );
    assert_eq!(details.details().len(), 1);
    assert!(details.remove("svc-1", "1-9"));
    assert!(details.details().is_empty());
}

#[tokio::test]
async fn validation_boundaries_and_mock_env_reject_invalid_inputs() {
    let opts = WebpayOptions::new("597055555532", "key", IntegrationType::Mock);
    let wp = WebpayPlusTransaction::new(opts.clone());

    // IntegrationType::Mock without base_url must fail explicitly before HTTP.
    let mock_err = wp
        .create("bo-1", "s-1", 100.0, "https://example.com")
        .await
        .expect_err("Mock without base_url must fail");
    assert!(mock_err.is_validation());
    assert_eq!(mock_err.kind, WebpayErrorKind::TransactionCreate);
    assert!(mock_err.message().contains("with_base_url"));

    // Max length checks
    let long_buy_order = "x".repeat(api_constants::BUY_ORDER_LENGTH + 1);
    let err = wp
        .create(&long_buy_order, "s-1", 100.0, "https://example.com")
        .await
        .expect_err("too-long buyOrder must fail");
    assert!(err.is_validation());
    assert!(err.message().contains("buyOrder"));

    let long_token = "t".repeat(api_constants::TOKEN_LENGTH + 1);
    assert!(wp
        .commit(&long_token)
        .await
        .expect_err("long token")
        .is_validation());
    assert!(wp
        .capture("tok", "bo-1", "1234567", 100.0)
        .await
        .expect_err("long auth code")
        .is_validation());

    let oneclick_ins = OneclickMallInscription::new(opts.clone());
    assert!(oneclick_ins
        .start(" user", "u@example.com", "https://example.com")
        .await
        .expect_err("leading space username")
        .is_validation());
    assert!(oneclick_ins
        .delete("tbk-1", "user ")
        .await
        .expect_err("trailing space username")
        .is_validation());

    let oneclick_tx = OneclickMallTransaction::new(opts.clone());
    assert!(oneclick_tx
        .authorize("u", "t", "bo", &OneclickMallDetails::build())
        .await
        .expect_err("empty oneclick details")
        .is_validation());

    let mall_full = MallFullTransaction::new(opts);
    assert!(mall_full
        .create(
            "bo",
            "s",
            "4000000000000000",
            "12/28",
            &MallTransactionCreateDetails::build(),
            None
        )
        .await
        .expect_err("empty mall full details")
        .is_validation());
}

#[tokio::test]
async fn http_get_query_non_json_errors_and_timeouts_are_handled() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/search"))
        .and(query_param("foo", "bar"))
        .respond_with(ResponseTemplate::new(200).set_body_string("ok-with-query"))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/search"))
        .and(query_param("existing", "1"))
        .and(query_param("extra", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_string("ok-existing-query"))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/bad-gateway"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>502</html>"))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/slow"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("{}")
                .set_delay(Duration::from_millis(250)),
        )
        .mount(&server)
        .await;

    let client = HttpClient::new();
    let headers = BTreeMap::new();

    let r1 = client
        .request_raw(
            &format!("{}/search", server.uri()),
            RequestMethod::Get,
            Some("foo=bar"),
            ContentType::Json,
            &headers,
            2_000,
        )
        .await
        .expect("GET with query should succeed");
    assert_eq!(r1.as_deref(), Some("ok-with-query"));

    let r2 = client
        .request_raw(
            &format!("{}/search?existing=1", server.uri()),
            RequestMethod::Get,
            Some("extra=2"),
            ContentType::Json,
            &headers,
            2_000,
        )
        .await
        .expect("GET with existing query should append &");
    assert_eq!(r2.as_deref(), Some("ok-existing-query"));

    let bad_gw = client
        .request_raw(
            &format!("{}/bad-gateway", server.uri()),
            RequestMethod::Get,
            None,
            ContentType::Json,
            &headers,
            2_000,
        )
        .await
        .expect_err("502 HTML should fail");
    assert!(bad_gw.is_http_api());
    assert_eq!(bad_gw.http_status(), Some(502));
    assert_eq!(bad_gw.message(), "Unspecified message by Webpay API");

    let timeout_err = client
        .request_raw(
            &format!("{}/slow", server.uri()),
            RequestMethod::Get,
            None,
            ContentType::Json,
            &headers,
            40,
        )
        .await
        .expect_err("slow endpoint should time out");
    assert!(timeout_err.is_transport());
}

#[tokio::test]
async fn all_webpay_error_kinds_preserve_operation_and_http_status() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(serde_json::json!({"error_message": "bad"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(serde_json::json!({"error_message": "bad"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(serde_json::json!({"error_message": "bad"})),
        )
        .mount(&server)
        .await;

    let opts = WebpayOptions::new("597055555532", "key", IntegrationType::ServerMock)
        .with_base_url(server.uri());
    let wp = WebpayPlusTransaction::new(opts.clone());
    assert_eq!(
        wp.create("bo", "s", 10.0, "https://a.cl")
            .await
            .unwrap_err()
            .kind,
        WebpayErrorKind::TransactionCreate
    );
    assert_eq!(
        wp.commit("tok").await.unwrap_err().kind,
        WebpayErrorKind::TransactionCommit
    );
    assert_eq!(
        wp.status("tok").await.unwrap_err().kind,
        WebpayErrorKind::TransactionStatus
    );
    assert_eq!(
        wp.refund("tok", 10.0).await.unwrap_err().kind,
        WebpayErrorKind::TransactionRefund
    );
    assert_eq!(
        wp.capture("tok", "bo", "1213", 10.0)
            .await
            .unwrap_err()
            .kind,
        WebpayErrorKind::TransactionCapture
    );

    let oc_ins = OneclickMallInscription::new(opts.clone());
    assert_eq!(
        oc_ins
            .start("u", "u@a.cl", "https://a.cl")
            .await
            .unwrap_err()
            .kind,
        WebpayErrorKind::InscriptionStart
    );
    assert_eq!(
        oc_ins.finish("tok").await.unwrap_err().kind,
        WebpayErrorKind::InscriptionFinish
    );

    let oc_tx = OneclickMallTransaction::new(opts.clone());
    let details = OneclickMallDetails::build_with(10.0, "597055555542", "bo", 1);
    assert_eq!(
        oc_tx
            .authorize("u", "t", "bo", &details)
            .await
            .unwrap_err()
            .kind,
        WebpayErrorKind::TransactionAuthorize
    );

    let oc_bin = OneclickMallBinInfo::new(opts.clone());
    assert_eq!(
        oc_bin.query_bin("t").await.unwrap_err().kind,
        WebpayErrorKind::QueryBin
    );

    let pp_opts =
        transbank_rust_sdk::PatpassOptions::new("28299257", "pp-key", IntegrationType::ServerMock)
            .with_base_url(server.uri());
    let pp = PatpassInscription::new(pp_opts);
    assert_eq!(
        pp.start(PatpassStartInput::new(
            "https://a.cl",
            "svc",
            "https://b.cl"
        ))
        .await
        .unwrap_err()
        .kind,
        WebpayErrorKind::InscriptionStart
    );

    let wp_mall = WebpayPlusMallTransaction::new(opts.clone());
    assert!(wp_mall
        .refund("tok", "bo", "597055555536", 10.0)
        .await
        .is_err());

    let full = FullTransaction::new(opts);
    assert_eq!(
        full.installments("tok", 3).await.unwrap_err().kind,
        WebpayErrorKind::TransactionInstallment
    );
}

#[cfg(feature = "blocking")]
#[tokio::test]
async fn blocking_clients_support_all_products() {
    use transbank_rust_sdk::blocking;
    use transbank_rust_sdk::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
    use transbank_rust_sdk::webpay::transaccioncompleta::responses::MallFullTransactionInstallmentsDetails;
    use transbank_rust_sdk::PatpassOptions;

    let server = MockServer::start().await;
    let wp_base = format!("/{}", api_constants::WEBPAY_ENDPOINT);
    let oc_base = format!("/{}", api_constants::ONECLICK_ENDPOINT);
    let pp_base = format!("/{}", api_constants::PATPASS_COMERCIO_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{wp_base}/transactions")))
        .respond_with(ResponseTemplate::new(202).set_body_json(serde_json::json!({
            "token": "tok-b",
            "url": "https://webpay3gint.transbank.cl/init"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{wp_base}/transactions/tok-b/installments")))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "installments_amount": 500.0,
            "id_query_installments": 9,
            "deferred_periods": []
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{wp_base}/transactions/tok-b")))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "buy_order": "bo-b",
            "amount": 1000.0,
            "details": []
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{oc_base}/bin_info")))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "bin_issuer": "BANK",
            "bin_payment_type": "CREDIT",
            "bin_brand": "VISA"
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("{oc_base}/inscriptions")))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{pp_base}/status")))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "authorized": true,
            "voucherUrl": "https://tbk.cl/v"
        })))
        .mount(&server)
        .await;

    let uri = server.uri();
    tokio::task::spawn_blocking(move || {
        let wp_opts = WebpayOptions::new("597055555532", "key", IntegrationType::ServerMock)
            .with_base_url(&uri);
        let pp_opts = PatpassOptions::new("28299257", "pp-key", IntegrationType::ServerMock)
            .with_base_url(&uri);

        let wp = blocking::WebpayPlusTransaction::new(wp_opts.clone());
        assert_eq!(
            wp.create("bo-b", "s-b", 1000.0, "https://a.cl")
                .expect("blocking wp create")
                .token
                .as_deref(),
            Some("tok-b")
        );
        assert_eq!(
            wp.commit("tok-b").expect("blocking wp commit").amount,
            1000.0
        );

        let wp_mall = blocking::WebpayPlusMallTransaction::new(wp_opts.clone());
        let mall_details = MallTransactionCreateDetails::build_with(1000.0, "597055555536", "c-1");
        assert_eq!(
            wp_mall
                .create("bo-m", "s-m", "https://a.cl", &mall_details)
                .expect("blocking mall create")
                .token
                .as_deref(),
            Some("tok-b")
        );

        let oc_ins = blocking::OneclickMallInscription::new(wp_opts.clone());
        assert!(oc_ins.delete("tbk-u", "user").expect("blocking oc delete"));

        let oc_bin = blocking::OneclickMallBinInfo::new(wp_opts.clone());
        assert_eq!(
            oc_bin
                .query_bin("tbk-u")
                .expect("blocking bin")
                .bin_brand
                .as_deref(),
            Some("VISA")
        );

        let full = blocking::FullTransaction::new(wp_opts.clone());
        assert_eq!(
            full.installments("tok-b", 2)
                .expect("blocking full installments")
                .id_query_installments,
            Some(9)
        );

        let mall_full = blocking::MallFullTransaction::new(wp_opts);
        let inst_d = MallFullTransactionInstallmentsDetails::build_with("597055555574", "c-1", 2);
        assert_eq!(
            mall_full
                .installments("tok-b", &inst_d)
                .expect("blocking mall full inst")
                .response_list()
                .len(),
            1
        );
        let commit_d =
            MallTransactionCommitDetails::build_with("597055555574", "c-1", None, None, false);
        assert_eq!(
            mall_full
                .commit("tok-b", &commit_d)
                .expect("blocking mall full commit")
                .buy_order
                .as_deref(),
            Some("bo-b")
        );

        let pp = blocking::PatpassInscription::new(pp_opts);
        assert!(
            pp.status("tok-b")
                .expect("blocking patpass status")
                .authorized
        );
        let _ = PatpassStartInput::new("https://a.cl", "svc", "https://b.cl");
    })
    .await
    .expect("blocking task panicked");
}
