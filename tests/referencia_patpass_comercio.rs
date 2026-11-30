use serde_json::json;
use transbank_rust_sdk::patpass::responses::PatpassComercioTransactionStatusResponse;
use transbank_rust_sdk::patpass::PATPASS_TOKEN_FIELD_NAME;
use transbank_rust_sdk::{
    api_constants, get_patpass_integration_url, integration_api_keys, integration_commerce_codes,
    patpass_error_message, IntegrationType, PatpassInscription, PatpassOptions, PatpassStartInput,
    WebpayErrorKind,
};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TEST_TOKEN: &str = "21383fe8ba4c4cdd9e18518daf4e9bcbaffd9e8e3ad4ec36f66ae2b4e80cc4b5";

#[test]
fn referencia_patpass_urls_error_catalog_and_redirect_forms() {
    assert_eq!(
        get_patpass_integration_url(IntegrationType::Live),
        "https://www.pagoautomaticocontarjetas.cl"
    );
    assert_eq!(
        get_patpass_integration_url(IntegrationType::Test),
        "https://pagoautomaticocontarjetasint.transbank.cl"
    );
    assert_eq!(integration_commerce_codes::PATPASS_COMERCIO, "28299257");
    assert_eq!(
        integration_api_keys::PATPASS_COMERCIO,
        "cxxXQgGD9vrVe4M41FIt"
    );
    assert_eq!(PATPASS_TOKEN_FIELD_NAME, "tokenComercio");

    for code in [
        -1, -101, -102, -103, -104, -105, -106, -107, -108, -109, -110, -111,
    ] {
        let msg = patpass_error_message(code).expect("documented patpass code must exist");
        assert!(!msg.is_empty());
    }
    assert_eq!(patpass_error_message(-106), Some("Rut inválido"));
    assert_eq!(patpass_error_message(-999), None);

    let bool_true: PatpassComercioTransactionStatusResponse =
        serde_json::from_str(r#"{"authorized":true,"voucherUrl":"https://tbk.cl/v"}"#)
            .expect("bool true");
    assert!(bool_true.authorized);

    let str_true: PatpassComercioTransactionStatusResponse =
        serde_json::from_str(r#"{"authorized":"true","voucherUrl":"https://tbk.cl/v"}"#)
            .expect("string true");
    assert!(str_true.authorized);

    let str_false: PatpassComercioTransactionStatusResponse =
        serde_json::from_str(r#"{"authorized":"false","voucherUrl":null}"#).expect("string false");
    assert!(!str_false.authorized);

    let null_auth: PatpassComercioTransactionStatusResponse =
        serde_json::from_str(r#"{"authorized":null,"voucherUrl":"https://tbk.cl/v?a=1&b=\"2\""}"#)
            .expect("null authorized");
    assert!(!null_auth.authorized);

    let voucher_form = null_auth
        .voucher_form(TEST_TOKEN)
        .expect("voucher form present");
    assert_eq!(voucher_form.token_field_name, "tokenComercio");
    assert_eq!(voucher_form.token, TEST_TOKEN);
    let html = voucher_form.to_html("Ver voucher");
    assert!(html.contains("name=\"tokenComercio\""));
    assert!(html.contains("a=1&amp;b=&quot;2&quot;"));
}

#[tokio::test]
async fn referencia_patpass_start_full_status_and_http_errors() {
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
            "url": "https://misitio.cl/finalizar_suscripcion",
            "nombre": "Diego",
            "pApellido": "Sanchez",
            "sApellido": "Valdovinos",
            "rut": "11111111-1",
            "serviceId": "323123",
            "finalUrl": "https://misitio.cl/voucher",
            "commerceCode": integration_commerce_codes::PATPASS_COMERCIO,
            "montoMaximo": 10000.0,
            "telefonoFijo": "57508624",
            "telefonoCelular": "57508624",
            "nombrePatPass": "Help - 8050014",
            "correoPersona": "persona@test.cl",
            "correoComercio": "comercio@test.cl",
            "direccion": "Merced 156, Santiago, Chile",
            "ciudad": "Santiago"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": TEST_TOKEN,
            "url": "https://pagoautomaticocontarjetasint.transbank.cl/form"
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
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "authorized": "true",
            "voucherUrl": "https://pagoautomaticocontarjetasint.transbank.cl/voucher"
        })))
        .mount(&server)
        .await;

    let options = PatpassOptions::new(
        integration_commerce_codes::PATPASS_COMERCIO,
        integration_api_keys::PATPASS_COMERCIO,
        IntegrationType::ServerMock,
    )
    .with_base_url(server.uri());
    let client = PatpassInscription::new(options);

    let start_resp = client
        .start_full(
            "https://misitio.cl/finalizar_suscripcion",
            "Diego",
            "Sanchez",
            "Valdovinos",
            "11111111-1",
            "323123",
            "https://misitio.cl/voucher",
            10_000.0,
            "57508624",
            "57508624",
            "Help - 8050014",
            "persona@test.cl",
            "comercio@test.cl",
            "Merced 156, Santiago, Chile",
            "Santiago",
        )
        .await
        .expect("start_full ok");

    let redirect = start_resp.redirect_form().expect("redirect form");
    assert_eq!(
        redirect.action_url,
        "https://pagoautomaticocontarjetasint.transbank.cl/form"
    );
    assert_eq!(redirect.token_field_name, "tokenComercio");
    assert_eq!(redirect.token, TEST_TOKEN);

    let status_resp = client.status(TEST_TOKEN).await.expect("status ok");
    assert!(status_resp.authorized);
    let voucher = status_resp
        .voucher_form(TEST_TOKEN)
        .expect("voucher form present");
    assert_eq!(
        voucher.action_url,
        "https://pagoautomaticocontarjetasint.transbank.cl/voucher"
    );

    // Error status matrix test
    let err_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(&status_path))
        .respond_with(
            ResponseTemplate::new(401).set_body_json(json!({"error_message": "Not Authorized"})),
        )
        .mount(&err_server)
        .await;

    let err_client = PatpassInscription::new(
        PatpassOptions::new("28299257", "bad-key", IntegrationType::ServerMock)
            .with_base_url(err_server.uri()),
    );
    let err = err_client
        .status(TEST_TOKEN)
        .await
        .expect_err("401 must fail");
    assert_eq!(err.kind, WebpayErrorKind::TransactionStatus);
    assert_eq!(err.http_status(), Some(401));
    assert_eq!(err.message(), "Not Authorized");
}

