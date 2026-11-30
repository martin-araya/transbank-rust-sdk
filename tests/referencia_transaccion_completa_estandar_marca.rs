use serde_json::json;
use std::time::Duration;
use transbank_rust_sdk::webpay::transaccioncompleta::estandar_marca::model::{
    eci, identify_initiated_trx, installment_type, pmnt_ind, post_entry_mod, recur_pmnt,
    trans_status, EstandarMarcaCommitDetails, EstandarMarcaCreateDetail,
    EstandarMarcaCreateDetails, ThreeDsAuthData,
};
use transbank_rust_sdk::webpay::transaccioncompleta::estandar_marca::requests::AccountVerifyRequest;
use transbank_rust_sdk::webpay::transaccioncompleta::estandar_marca::responses::{
    AccountVerifyResponse, EstandarMarcaInstallmentResponse, EstandarMarcaRefundResponse,
    EstandarMarcaStatusResponse,
};
use transbank_rust_sdk::{
    api_constants, get_webpay_integration_url, integration_api_keys, integration_commerce_codes,
    FullTransactionEstandarMarca, HttpClient, IntegrationType, WebpayErrorKind, WebpayOptions,
};
use wiremock::matchers::{any, body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const V1_4_TOKEN: &str = "01abef737be706c9f224b8d8af3012c73d1d81793982f9e99b4a8a7dfbb84b10";

#[tokio::test]
async fn referencia_estandar_marca_builders_options_and_mock_validation() {
    let tx_int = FullTransactionEstandarMarca::build_for_integration(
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

    let tx_prod = FullTransactionEstandarMarca::build_for_production("597000000010", "prod-key");
    assert_eq!(
        tx_prod.options().as_options().integration_type,
        IntegrationType::Live
    );
    assert_eq!(
        get_webpay_integration_url(tx_prod.options().as_options().integration_type),
        "https://webpay3g.transbank.cl"
    );

    // Mock without base_url rejects locally preserving exact WebpayErrorKind on all 6 endpoints
    let opts = WebpayOptions::new("597055555530", "key", IntegrationType::Mock);
    let client = FullTransactionEstandarMarca::with_client(opts, HttpClient::new());
    let create_details = EstandarMarcaCreateDetails::build_with(EstandarMarcaCreateDetail::new(
        1000.0,
        "597038367138",
        "c-1",
        post_entry_mod::VISA_SINGLE_OR_FIRST_CIT,
    ));
    let commit_details = EstandarMarcaCommitDetails::build_with("597038367138", "c-1", None);
    let verify_req = AccountVerifyRequest::new("597038367138", "4455963807664298");

    for (err, expected_kind) in [
        (
            client
                .create(
                    "bo",
                    "sess",
                    "5486531100401153",
                    "28/04",
                    None,
                    &create_details,
                )
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCreate,
        ),
        (
            client
                .installments(V1_4_TOKEN, "597038367138", "c-1", 3)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionInstallment,
        ),
        (
            client
                .commit(V1_4_TOKEN, &commit_details)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionCommit,
        ),
        (
            client.status(V1_4_TOKEN).await.unwrap_err(),
            WebpayErrorKind::TransactionStatus,
        ),
        (
            client
                .refund(V1_4_TOKEN, "c-1", "597038367138", 500.0)
                .await
                .unwrap_err(),
            WebpayErrorKind::TransactionRefund,
        ),
        (
            client.account_verify(&verify_req).await.unwrap_err(),
            WebpayErrorKind::AccountVerify,
        ),
    ] {
        assert!(err.is_validation());
        assert_eq!(err.kind, expected_kind);
    }
}

#[tokio::test]
async fn referencia_estandar_marca_all_six_endpoints_async_and_validations() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_V1_4_ENDPOINT);

    // 1a. POST /v1.4/transactions (con 3DS, COF/MIT y card_number de 19 chars)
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
            "buy_order": "294932057",
            "session_id": "597026008018",
            "card_number": "5486531100401153XXX",
            "card_expiration_date": "28/04",
            "cvv": 123,
            "details": [{
                "amount": 4500.0,
                "commerce_code": "597038367138",
                "buy_order": "35998141",
                "post_entry_mod": "010",
                "pmnt_ind": "R",
                "recur_pmnt": "F",
                "tid": "TID-001",
                "eci": "02",
                "authentication_value": "kAkBBEkGVAAAAAH0FSJWdQAAAAA=",
                "message_version": "2.2.1",
                "trans_status": "Y",
                "ds_trans_id": "de8ad526-8835-47fc-b8b9-2e38ccdf022",
                "authentication_type": "C",
                "identify_initiated_trx": 1
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": V1_4_TOKEN
        })))
        .mount(&server)
        .await;

    // 1b. POST /v1.4/transactions (sin CVV ni 3DS, multi-tienda con 2 comercios hijos)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .and(body_json(json!({
            "buy_order": "sin-cvv-v14",
            "session_id": "597026008018",
            "card_number": "54865311004011531234",
            "card_expiration_date": "28/04",
            "details": [
                {
                    "amount": 1000.0,
                    "commerce_code": "597038367138",
                    "buy_order": "child-sin-cvv-1",
                    "post_entry_mod": "810",
                    "identify_initiated_trx": 0
                },
                {
                    "amount": 2500.0,
                    "commerce_code": "597038367139",
                    "buy_order": "child-mit-2",
                    "post_entry_mod": "100",
                    "pmnt_ind": "R",
                    "recur_pmnt": "V",
                    "tid": "TID-SUB-02",
                    "identify_initiated_trx": 4
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": V1_4_TOKEN
        })))
        .mount(&server)
        .await;

    // 2. POST /v1.4/transactions/{token}/installments
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{V1_4_TOKEN}/installments"
        )))
        .and(header(
            "Tbk-Api-Key-Id",
            integration_commerce_codes::TRANSACCION_COMPLETA,
        ))
        .and(body_json(json!({
            "buy_order": "35998141",
            "commerce_code": "597038367138",
            "installments_number": 10
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 3334,
            "id_query_installments": 11,
            "installment_type": "CC"
        })))
        .mount(&server)
        .await;

    // 3. PUT /v1.4/transactions/{token} (multi-tienda: uno con cuotas y otro sin id_query_installments)
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}")))
        .and(header("content-type", "application/json;charset=utf-8"))
        .and(body_json(json!({
            "details": [
                {
                    "commerce_code": "597038367138",
                    "buy_order": "35998141",
                    "id_query_installments": 11
                },
                {
                    "commerce_code": "597038367139",
                    "buy_order": "child-mit-2"
                }
            ]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 3500.0,
            "status": "AUTHORIZED",
            "buy_order": "123123123",
            "card_detail": { "card_number": "XX5486531100401153XX" },
            "accounting_date": "0124",
            "transaction_date": "2025-01-24T13:12:05Z",
            "details": [
                {
                    "amount": 1000.0,
                    "status": "AUTHORIZED",
                    "sli": "212",
                    "eci": "07",
                    "authentication_value": "xgQH1xtHAAAAAAAAAAAAAAAAAAAA",
                    "recurrence_id": "1480387228",
                    "tid": "TID-RET-1",
                    "buy_order": "35998141",
                    "session_id": "3213123123",
                    "authorization_code": "797953",
                    "payment_type_code": "VN",
                    "installment_type": "CC",
                    "glosa": "AUTORIZADO",
                    "response_code_reference": "00",
                    "installments_number": 10,
                    "authentication_mode": 0
                },
                {
                    "amount": 2500.0,
                    "status": "FAILED",
                    "sli": null,
                    "tid": "TID-SUB-02",
                    "buy_order": "child-mit-2",
                    "Glosa": "EMISOR INVALIDO- NO REINTENTE",
                    "response_code_reference": "15",
                    "installments_number": 0,
                    "prepaid_balance": 5000.0,
                    "authentication_mode": 2
                }
            ]
        })))
        .mount(&server)
        .await;

    // 4. GET /v1.4/transactions/{token} (usando typo documental "buyorder" en respuesta)
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}")))
        .and(header("Tbk-Api-Key-Secret", integration_api_keys::WEBPAY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buyorder": "123123123",
            "card_detail": { "card_number": "XX5486531100401153XX" },
            "accounting_date": "0124",
            "transaction_date": "2025-01-24T13:12:05Z",
            "details": [{
                "amount": 500.0,
                "status": "AUTHORIZED",
                "sli": null,
                "eci": "07",
                "authentication_value": "xgQH1xtHAAAAAAAAAAAAAAAAAAAA",
                "recurrence_id": "1480387228",
                "buy_order": "123123123",
                "session_id": "3213123123",
                "authorization_code": "797953",
                "payment_type_code": "VN",
                "installment_type": "CC",
                "glosa": "AUTORIZADO",
                "response_code_reference": "00",
                "installments_number": 0,
                "prepaid_balance": 1200.5,
                "authentication_mode": 1
            }]
        })))
        .mount(&server)
        .await;

    // 5a. POST /v1.4/transactions/{token}/refunds (NULLIFIED)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}/refunds")))
        .and(body_json(json!({
            "commerce_code": "597055555536",
            "buy_order": "ordenCompra12345678",
            "amount": 1000.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "balance": 1000,
            "glosa": "AUTORIZADO",
            "authorization_code": "123456",
            "authorization_date": "2019-03-20T20:18:20Z",
            "nullified_amount": 1100,
            "response_code_reference": "00"
        })))
        .mount(&server)
        .await;

    // 5b. POST /v1.4/transactions/{token}/refunds (REVERSED mínimo)
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}/refunds")))
        .and(body_json(json!({
            "commerce_code": "597055555536",
            "buy_order": "ordenReversa",
            "amount": 4500.0
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "REVERSED"
        })))
        .mount(&server)
        .await;

    // 6. POST /v1.4/account-verify (con expiration + cvv + 3DS y alias)
    Mock::given(method("POST"))
        .and(path(format!("{base}/account-verify")))
        .and(body_json(json!({
            "card_detail": {
                "card_number": "4455963807664298X",
                "card_expiration_date": "28/04",
                "cvv": "456"
            },
            "eci": "05",
            "authentication_value": "kAkBBEkGVAAAAAH0FSJWdQAAAAA=",
            "trans_status": "Y",
            "message_version": "2.2.0",
            "ds_trans_id": "de8ad526-8835-47fc-b8b9-2e38ccdf022",
            "commerce_code": "597038367138"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "cardnumber": "XXXXXXXXXXXX0000",
            "responsecode": "00",
            "Glosa": "Transaccion Aprobada",
            "fechahoraconsulta": "14/04/2025 15:30:01"
        })))
        .mount(&server)
        .await;

    let client = FullTransactionEstandarMarca::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(server.uri()),
    );

    let detail = EstandarMarcaCreateDetail::new(
        4500.0,
        "597038367138",
        "35998141",
        post_entry_mod::VISA_SINGLE_OR_FIRST_CIT,
    )
    .with_pmnt_ind(pmnt_ind::RECURRING)
    .with_mit_recurrence(recur_pmnt::FIXED, Some("TID-001".to_string()))
    .with_3ds(ThreeDsAuthData {
        eci: Some(eci::MASTERCARD_AUTHENTICATED.to_string()),
        authentication_value: Some("kAkBBEkGVAAAAAH0FSJWdQAAAAA=".to_string()),
        message_version: Some("2.2.1".to_string()),
        trans_status: Some(trans_status::AUTHENTICATED.to_string()),
        ds_trans_id: Some("de8ad526-8835-47fc-b8b9-2e38ccdf022".to_string()),
        authentication_type: Some("C".to_string()),
    })
    .with_identify_initiated_trx(identify_initiated_trx::FIRST_CIT);

    let created = client
        .create(
            "294932057",
            "597026008018",
            "5486531100401153XXX",
            "28/04",
            Some(123),
            &EstandarMarcaCreateDetails::build_with(detail),
        )
        .await
        .expect("v1.4 create with 3DS must succeed");
    assert_eq!(created.token.as_deref(), Some(V1_4_TOKEN));

    // Multi-store create without CVV
    let child_1 = EstandarMarcaCreateDetail::new(
        1000.0,
        "597038367138",
        "child-sin-cvv-1",
        post_entry_mod::MASTERCARD_SINGLE_OR_FIRST_CIT,
    )
    .with_identify_initiated_trx(identify_initiated_trx::SINGLE_SALE);
    let child_2 = EstandarMarcaCreateDetail::new(
        2500.0,
        "597038367139",
        "child-mit-2",
        post_entry_mod::MASTERCARD_MIT,
    )
    .with_pmnt_ind(pmnt_ind::RECURRING)
    .with_mit_recurrence(recur_pmnt::VARIABLE, Some("TID-SUB-02".to_string()))
    .with_identify_initiated_trx(identify_initiated_trx::RECURRING_MIT);
    let created_multi = client
        .create(
            "sin-cvv-v14",
            "597026008018",
            "54865311004011531234",
            "28/04",
            None,
            &EstandarMarcaCreateDetails::build_with(child_1).add(child_2),
        )
        .await
        .expect("v1.4 multi-store create without cvv must succeed");
    assert_eq!(created_multi.token.as_deref(), Some(V1_4_TOKEN));

    let inst = client
        .installments(V1_4_TOKEN, "597038367138", "35998141", 10)
        .await
        .expect("v1.4 installments must succeed");
    assert_eq!(inst.id_query_installments, Some(11));
    assert_eq!(
        inst.installment_type.as_deref(),
        Some(installment_type::COMMERCE)
    );

    let committed = client
        .commit(
            V1_4_TOKEN,
            &EstandarMarcaCommitDetails::build_with("597038367138", "35998141", Some(11)).add(
                "597038367139",
                "child-mit-2",
                None,
            ),
        )
        .await
        .expect("v1.4 multi-store commit must succeed");
    assert_eq!(committed.amount, 3500.0);
    assert_eq!(committed.details.len(), 2);
    assert_eq!(committed.details[0].status.as_deref(), Some("AUTHORIZED"));
    assert_eq!(committed.details[0].sli.as_deref(), Some("212"));
    assert_eq!(committed.details[0].tid.as_deref(), Some("TID-RET-1"));
    assert_eq!(committed.details[1].status.as_deref(), Some("FAILED"));
    assert_eq!(
        committed.details[1].glosa.as_deref(),
        Some("EMISOR INVALIDO- NO REINTENTE")
    );
    assert_eq!(
        committed.details[1].response_code_reference.as_deref(),
        Some("15")
    );
    assert_eq!(committed.details[1].prepaid_balance, Some(5000.0));
    assert_eq!(committed.details[1].authentication_mode, 2);

    let status = client
        .status(V1_4_TOKEN)
        .await
        .expect("v1.4 status must succeed");
    assert_eq!(status.buy_order.as_deref(), Some("123123123"));
    assert_eq!(status.details[0].prepaid_balance, Some(1200.5));
    assert_eq!(status.details[0].authentication_mode, 1);

    let nullify = client
        .refund(V1_4_TOKEN, "ordenCompra12345678", "597055555536", 1000.0)
        .await
        .expect("v1.4 nullify must succeed");
    assert_eq!(nullify.refund_type.as_deref(), Some("NULLIFIED"));
    assert_eq!(nullify.glosa.as_deref(), Some("AUTORIZADO"));
    assert_eq!(nullify.response_code_reference.as_deref(), Some("00"));

    let reverse = client
        .refund(V1_4_TOKEN, "ordenReversa", "597055555536", 4500.0)
        .await
        .expect("v1.4 reverse must succeed");
    assert_eq!(reverse.refund_type.as_deref(), Some("REVERSED"));
    assert_eq!(reverse.nullified_amount, 0.0);

    let verify_req = AccountVerifyRequest::new("597038367138", "4455963807664298X")
        .with_expiration_date("28/04")
        .with_cvv("456")
        .with_3ds(ThreeDsAuthData {
            eci: Some("05".to_string()),
            authentication_value: Some("kAkBBEkGVAAAAAH0FSJWdQAAAAA=".to_string()),
            message_version: Some("2.2.0".to_string()),
            trans_status: Some("Y".to_string()),
            ds_trans_id: Some("de8ad526-8835-47fc-b8b9-2e38ccdf022".to_string()),
            authentication_type: None,
        });
    let verified = client
        .account_verify(&verify_req)
        .await
        .expect("v1.4 account_verify must succeed");
    assert_eq!(verified.card_number.as_deref(), Some("XXXXXXXXXXXX0000"));
    assert_eq!(verified.response_code.as_deref(), Some("00"));
    assert_eq!(verified.glosa.as_deref(), Some("Transaccion Aprobada"));
    assert_eq!(
        verified.fecha_hora_consulta.as_deref(),
        Some("14/04/2025 15:30:01")
    );

    // Zero-HTTP validation guard across all 6 endpoints
    let unused = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&unused)
        .await;
    let guard = FullTransactionEstandarMarca::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(unused.uri()),
    );

    assert!(guard
        .create(
            "294932057",
            "597026008018",
            "123456789012345678901",
            "28/04",
            None,
            &EstandarMarcaCreateDetails::build_with(EstandarMarcaCreateDetail::new(
                1000.0,
                "597038367138",
                "c-1",
                "010",
            )),
        )
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .installments(V1_4_TOKEN, "1234567890123", "c-1", 3)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .commit(V1_4_TOKEN, &EstandarMarcaCommitDetails::build())
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .status(&"t".repeat(65))
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .refund(V1_4_TOKEN, &"b".repeat(27), "597038367138", 100.0)
        .await
        .unwrap_err()
        .is_validation());
    assert!(guard
        .account_verify(&AccountVerifyRequest::new("597038367138", "4455").with_cvv("12345"))
        .await
        .unwrap_err()
        .is_validation());
}

