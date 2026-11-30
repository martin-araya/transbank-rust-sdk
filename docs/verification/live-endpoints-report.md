# Reporte de Ejecución en Vivo contra Servidores de Integración Transbank

Fecha de ejecución: `2026-11-30` (`IntegrationType::Test`: `https://webpay3gint.transbank.cl` y `https://pagoautomaticocontarjetasint.transbank.cl`).

## 1. Resumen Ejecutivo y Hallazgos

1. **Corrección aplicada en el SDK ([`src/util/http.rs`](file:///Users/martin/Desktop/projects/github/transbank-sdk-java/src/util/http.rs))**:
   - Al probar `OneclickMallBinInfo::query_bin` contra `https://webpay3gint.transbank.cl/rswebpaytransaction/api/oneclick/v1.2/bin_info` con un `tbk_user` inexistente, Transbank respondió HTTP `422` con `{"code":78,"message":"User 00000000-0000-0000-0000-000000000000 not found"}`.
   - `handle_response` solo buscaba las claves `"error_message"` y `"mensaje"`, por lo que devolvía `"Unspecified message by Webpay API"`.
   - Se agregó respaldo a `"message"` (`FALLBACK_ERROR_MESSAGE_KEY`) en respuestas HTTP no-2xx y prueba de regresión en [`tests/referencia_oneclick.rs`](file:///Users/martin/Desktop/projects/github/transbank-sdk-java/tests/referencia_oneclick.rs). Re-verificado en vivo obteniendo exactamente `"User 00000000-0000-0000-0000-000000000000 not found"` en `async` y `blocking`.
2. **Transacción Completa Estándar Marca `v1.4` (`404 Resource not found`)**:
   - Tanto `POST /rswebpaytransaction/api/webpay/v1.4/transactions` como `POST /rswebpaytransaction/api/webpay/v1.4/account-verify` sobre `https://webpay3gint.transbank.cl/` con el código `597055555530` devolvieron HTTP `404 {"error_message":"Resource not found"}`.
   - Confirmado contra [`referencia-transaccion-completa-estandar-marca.md`](file:///Users/martin/Desktop/projects/github/transbank-sdk-java/docs/reference/referencia-transaccion-completa-estandar-marca.md) que la ruta, método, headers y cuerpo del SDK coinciden con la especificación oficial: el rechazo `404` indica que la API `v1.4` no está expuesta/habilitada públicamente en `webpay3gint.transbank.cl` para `597055555530` (requiere habilitación explícita de Transbank).
3. **Tarjetas de prueba válidas en Integración (REST Transacción Completa)**:
   - La tarjeta `4239000000000000` mostrada en los fragmentos de ejemplo de `referencia-transaccion-completa.md` es rechazada en vivo (`422 Invalid value for parameter: card_number`).
   - Las tarjetas oficiales activas en `webpay3gint.transbank.cl` (`4051885600446623` aprobada y `5186059559590568` rechazada, con expiración futura `28/12` y CVV `123`) completaron el flujo completo end-to-end.

---

## 2. Matriz de Resultados por Producto y Endpoint

### Transacción Completa `v1.2` (`FullTransaction`, Sin CVV, Diferido y `MallFullTransaction`) — Flujo End-to-End Completo

| Variante / Endpoint | Resultado en vivo | Observaciones verificadas |
| --- | --- | --- |
| `FullTransaction::create` (Normal `597055555530`, tarjeta `4051885600446623`) | **200 OK** | Emite token real (`01ab...`) |
| `FullTransaction::installments` (`3` cuotas) | **200 OK** | `installments_amount: 3334.0`, `id_query_installments` numérico |
| `FullTransaction::commit` (aprobada) | **200 OK** | `status: "AUTHORIZED"`, `response_code: 0`, `payment_type_code: "SI"`, `card_detail: { card_number: "6623" }` |
| `FullTransaction::commit` (rechazada `5186059559590568`) | **200 OK** | `status: "FAILED"`, `response_code: -1` |
| `FullTransaction::status` | **200 OK** | Coincide con estado final (`AUTHORIZED` / `FAILED`) |
| `FullTransaction::refund` (anulación parcial `4000.0` + saldo `6000.0`) | **200 OK** | Ambos retornan `type: "NULLIFIED"`, `balance: 6000.0` y `0.0`, `authorization_code` válido |
| `FullTransaction::refund` (reversa total `REVERSED`) | **200 OK** | `type: "REVERSED"`, `response_code: 0` |
| `FullTransaction::create_without_cvv` (`597055555557`) → `commit` → `status` | **200 OK** | `AUTHORIZED`, `response_code: 0` sin clave `cvv` en JSON |
| `FullTransaction` Diferido (`597055555531`) → `create` → `commit` → `capture` | **200 OK** | `captured_amount: 10000.0`, `authorization_code`, `response_code: 0` |
| `MallFullTransaction` (`597055555573`, 2 tiendas) → `create` → `installments` → `commit` → `status` → `refund` | **200 OK** | Ambas tiendas `AUTHORIZED`, `refund` tienda 1 `REVERSED` |
| `blocking::FullTransaction` (`create` + `commit`) | **200 OK** | Paridad síncrona verificada en vivo |

### Webpay Plus `v1.2` (`Transaction`, Diferido y `MallTransaction`)

| Endpoint | Resultado en vivo | Observaciones verificadas |
| --- | --- | --- |
| `Transaction::create` (Normal `597055555532` y Diferido `597055555540`) | **200 OK** | Devuelve `token` y `url` (`initTransaction`) — también verificado con `blocking::WebpayPlusTransaction::create` |
| `Transaction::status` (recién creada) | **200 OK** | `status: "INITIALIZED"`, fechas/montos deserializados correctamente |
| `Transaction::commit` (sin completar formulario web) | **422 API** | `"Invalid status '0' for transaction while authorizing..."` (requiere completar pago web en navegador) |
| `Transaction::refund` (sin `commit`) | **422 API** | `"Transaction is unfinished, it is not possible to refund it yet"` |
| `Transaction::capture` (Diferido sin `commit`) | **400 API** | `"Transaction not found"` |
| `MallTransaction::create` + `status` (`597055555535`, 2 hijos) | **200 OK** | 2 detalles `INITIALIZED` con códigos `597055555536` y `597055555537` |

### Oneclick Mall `v1.2` (`MallInscription`, `MallTransaction`, `MallBinInfo`)

| Endpoint | Resultado en vivo | Observaciones verificadas |
| --- | --- | --- |
| `MallInscription::start` (`597055555541`) | **200 OK** | Devuelve `token` y `url_webpay` (`bp_multicode_inscription.cgi`) |
| `MallInscription::finish` (sin completar formulario web) | **200 OK** | `response_code: -96`, `tbk_user: None` |
| `MallInscription::delete` (`tbk_user` inexistente) | **404 API** | Cuerpo vacío → `"Could not obtain a response message from Webpay API"` |
| `MallTransaction::authorize` (`tbk_user` inexistente) | **422 API** | `"Pair tbkUser (...) and username (...) not found or inactive for commerce 597055555541"` |
| `MallTransaction::status` / `refund` (`buy_order` inexistente) | **422 API** | `"Invalid value for parameter: buy order not found"` / `"Transaction not found"` |
| `MallTransaction::capture` (inexistente) | **500 API** | `"Unexpected error"` |
| `MallBinInfo::query_bin` (`async` y `blocking`, `tbk_user` inexistente) | **422 API** | Con corrección de `"message"` en `http.rs`: `"User 00000000-0000-0000-0000-000000000000 not found"` |

### Patpass Comercio `v1` (`Inscription`)

| Endpoint | Resultado en vivo | Observaciones verificadas |
| --- | --- | --- |
| `Inscription::start` (`28299257`) | **200 OK** | Devuelve `token` y `url` (`tokenComercioLogin`) |
| `Inscription::status` (inscripción recién iniciada) | **200 OK** | `authorized: false`, `voucher_url: None` |

### Estándar Marca `v1.4` (`FullTransactionEstandarMarca`)

| Endpoint | Resultado en vivo | Observaciones verificadas |
| --- | --- | --- |
| `FullTransactionEstandarMarca::create` (`597055555530`) | **404 API** | `{"error_message":"Resource not found"}` (endpoint `v1.4` no expuesto públicamente para ese comercio en `webpay3gint`) |
| `FullTransactionEstandarMarca::account_verify` (`597055555530`) | **404 API** | `{"error_message":"Resource not found"}` |

### Protocolos Locales / Hardware (`POS` Serial y `Host-to-Host` Pinpad WiFi)

- No poseen sandbox público en internet: requieren terminal físico RS-232 (`POSIntegrado` / `POSAutoservicio`) o Pinpad WiFi en LAN (`HostToHostClient` / `HostToHostServerHandler`), verificados localmente con `wiremock` / mocks `SerialTransport` y `H2hTransport` (incluyendo servidor TCP y handshake mTLS).