#[tokio::test]
async fn referencia_patpass_validations() {
    let options = PatpassOptions::new(
        integration_commerce_codes::PATPASS_COMERCIO,
        integration_api_keys::PATPASS_COMERCIO,
        IntegrationType::Mock,
    )
    .with_base_url("https://mock.transbank.invalid");
    let client = PatpassInscription::new(options);

    // Disallowed localhost / 127.0.0.1 in url and final_url
    for bad_url in [
        "http://localhost/callback",
        "https://LOCALHOST:8080/callback",
        "http://127.0.0.1/callback",
        "https://127.0.0.1:3000/callback",
        "ftp://misitio.cl/cb",
        "",
    ] {
        let err = client
            .start(PatpassStartInput::new(
                bad_url,
                "svc-1",
                "https://misitio.cl/final",
            ))
            .await
            .expect_err("bad url must be rejected");
        assert!(err.is_validation());
        assert_eq!(err.kind, WebpayErrorKind::InscriptionStart);

        let final_err = client
            .start(PatpassStartInput::new(
                "https://misitio.cl/return",
                "svc-1",
                bad_url,
            ))
            .await
            .expect_err("bad final_url must be rejected");
        assert!(final_err.is_validation());
    }

    // Invalid RUTs (bad check digit 9 instead of 5, malformed format)
    for bad_rut in ["12345678-9", "123456789", "abc-1", ""] {
        let mut input = PatpassStartInput::new(
            "https://misitio.cl/return",
            "svc-1",
            "https://misitio.cl/final",
        );
        input.rut = Some(bad_rut.to_string());
        let err = client
            .start(input)
            .await
            .expect_err("invalid rut must be rejected");
        assert!(err.is_validation());
    }

    // Valid Modulo 11 RUTs (12345678-5 and K digit 70000001-K) pass local validation
    let valid_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!(
            "/{}/patInscription",
            api_constants::PATPASS_COMERCIO_ENDPOINT
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "token": TEST_TOKEN,
            "url": "https://pagoautomaticocontarjetasint.transbank.cl/form"
        })))
        .mount(&valid_server)
        .await;
    let valid_client = PatpassInscription::new(
        PatpassOptions::new(
            integration_commerce_codes::PATPASS_COMERCIO,
            integration_api_keys::PATPASS_COMERCIO,
            IntegrationType::Mock,
        )
        .with_base_url(valid_server.uri()),
    );
    let mut valid_k = PatpassStartInput::new(
        "https://misitio.cl/return",
        "svc-1",
        "https://misitio.cl/final",
    );
    valid_k.rut = Some("70000001-K".to_string());
    let ok = valid_client
        .start(valid_k)
        .await
        .expect("valid Mod-11 K RUT should succeed");
    assert_eq!(ok.token.as_deref(), Some(TEST_TOKEN));

    // Negative / NaN max amount rejected
    let mut neg_amount = PatpassStartInput::new(
        "https://misitio.cl/return",
        "svc-1",
        "https://misitio.cl/final",
    );
    neg_amount.monto_maximo = Some(-1.0);
    assert!(client
        .start(neg_amount)
        .await
        .expect_err("negative")
        .is_validation());

    // Empty or too long status token rejected
    assert!(client
        .status(" ")
        .await
        .expect_err("empty token")
        .is_validation());
    assert!(client
        .status(&"a".repeat(65))
        .await
        .expect_err("too long token")
        .is_validation());
}