#[test]
fn referencia_estandar_marca_aliases_and_null_safety() {
    let inst: EstandarMarcaInstallmentResponse = serde_json::from_str(
        r#"{"installments_amount":null,"id_query_installments":null,"installment_type":null}"#,
    )
    .expect("null installments");
    assert_eq!(inst.installments_amount, 0.0);
    assert_eq!(inst.id_query_installments, None);

    let status: EstandarMarcaStatusResponse = serde_json::from_str(
        r#"{
            "amount": null,
            "buy_order": "bo-snake",
            "details": null
        }"#,
    )
    .expect("null status & details");
    assert_eq!(status.amount, 0.0);
    assert_eq!(status.buy_order.as_deref(), Some("bo-snake"));
    assert!(status.details.is_empty());

    let detail_nulls: EstandarMarcaStatusResponse = serde_json::from_str(
        r#"{
            "buyorder": "bo-alias",
            "details": [{
                "amount": null,
                "installments_number": null,
                "authentication_mode": null,
                "Glosa": "GLOSA PASCAL"
            }]
        }"#,
    )
    .expect("detail nulls & aliases");
    assert_eq!(detail_nulls.buy_order.as_deref(), Some("bo-alias"));
    assert_eq!(detail_nulls.details[0].amount, 0.0);
    assert_eq!(detail_nulls.details[0].installments_number, 0);
    assert_eq!(detail_nulls.details[0].authentication_mode, 0);
    assert_eq!(
        detail_nulls.details[0].glosa.as_deref(),
        Some("GLOSA PASCAL")
    );

    let refund: EstandarMarcaRefundResponse = serde_json::from_str(
        r#"{"type":"NULLIFIED","balance":null,"nullified_amount":null,"Glosa":"OK"}"#,
    )
    .expect("refund nulls");
    assert_eq!(refund.balance, 0.0);
    assert_eq!(refund.nullified_amount, 0.0);
    assert_eq!(refund.glosa.as_deref(), Some("OK"));

    let verify_snake: AccountVerifyResponse = serde_json::from_str(
        r#"{"card_number":"4455****","response_code":"00","glosa":"OK","fecha_hora_consulta":"2025-04-14"}"#,
    )
    .expect("account verify snake_case");
    assert_eq!(verify_snake.card_number.as_deref(), Some("4455****"));
    assert_eq!(verify_snake.response_code.as_deref(), Some("00"));
    assert_eq!(verify_snake.glosa.as_deref(), Some("OK"));
    assert_eq!(
        verify_snake.fecha_hora_consulta.as_deref(),
        Some("2025-04-14")
    );
}

