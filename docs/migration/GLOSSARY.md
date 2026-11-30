# Glosario de Dominio (`transbank-sdk-java` → `transbank-rust-sdk`)

| Término Java | Significado | Nombre en Rust | Notas |
| --- | --- | --- | --- |
| `IntegrationType` (`LIVE`, `TEST`, `MOCK`, `SERVER_MOCK`) | Ambiente destino de API Transbank | `IntegrationType` (`Live`, `Test`, `Mock`, `ServerMock`) | En Rust post-lift se puede añadir `Custom(String)` para testing |
| `Options` / `WebpayOptions` / `PatpassOptions` | Credenciales (`commerceCode`, `apiKey`), ambiente y `timeout` (ms) | `Options`, `WebpayOptions`, `PatpassOptions` | Default timeout: `600_000` ms |
| `ApiConstants` | Endpoints base, nombres de headers y longitudes máximas | `api_constants` | `Tbk-Api-Key-Id`, `Tbk-Api-Key-Secret`, `Commercecode`, `Authorization` |
| `IntegrationCommerceCodes` / `IntegrationApiKeys` | Credenciales públicas de integración | `integration_commerce_codes`, `integration_api_keys` | Constantes `&'static str` |
| `WebpayPlus.Transaction` | Webpay Plus normal / diferido | `webpay_plus::Transaction` | `create`, `commit`, `status`, `refund`, `capture` |
| `WebpayPlus.MallTransaction` | Webpay Plus Mall / Mall diferido | `webpay_plus::MallTransaction` | `create`, `commit`, `status`, `refund`, `capture` |
| `Oneclick.MallInscription` | Inscripción de tarjetas Oneclick Mall | `oneclick::MallInscription` | `start`, `finish`, `delete` |
| `Oneclick.MallTransaction` | Cobro / reembolso / captura Oneclick Mall | `oneclick::MallTransaction` | `authorize`, `status`, `refund`, `capture` |
| `Oneclick.MallBinInfo` | Consulta de BIN en Oneclick Mall | `oneclick::MallBinInfo` | `query_bin` |
| `FullTransaction` / `MallFullTransaction` | Transacción Completa (Normal y Mall) | `transaccion_completa::{FullTransaction, MallFullTransaction}` | `create`, `installments`, `commit`, `status`, `refund`, `capture` |
| `PatpassComercio.Inscription` | Inscripción y estado Patpass Comercio | `patpass::Inscription` | `start`, `status` |
| `ValidationUtil` | Validadores de texto no vacío, longitud máxima y listas | `validation` | Preserva longitud UTF-16 y trim Java (`<= 0x20`) |
| `WebpayApiResource` | Dispatcher central que resuelve URL base, headers y llama `HttpUtil` | `api_resource` | Redacta `Tbk-Api-Key-Secret` en logs |
