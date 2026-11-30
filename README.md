# Transbank Rust SDK (`transbank-rust-sdk`)

SDK de integración con las APIs REST de Transbank en Rust puro, migrado con paridad funcional desde `transbank-sdk-java` (`v6.2.1`).

## Productos soportados

- **Webpay Plus** (Normal, Diferido, Mall y Mall Diferido — REST `v1.2`): `WebpayPlusTransaction`, `WebpayPlusMallTransaction`
- **Oneclick Mall** (Inscripción, Transacción, Consulta BIN — REST `v1.2`): `OneclickMallInscription`, `OneclickMallTransaction`, `OneclickMallBinInfo`
- **Patpass Comercio** (Inscripción PAT + formulario POST): `PatpassInscription`, `PatpassRedirectForm`
- **Transacción Completa** (Normal, Sin CVV, Diferido y Mall — REST `v1.2`): `FullTransaction`, `MallFullTransaction`
- **Transacción Completa Estándar Marca** (3DS / COF / MIT / Verificación de cuenta — REST `v1.4`): `FullTransactionEstandarMarca`
- **POS Integrado y POS Autoservicio** (Serial RS-232): `POSIntegrado`, `POSAutoservicio` (puertos físicos con feature `pos-serial`)
- **Host-to-Host Pinpad WiFi** (TCP/IP y mTLS `rustls` SPDH): `HostToHostClient`, `HostToHostServerHandler` (mTLS con feature `host-to-host-tls`)

## Requisitos y Features

- Rust `1.80+` (edition `2021`)
- Runtime `tokio` para la API `async` por defecto
- Feature `blocking`: clientes HTTP síncronos en `transbank_rust_sdk::blocking`
- Feature `pos-serial`: soporte de puertos seriales físicos vía `serialport`
- Feature `host-to-host-tls`: autenticación mutua TLS 1.2+ (`H2hTlsConfig`, `H2hTlsServer`)

## Instalación

Agrega la dependencia en tu `Cargo.toml`:

```toml
[dependencies]
transbank-rust-sdk = { git = "https://github.com/martin-araya/transbank-rust-sdk.git" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Ejemplo rápido (Webpay Plus)

```rust,no_run
use transbank_rust_sdk::{
    integration_api_keys, integration_commerce_codes, WebpayPlusTransaction,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tx = WebpayPlusTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
    );

    let created = tx
        .create("orden-1001", "sesion-1001", 10_000.0, "https://mi-sitio.cl/retorno")
        .await?;
    println!("token={:?}, url={:?}", created.token, created.url);
    Ok(())
}
```

## Características principales

- `#![forbid(unsafe_code)]` en todo el crate.
- Cliente HTTP sobre `reqwest` + `rustls-tls` sin dependencia de OpenSSL del sistema.
- Redacción automática de credenciales (`Tbk-Api-Key-Secret` y `Authorization`) en logs `tracing`.
- Validaciones de longitud de campos compatibles con las reglas de Transbank (`ValidationUtil` verificado contra la JVM mediante `rust-anything gate`).
- Manejo tipado de errores con `WebpayError` (`WebpayErrorKind`) y `TransbankError`.

## Ejecutar pruebas y verificaciones

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo doc --no-deps
```

## Documentación de migración

Las decisiones de arquitectura (`ADR-001` a `ADR-007`), el glosario de mapeo Java → Rust y el registro de oleadas se encuentran en [`docs/migration/`](docs/migration/DECISIONS.md).

## Licencia

Distribuido bajo licencia **BSD-3-Clause** (ver [`LICENSE.md`](LICENSE.md)).