#[tokio::test]
async fn referencia_estandar_marca_error_matrix_and_timeouts() {
    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_V1_4_ENDPOINT);

    for code in [
        400u16, 401, 403, 404, 405, 406, 409, 415, 422, 429, 500, 502, 503,
    ] {
        Mock::given(method("GET"))
            .and(path(format!("{base}/transactions/tok_{code}")))
            .respond_with(
                ResponseTemplate::new(code)
                    .set_body_json(json!({ "error_message": format!("v14_err_{code}") })),
            )
            .mount(&server)
            .await;
    }

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .respond_with(
            ResponseTemplate::new(422)
                .set_body_json(json!({ "error_message": "post_entry_mod is required" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/tok_inst_biz/installments"
        )))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "error_message": "Installments disabled" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/tok_commit_empty")))
        .respond_with(ResponseTemplate::new(200).set_body_string(""))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/tok_ref_bad/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_string("{truncated"))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/account-verify")))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "mensaje": "commerce mall does not have the contracted product"
        })))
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

    let client = FullTransactionEstandarMarca::new(
        WebpayOptions::new(
            integration_commerce_codes::TRANSACCION_COMPLETA,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
        )
        .with_base_url(server.uri()),
    );

    for code in [
        400u16, 401, 403, 404, 405, 406, 409, 415, 422, 429, 500, 502, 503,
    ] {
        let err = client
            .status(&format!("tok_{code}"))
            .await
            .expect_err("status error must fail");
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);
        assert_eq!(err.http_status(), Some(code));
        assert_eq!(err.message(), format!("v14_err_{code}"));
    }

    let err_create = client
        .create(
            "294932057",
            "597026008018",
            "5486531100401153XXX",
            "28/04",
            Some(123),
            &EstandarMarcaCreateDetails::build_with(EstandarMarcaCreateDetail::new(
                1000.0,
                "597038367138",
                "35998141",
                "010",
            )),
        )
        .await
        .expect_err("422 create");
    assert_eq!(err_create.kind, WebpayErrorKind::TransactionCreate);
    assert_eq!(err_create.http_status(), Some(422));

    let err_inst = client
        .installments("tok_inst_biz", "597038367138", "bo", 3)
        .await
        .expect_err("200 business error");
    assert_eq!(err_inst.kind, WebpayErrorKind::TransactionInstallment);
    assert_eq!(err_inst.code(), -1);
    assert_eq!(err_inst.message(), "Installments disabled");

    let err_commit = client
        .commit(
            "tok_commit_empty",
            &EstandarMarcaCommitDetails::build_with("597038367138", "bo", None),
        )
        .await
        .expect_err("empty commit body");
    assert_eq!(err_commit.kind, WebpayErrorKind::TransactionCommit);

    let err_refund = client
        .refund("tok_ref_bad", "bo", "597038367138", 100.0)
        .await
        .expect_err("bad json refund");
    assert_eq!(err_refund.kind, WebpayErrorKind::TransactionRefund);

    let err_verify = client
        .account_verify(&AccountVerifyRequest::new(
            "597038367138",
            "4455963807664298X",
        ))
        .await
        .expect_err("422 mensaje must fail");
    assert_eq!(err_verify.kind, WebpayErrorKind::AccountVerify);
    assert_eq!(err_verify.code(), 422);
    assert!(err_verify
        .to_string()
        .contains("commerce mall does not have the contracted product"));

    let slow_client = FullTransactionEstandarMarca::new(
        WebpayOptions::with_timeout(
            integration_commerce_codes::TRANSACCION_COMPLETA,
            integration_api_keys::WEBPAY,
            IntegrationType::ServerMock,
            50,
        )
        .with_base_url(server.uri()),
    );
    let err_timeout = slow_client
        .status("tok_slow")
        .await
        .expect_err("timeout must fail");
    assert!(err_timeout.is_transport());
    assert_eq!(err_timeout.kind, WebpayErrorKind::TransactionStatus);
}

