use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes, WebpayPlusTransaction};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tx = WebpayPlusTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
    );

    let created = tx
        .create(
            "orden-demo-1",
            "sesion-demo-1",
            10_000.0,
            "https://example.com/webpay/return",
        )
        .await?;

    println!("token: {:?}, url: {:?}", created.token, created.url);
    Ok(())
}