#[cfg(feature = "blocking")]
#[test]
fn referencia_patpass_blocking_start_full_and_status() {
    use tokio::runtime::Runtime;
    use transbank_rust_sdk::blocking::PatpassInscription as BlockingPatpassInscription;

    let rt = Runtime::new().expect("rt");
    let (uri, _server_guard) = rt.block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/{}/patInscription",
                api_constants::PATPASS_COMERCIO_ENDPOINT
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "token": TEST_TOKEN,
                "url": "https://pagoautomaticocontarjetasint.transbank.cl/form"
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/{}/status",
                api_constants::PATPASS_COMERCIO_ENDPOINT
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "authorized": true,
                "voucherUrl": "https://pagoautomaticocontarjetasint.transbank.cl/voucher"
            })))
            .mount(&server)
            .await;
        (server.uri(), server)
    });

    let options = PatpassOptions::new(
        integration_commerce_codes::PATPASS_COMERCIO,
        integration_api_keys::PATPASS_COMERCIO,
        IntegrationType::ServerMock,
    )
    .with_base_url(uri);
    let client = BlockingPatpassInscription::new(options);

    let bad = client.start(PatpassStartInput::new(
        "http://localhost/cb",
        "svc-1",
        "https://misitio.cl/final",
    ));
    assert!(bad.expect_err("localhost rejected").is_validation());

    let start = client
        .start_full(
            "https://misitio.cl/return",
            "Diego",
            "Sanchez",
            "Valdovinos",
            "12.345.678-5",
            "323123",
            "https://misitio.cl/final",
            0.0,
            "57508624",
            "57508624",
            "Help - 8050014",
            "persona@test.cl",
            "comercio@test.cl",
            "Merced 156",
            "Santiago",
        )
        .expect("blocking start_full ok");
    assert_eq!(start.token.as_deref(), Some(TEST_TOKEN));

    let status = client.status(TEST_TOKEN).expect("blocking status ok");
    assert!(status.authorized);
}