#[cfg(feature = "blocking")]
#[tokio::test]
async fn referencia_estandar_marca_blocking_all_six_endpoints() {
    use transbank_rust_sdk::blocking;

    let server = MockServer::start().await;
    let base = format!("/{}", api_constants::WEBPAY_V1_4_ENDPOINT);

    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "token": V1_4_TOKEN })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!(
            "{base}/transactions/{V1_4_TOKEN}/installments"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "installments_amount": 1500,
            "id_query_installments": 21,
            "installment_type": "CE"
        })))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "parent-blk",
            "details": [{ "amount": 3000, "status": "AUTHORIZED", "glosa": "APROBADA" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "buy_order": "parent-blk",
            "details": [{ "amount": 3000, "status": "AUTHORIZED" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/transactions/{V1_4_TOKEN}/refunds")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "NULLIFIED",
            "Glosa": "ANULACION OK",
            "nullified_amount": 3000,
            "balance": 0,
            "response_code_reference": "00"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/account-verify")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "card_number": "XXXXXXXXXXXX0000",
            "response_code": "00",
            "glosa": "Transaccion Aprobada",
            "fecha_hora_consulta": "2025-04-14T15:30:01Z"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/transactions/tok_err")))
        .respond_with(
            ResponseTemplate::new(422).set_body_json(json!({ "error_message": "Not found" })),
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
            blocking::FullTransactionEstandarMarca::build_for_integration("597055555530", "k")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Test
        );
        assert_eq!(
            blocking::FullTransactionEstandarMarca::build_for_production("597055555530", "k")
                .options()
                .as_options()
                .integration_type,
            IntegrationType::Live
        );

        let client = blocking::FullTransactionEstandarMarca::new(
            WebpayOptions::new(
                integration_commerce_codes::TRANSACCION_COMPLETA,
                integration_api_keys::WEBPAY,
                IntegrationType::ServerMock,
            )
            .with_base_url(&uri),
        );

        let created = client
            .create(
                "parent-blk",
                "sess-blk",
                "5486531100401153XXX",
                "28/04",
                None,
                &EstandarMarcaCreateDetails::build_with(EstandarMarcaCreateDetail::new(
                    3000.0,
                    "597038367138",
                    "child-blk",
                    post_entry_mod::VISA_SINGLE_OR_FIRST_CIT,
                )),
            )
            .expect("blocking v1.4 create");
        assert_eq!(created.token.as_deref(), Some(V1_4_TOKEN));

        let inst = client
            .installments(V1_4_TOKEN, "597038367138", "child-blk", 2)
            .expect("blocking v1.4 installments");
        assert_eq!(inst.installment_type.as_deref(), Some("CE"));

        let committed = client
            .commit(
                V1_4_TOKEN,
                &EstandarMarcaCommitDetails::build_with("597038367138", "child-blk", Some(21)),
            )
            .expect("blocking v1.4 commit");
        assert_eq!(committed.details[0].glosa.as_deref(), Some("APROBADA"));

        let status = client.status(V1_4_TOKEN).expect("blocking v1.4 status");
        assert_eq!(status.buy_order.as_deref(), Some("parent-blk"));

        let refund = client
            .refund(V1_4_TOKEN, "child-blk", "597038367138", 3000.0)
            .expect("blocking v1.4 refund");
        assert_eq!(refund.glosa.as_deref(), Some("ANULACION OK"));

        let verify = client
            .account_verify(
                &AccountVerifyRequest::new("597038367138", "4455963807664298X")
                    .with_expiration_date("28/04")
                    .with_cvv("123"),
            )
            .expect("blocking v1.4 account_verify");
        assert_eq!(verify.response_code.as_deref(), Some("00"));

        let err = client.status("tok_err").expect_err("blocking 422");
        assert_eq!(err.http_status(), Some(422));
        assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);

        let slow_client = blocking::FullTransactionEstandarMarca::new(
            WebpayOptions::with_timeout("597055555530", "k", IntegrationType::ServerMock, 50)
                .with_base_url(&uri),
        );
        assert!(slow_client
            .status("tok_slow")
            .expect_err("blocking timeout")
            .is_transport());

        let guard = blocking::FullTransactionEstandarMarca::new(
            WebpayOptions::new("597055555530", "k", IntegrationType::ServerMock)
                .with_base_url(unused_uri),
        );
        assert!(guard
            .installments(V1_4_TOKEN, "1234567890123", "bo", 2)
            .expect_err("blocking validation")
            .is_validation());
    })
    .await
    .expect("blocking worker panicked");
}
