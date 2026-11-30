# Transbank Rust SDK (`transbank-rust-sdk`)

SDK en Rust puro (`#![forbid(unsafe_code)]`) para integrar los servicios REST y protocolos presenciales de **Transbank Chile**. Construido sobre `reqwest` + `rustls-tls` (sin dependencia de OpenSSL del sistema), con clientes `async` por defecto, clientes síncronos opcionales (`blocking`), validaciones estrictas de protocolo y suite de pruebas unitarias, de integración y en vivo.

---

## Tabla de contenidos

- [Productos soportados](#productos-soportados)
- [Requisitos y Features de Cargo](#requisitos-y-features-de-cargo)
- [Instalación](#instalación)
- [Ambientes y credenciales de integración](#ambientes-y-credenciales-de-integración)
- [Guía de uso por producto](#guía-de-uso-por-producto)
  - [1. Webpay Plus (`v1.2`)](#1-webpay-plus-v12)
  - [2. Cliente Síncrono (`blocking`)](#2-cliente-síncrono-blocking)
  - [3. Oneclick Mall (`v1.2`)](#3-oneclick-mall-v12)
  - [4. Patpass Comercio (`v1`)](#4-patpass-comercio-v1)
  - [5. Transacción Completa (`v1.2`)](#5-transacción-completa-v12)
  - [6. Transacción Completa Estándar Marca (`v1.4`)](#6-transacción-completa-estándar-marca-v14)
  - [7. POS Integrado y POS Autoservicio (Serial RS-232)](#7-pos-integrado-y-pos-autoservicio-serial-rs-232)
  - [8. Host-to-Host Pinpad WiFi (TCP / mTLS SPDH)](#8-host-to-host-pinpad-wifi-tcp--mtls-spdh)
- [Manejo de errores, validación y seguridad](#manejo-de-errores-validación-y-seguridad)
- [Estructura del proyecto y documentación](#estructura-del-proyecto-y-documentación)
- [Pruebas, CI y verificación en vivo](#pruebas-ci-y-verificación-en-vivo)
- [Licencia](#licencia)

---

## Productos soportados

| Producto | Modalidades cubiertas | Clientes principales | Protocolo / Versión | Feature opcional |
| --- | --- | --- | --- | --- |
| **Webpay Plus** | Normal, Diferido, Mall, Mall Diferido | `WebpayPlusTransaction`, `WebpayPlusMallTransaction` | REST `api/webpay/v1.2` | — / `blocking` |
| **Oneclick Mall** | Inscripción, Cobros Mall / Diferido, Consulta BIN | `OneclickMallInscription`, `OneclickMallTransaction`, `OneclickMallBinInfo` | REST `api/oneclick/v1.2` | — / `blocking` |
| **Patpass Comercio** | Enrolamiento PAT, formulario HTML POST, estado | `PatpassInscription`, `PatpassRedirectForm`, `PatpassStartInput` | REST `restpatpass/v1/services` | — / `blocking` |
| **Transacción Completa** | Normal, Sin CVV, Diferido, Mall y Mall Sin CVV | `FullTransaction`, `MallFullTransaction` | REST `api/webpay/v1.2` | — / `blocking` |
| **Estándar Marca** | 3DS (`2.x`), COF, MIT recurrente, Mall mixto, Verificación cuenta `$0` | `FullTransactionEstandarMarca` | REST `api/webpay/v1.4` | — / `blocking` |
| **POS Integrado** | 12 comandos (Polling, Venta, Multicódigo, Última Venta, Anulación, Cierre, Totales, Detalle, Carga Llaves) | `POSIntegrado` | Serial RS-232 (`STX`/`ETX`/`LRC`) | `pos-serial` |
| **POS Autoservicio** | Polling, Inicialización, Venta / Multicódigo, Última Venta, Cierre, Carga Llaves + división de voucher | `POSAutoservicio` | Serial RS-232 (`LRC` asimétrico) | `pos-serial` |
| **Host-to-Host Pinpad WiFi** | Flujo Caja ↔ Pinpad (`0100`..`1100`, `ECHO`, `ISES`/`FSES`, `VOUC`, `REST`) y eventos entrantes (`CONN`, `REIM`, `LKEY`, `CLSB`) | `HostToHostClient`, `HostToHostServerHandler` | TCP/IP o mTLS SPDH (`<LARGO><DATA>`) | `host-to-host-tls` |

---

## Requisitos y Features de Cargo

- **Rust**: `1.80+` (edition `2021`)
- **TLS HTTP**: `rustls-tls` integrado vía `reqwest` (`default-features = false`), sin OpenSSL externo.

| Feature | Habilita | Dependencias activadas |
| --- | --- | --- |
| *(default)* | Todos los clientes `async`, modelos, validaciones, protocolos POS/H2H con traits mock/TCP | `reqwest`, `serde`, `serde_json`, `thiserror`, `tracing` |
| `blocking` | Módulo `transbank_rust_sdk::blocking` con paridad método a método para todos los clientes REST | `reqwest/blocking` |
| `pos-serial` | Apertura y listado de puertos seriales físicos RS-232 (`open_port`, `list_ports`, `SerialPortTransport`) | `serialport` |
| `host-to-host-tls` | Canal TLS mutuo 1.2+ para Pinpad WiFi (`H2hTlsConfig`, `H2hTlsServer`, `H2hTlsTransport`) | `rustls`, `rustls-pki-types` |

---

## Instalación

Agrega `transbank-rust-sdk` en tu `Cargo.toml`:

```toml
[dependencies]
transbank-rust-sdk = { git = "https://github.com/martin-araya/transbank-rust-sdk.git" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Si deseas habilitar funcionalidades opcionales:

```toml
[dependencies]
transbank-rust-sdk = { git = "https://github.com/martin-araya/transbank-rust-sdk.git", features = ["blocking", "pos-serial", "host-to-host-tls"] }
```

---

## Ambientes y credenciales de integración

El enum `IntegrationType` controla el host destino de cada cliente:

| Variante | Host Webpay / Oneclick / TC | Host Patpass Comercio | Notas |
| --- | --- | --- | --- |
| `IntegrationType::Test` | `https://webpay3gint.transbank.cl` | `https://pagoautomaticocontarjetasint.transbank.cl` | Ambiente público de certificación |
| `IntegrationType::Live` | `https://webpay3g.transbank.cl` | `https://www.pagoautomaticocontarjetas.cl` | Producción con credenciales reales |
| `IntegrationType::Mock` | Requiere `with_base_url(...)` | Requiere `with_base_url(...)` | Falla en validación local si no hay URL explícita |
| `IntegrationType::ServerMock` | `http://localhost:8888` (sobrescribible) | `http://localhost:8888` (sobrescribible) | Pruebas locales / `wiremock` |

### Constantes incluidas

El SDK exporta las credenciales y códigos públicos oficiales de Transbank en:

- `integration_api_keys::WEBPAY` y `integration_api_keys::PATPASS_COMERCIO`
- `integration_commerce_codes::*` (`WEBPAY_PLUS`, `WEBPAY_PLUS_DEFERRED`, `WEBPAY_PLUS_MALL`, `ONECLICK_MALL`, `TRANSACCION_COMPLETA`, `TRANSACCION_COMPLETA_SIN_CVV`, `TRANSACCION_COMPLETA_DEFERRED`, `TRANSACCION_COMPLETA_MALL`, `PATPASS_COMERCIO`, etc.)

> **Tarjetas de prueba en `webpay3gint.transbank.cl` (Transacción Completa)**:
> El número genérico `4239000000000000` usado en fragmentos de referencia es rechazado en vivo con `422 Invalid value for parameter: card_number`. Para pruebas reales en integración usa las tarjetas vigentes de Transbank (por ejemplo `4051885600446623` aprobada y `5186059559590568` rechazada, con vencimiento futuro como `"28/12"` y CVV `123`).

---

## Guía de uso por producto

### 1. Webpay Plus (`v1.2`)

Soporta flujo Normal, Diferido (`capture`) y Mall (`WebpayPlusMallTransaction`).

```rust,no_run
use transbank_rust_sdk::{
    integration_api_keys, integration_commerce_codes, MallTransactionCreateDetails,
    WebpayPlusMallTransaction, WebpayPlusTransaction,
};

#[tokio::main]
async fn main() -> Result<(), transbank_rust_sdk::WebpayError> {
    // Webpay Plus Normal
    let tx = WebpayPlusTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
    );

    let created = tx
        .create("orden-1001", "sesion-1001", 10_000.0, "https://mi-sitio.cl/retorno")
        .await?;
    println!("token={:?}, url={:?}", created.token, created.url);

    // Luego de que el pagador retorna desde el formulario web:
    // let commit_res = tx.commit(created.token.as_deref().unwrap()).await?;
    // let status_res = tx.status(created.token.as_deref().unwrap()).await?;
    // let refund_res = tx.refund(created.token.as_deref().unwrap(), 10_000.0).await?;

    // Webpay Plus Mall
    let mall = WebpayPlusMallTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS_MALL,
        integration_api_keys::WEBPAY,
    );
    let details = MallTransactionCreateDetails::build_with(
        4_000.0,
        integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
        "child-order-1",
    )
    .add(
        6_000.0,
        integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD2,
        "child-order-2",
    );
    let mall_created = mall
        .create("mall-1001", "sesion-mall", "https://mi-sitio.cl/retorno", &details)
        .await?;
    println!("mall_token={:?}", mall_created.token);
    Ok(())
}
```

También puedes ejecutar el ejemplo incluido con:

```bash
cargo run --example webpay_plus
```

---

### 2. Cliente Síncrono (`blocking`)

Con la feature `blocking`, todos los clientes REST están disponibles sin necesidad de runtime `tokio`:

```rust,no_run
use transbank_rust_sdk::blocking::WebpayPlusTransaction;
use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes};

fn main() -> Result<(), transbank_rust_sdk::WebpayError> {
    let tx = WebpayPlusTransaction::build_for_integration(
        integration_commerce_codes::WEBPAY_PLUS,
        integration_api_keys::WEBPAY,
    );
    let created = tx.create("orden-sync-1", "sesion-sync-1", 5_000.0, "https://mi-sitio.cl/retorno")?;
    println!("token={:?}", created.token);
    Ok(())
}
```

---

### 3. Oneclick Mall (`v1.2`)

Incluye inscripción (`OneclickMallInscription`), pagos multi-tienda/diferidos (`OneclickMallTransaction`) y consulta de BIN (`OneclickMallBinInfo`).

```rust,no_run
use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails;
use transbank_rust_sdk::{
    integration_api_keys, integration_commerce_codes, OneclickMallBinInfo,
    OneclickMallInscription, OneclickMallTransaction,
};

#[tokio::main]
async fn main() -> Result<(), transbank_rust_sdk::WebpayError> {
    let inscription = OneclickMallInscription::build_for_integration(
        integration_commerce_codes::ONECLICK_MALL,
        integration_api_keys::WEBPAY,
    );
    let started = inscription
        .start("usuario-123", "cliente@correo.cl", "https://mi-sitio.cl/oneclick/fin")
        .await?;
    println!("url_webpay={:?}, token={:?}", started.url_webpay, started.token);

    // Una vez inscrito (con tbk_user obtenido desde `inscription.finish(&token)`):
    let mall_tx = OneclickMallTransaction::build_for_integration(
        integration_commerce_codes::ONECLICK_MALL,
        integration_api_keys::WEBPAY,
    );
    let details = MallTransactionCreateDetails::build_with(
        5_000.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD1,
        "child-oc-1",
        3,
    )
    .add_without_installments(
        2_500.0,
        integration_commerce_codes::ONECLICK_MALL_CHILD2,
        "child-oc-2",
    );
    let _auth = mall_tx
        .authorize("usuario-123", "<tbk_user>", "parent-oc-1", &details)
        .await?;

    // Consulta BIN de la tarjeta inscrita
    let bin_info = OneclickMallBinInfo::build_for_integration(
        integration_commerce_codes::ONECLICK_MALL,
        integration_api_keys::WEBPAY,
    );
    let _info = bin_info.query_bin("<tbk_user>").await?;
    Ok(())
}
```

---

### 4. Patpass Comercio (`v1`)

Realiza el inicio de inscripción PAT (`start` / `start_full`), genera el formulario POST con `PatpassRedirectForm` y consulta estado (`status`).

```rust,no_run
use transbank_rust_sdk::{
    integration_api_keys, integration_commerce_codes, PatpassInscription, PatpassRedirectForm,
    PatpassStartInput,
};

#[tokio::main]
async fn main() -> Result<(), transbank_rust_sdk::WebpayError> {
    let client = PatpassInscription::build_for_integration(
        integration_commerce_codes::PATPASS_COMERCIO,
        integration_api_keys::PATPASS_COMERCIO,
    );

    let res = client
        .start(PatpassStartInput::new(
            "https://mi-sitio.cl/patpass/retorno",
            "SERVICIO-001",
            "https://mi-sitio.cl/patpass/final",
        ))
        .await?;

    if let (Some(url), Some(token)) = (res.url.as_deref(), res.token.as_deref()) {
        let html = PatpassRedirectForm::new(url, token).to_html("Continuar en Patpass");
        println!("{html}");
        let status = client.status(token).await?;
        println!("authorized={:?}", status.authorized);
    }
    Ok(())
}
```

---

### 5. Transacción Completa (`v1.2`)

Soporta flujos API directos sin redirección web: Normal (`create`), Sin CVV (`create_without_cvv`), Diferido (`capture`), cuotas (`installments`), confirmación (`commit`), anulación/reversa (`refund`) y versión Mall (`MallFullTransaction`).

```rust,no_run
use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes, FullTransaction};

#[tokio::main]
async fn main() -> Result<(), transbank_rust_sdk::WebpayError> {
    let tx = FullTransaction::build_for_integration(
        integration_commerce_codes::TRANSACCION_COMPLETA,
        integration_api_keys::WEBPAY,
    );

    let created = tx
        .create("tc-1001", "sess-tc-1", 10_000.0, 123, "4051885600446623", "28/12")
        .await?;
    let token = created.token.unwrap();

    let inst = tx.installments(&token, 3).await?;
    let committed = tx.commit(&token, inst.id_query_installments, None, Some(false)).await?;
    println!("status={:?}", committed.status);

    let _refunded = tx.refund(&token, 10_000.0).await?;
    Ok(())
}
```

---

### 6. Transacción Completa Estándar Marca (`v1.4`)

Implementa `api/webpay/v1.4` (`FullTransactionEstandarMarca`) con soporte completo para datos **3D Secure**, transacciones **COF / MIT**, tiendas **Mall mixtas** y verificación de cuenta `$0` (`account_verify`).

```rust,no_run
use transbank_rust_sdk::webpay::transaccioncompleta::estandar_marca::model::{
    identify_initiated_trx, pmnt_ind, post_entry_mod, EstandarMarcaCreateDetail,
    EstandarMarcaCreateDetails, ThreeDsAuthData,
};
use transbank_rust_sdk::{
    integration_api_keys, integration_commerce_codes, FullTransactionEstandarMarca,
};

#[tokio::main]
async fn main() -> Result<(), transbank_rust_sdk::WebpayError> {
    let client = FullTransactionEstandarMarca::build_for_integration(
        integration_commerce_codes::TRANSACCION_COMPLETA,
        integration_api_keys::WEBPAY,
    );

    let detail = EstandarMarcaCreateDetail::new(
        10_000.0,
        integration_commerce_codes::TRANSACCION_COMPLETA,
        "child-em-1",
        post_entry_mod::VISA_SINGLE_OR_FIRST_CIT,
    )
    .with_pmnt_ind(pmnt_ind::COF)
    .with_identify_initiated_trx(identify_initiated_trx::FIRST_CIT)
    .with_3ds(ThreeDsAuthData {
        eci: Some("05".to_string()),
        authentication_value: Some("CAVV-DEMO".to_string()),
        message_version: Some("2.2.0".to_string()),
        trans_status: Some("Y".to_string()),
        ds_trans_id: Some("00000000-0000-4000-8000-000000000001".to_string()),
        authentication_type: Some("1".to_string()),
    });

    let details = EstandarMarcaCreateDetails::build_with(detail);
    let created = client
        .create("em-parent-1", "sess-em-1", "4051885600446623", "28/12", Some(123), &details)
        .await?;
    println!("token={:?}", created.token);
    Ok(())
}
```

> **Nota sobre sandbox público `v1.4`**: En las pruebas en vivo sobre `https://webpay3gint.transbank.cl`, el código genérico `597055555530` recibe HTTP `404 {"error_message":"Resource not found"}` en `/v1.4/transactions` y `/v1.4/account-verify`, dado que la API `v1.4` requiere habilitación explícita de Transbank sobre el código de comercio asignado.

---

### 7. POS Integrado y POS Autoservicio (Serial RS-232)

Comunicación 8N1 sobre tramas `<STX>DATOS<ETX><LRC>` con `<ACK>`/`<NAK>` y reintentos automáticos:

```rust,no_run
use transbank_rust_sdk::{POSIntegrado, PosError, TbkBaudRate};

fn main() -> Result<(), PosError> {
    #[allow(unused_mut)]
    let mut pos = POSIntegrado::new();
    // Requiere feature `pos-serial`:
    #[cfg(feature = "pos-serial")]
    {
        pos.open_port("/dev/ttyUSB0", TbkBaudRate::B115200)?;
        pos.poll()?;
        let sale = pos.sale(5_000, "000123", true)?;
        println!("aprobado={}, auth={:?}", sale.success, sale.authorization_code);
        pos.close_port()?;
    }
    Ok(())
}
```

Para terminales sin puerto físico (pruebas automatizadas o transportes propios), ambos clientes permiten inyectar cualquier implementación del trait `SerialTransport` mediante `with_transport(...)`.

---

### 8. Host-to-Host Pinpad WiFi (TCP / mTLS SPDH)

Soporta conexión TCP directa (`HostToHostClient::connect_tcp`), mTLS 1.2+ con la feature `host-to-host-tls` (`H2hTlsConfig`, `H2hTlsTransport`, `H2hTlsServer`) y atención de eventos iniciados por el Pinpad (`HostToHostServerHandler` + `PinpadEventHandler`).

```rust,no_run
use transbank_rust_sdk::host_to_host::H2hSaleRequest;
use transbank_rust_sdk::{H2hError, HostToHostClient};

fn main() -> Result<(), H2hError> {
    let mut client = HostToHostClient::connect_tcp("192.168.1.50:9000")?;
    let echo = client.echo()?;
    println!("echo return_code={}, success={}", echo.return_code, echo.success);

    let sale_req = H2hSaleRequest::new(
        10_000,
        "2026113011000001",
        "597055555532",
        "TERM0001",
        "110000",
        "000001",
        "6623",
    );
    let sale_res = client.sale(&sale_req)?;
    println!(
        "success={}, code={}, spdh={:?}",
        sale_res.success, sale_res.response_code, sale_res.spdh_message
    );
    Ok(())
}
```

---

## Manejo de errores, validación y seguridad

- **Errores tipados**:
  - `WebpayError`: expone el campo `kind` (`WebpayErrorKind`), `http_status()`, `code()`, `is_http_api()`, `is_validation()`, `is_transport()` y `message()`. Extrae mensajes desde las claves `"error_message"`, `"mensaje"` o `"message"` en respuestas JSON no-2xx.
  - `TransbankError`: errores raíz de validación local (`TransbankError::Validation`), serialización (`TransbankError::Serialization`), red/TLS/timeout (`TransbankError::Transport`) o respuesta de API (`TransbankError::Api`).
  - `PosError` y `H2hError`: errores dedicados de transporte, timeout, `<NAK>`, LRC y tramas malformadas.
- **Validaciones pre-red**: longitudes máximas medidas en **unidades UTF-16** (`encode_utf16().count()`) y trimming de control (`<= U+0020`) alineados con `ValidationUtil` de Transbank; además de validación Módulo 11 de RUT en Patpass Comercio.
- **Trazabilidad segura (`tracing`)**: las cabeceras `Tbk-Api-Key-Secret` y `Authorization` se redactan automáticamente en logs.

---

## Estructura del proyecto y documentación

```text
.
├── .github/workflows/ci.yml       # Pipeline GitHub Actions (fmt, clippy, tests, doctests, examples, doc)
├── Cargo.toml                     # Definición del crate y features opcionales
├── LICENSE                        # Licencia BSD-3-Clause
├── docs/
│   ├── migration/                 # ADRs (DECISIONS.md), mapeo Java → Rust (MAP.md) y bitácora (HANDOFF.md)
│   ├── reference/                 # Especificaciones oficiales Transbank usadas como fuente
│   └── verification/
│       └── live-endpoints-report.md  # Resultados reales contra webpay3gint y pagoautomaticocontarjetasint
├── examples/
│   └── webpay_plus.rs             # Ejemplo ejecutable mínimo Webpay Plus
├── src/                           # Código fuente documentado con Rustdoc completo en español
└── tests/                         # Tests de referencia por producto y paridad wave1..wave4
```

Para generar y abrir localmente toda la referencia HTML del SDK (con explicaciones detalladas por endpoint, límites de parámetros, `# Errors` y `# Examples`):

```bash
cargo doc --no-deps --all-features --open
```

---

## Pruebas, CI y verificación en vivo

El workflow [`.github/workflows/ci.yml`](.github/workflows/ci.yml) y la verificación local cubren:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --no-default-features -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo test --no-default-features       # 74 tests unitarios y de integración
cargo test --all-features              # 81 tests (incluye blocking, pos-serial y host-to-host-tls)
cargo test --doc --all-features        # 40 doctests
cargo check --examples
```

El detalle completo de las pruebas ejecutadas en vivo contra los servidores de integración de Transbank se encuentra en [`docs/verification/live-endpoints-report.md`](docs/verification/live-endpoints-report.md).

---

## Licencia

Distribuido bajo licencia **BSD-3-Clause** (ver [`LICENSE`](LICENSE)).
