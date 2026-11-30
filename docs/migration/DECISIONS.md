# Architectural Decision Records (ADRs)

Este archivo es la fuente de verdad de las decisiones de diseño para la migración de `transbank-sdk-java` (v6.2.1) a `transbank-rust-sdk`.

## ADR-001: Forma del proyecto y estrategia de front door (`library`)
Status: accepted (2026-11-29)
Context: `rust-anything analyze --whole-app` clasificó `transbank-sdk-java` como `library` (sin `main` ni servidor propio, 21 unidades en 4 oleadas).
Decision: Mantener `src/` Java intacto como referencia mientras se migran las unidades en `rust/` usando el flujo de librería (`rust-anything app front-door --library`, `bridge` JNI + `record`/`diff`/`gate`, `app wire` y finalmente `app lift`).
Consequences: Cada unidad se valida 1:1 contra el comportamiento real de la JVM antes de retirar la referencia Java en el cutover.

## ADR-002: Cliente HTTP (`reqwest` async + feature opcional `blocking`)
Status: accepted (2026-11-29)
Context: `HttpUtilImpl` en Java usa `java.net.HttpURLConnection` síncrono. En el ecosistema Rust moderno de SDKs HTTP, la mayoría de consumidores usa `tokio` / `async`, pero algunos CLI o servicios síncronos prefieren llamadas bloqueantes.
Decision: Usar `reqwest` con `tokio` (`async` por defecto) y exponer un feature opcional `blocking` (`reqwest::blocking`), manteniendo timeouts configurables (default `600_000` ms = `ApiConstants.REQUEST_TIMEOUT`) y TLS moderno (`rustls` o `native-tls`).
Consequences: Las fachadas públicas en `rust/app` serán `async` en su API principal y podrán ofrecer variantes bloqueantes tras el `lift` bajo `--features blocking`.

## ADR-003: Serialización JSON (`serde` / `serde_json` equivalente a Gson)
Status: accepted (2026-11-29)
Context: `JsonUtilImpl` configura `GsonBuilder().setFieldNamingPolicy(FieldNamingPolicy.LOWER_CASE_WITH_UNDERSCORES)`. Por defecto, Gson omite campos `null` al serializar y deserializa campos faltantes como `null`/default.
Decision: Usar `serde` + `serde_json` con `#[serde(rename_all = "snake_case")]` (y `#[serde(rename = "...")]` explícito donde Gson difiera de `snake_case`) y `#[serde(skip_serializing_if = "Option::is_none")]` en campos opcionales de request.
Consequences: Paridad byte-a-byte a nivel de estructura JSON con los payloads esperados por las APIs REST de Transbank (Webpay v1.2, Oneclick v1.2, Patpass v1).

## ADR-004: Manejo de errores y excepciones
Status: accepted (2026-11-29)
Context: Java lanza `TransbankException` (y subclases como `WebpayException`, `TransbankHttpApiException`, `TransactionCreateException`, etc.), `IllegalArgumentException` en `ValidationUtil`/`BaseTransaction`, e `IOException` en fallos de red/SSL.
Decision: Representar errores en Rust mediante `thiserror` (`TransbankError`) preservando variante tipada, `status_code` HTTP (cuando aplique) y el mensaje exacto del original; en los límites JNI de `rust-anything` convertir a `Err("FullyQualifiedOrTypeName: message")`. Prohibido `unwrap`/`expect`/`panic!` en rutas de error.
Consequences: Todas las rutas de error Java tienen representación explícita en `Result<T, E>` verificable por `rust-anything gate`.

## ADR-005: Semántica de strings y validaciones (`ValidationUtil`)
Status: accepted (2026-11-29)
Context: `ValidationUtil` usa `String.length()` (unidades UTF-16) y `String.trim()` (recorta caracteres `<= '\u0020'`). Rust `str::len()` mide bytes UTF-8 y `str::trim()` usa `char::is_whitespace()`.
Decision: En el port inicial con `rust-anything`, preservar exactamente la longitud UTF-16 (`str::encode_utf16().count()`) y el trim Java (`trim_matches(|c: char| c <= '\u{0020}')`) mediante helpers compartidos, manteniendo los mensajes de error exactos de `ValidationUtil`.
Consequences: Cero divergencias en casos borde con Unicode/emoji o caracteres de control durante `diff` y `gate`.

## ADR-006: Corrección de bugs conocidos en `MallTransactionCreateDetails`
Status: accepted (2026-11-29)
Context: En `src/main/java/cl/transbank/model/MallTransactionCreateDetails.java`: (1) `Detail::equals` (L112) compara `getCommerceCode().equals(another.getBuyOrder())` por error tipográfico; (2) `MallTransactionCreateDetails::remove` (L72) invoca `.remove(...)` sobre `Collections.unmodifiableList(detailList)`, lanzando `UnsupportedOperationException`.
Decision: Corregir ambos en Rust: `Detail` compara `commerce_code == other.commerce_code && buy_order == other.buy_order && amount == other.amount` (y usa `PartialEq`), y `remove` opera sobre el `Vec` interno retornando `bool`. Documentar en `known-diffs.jsonl` si un test de paridad toca estos métodos.
Consequences: El SDK Rust evita dos bugs latentes del SDK Java sin romper ningún flujo válido.

## ADR-007: Repositorio, licencia y toolchain local
Status: accepted (2026-11-29)
Context: El proyecto se desvinculó de `TransbankDevelopers/transbank-sdk-java` y apunta a `git@github.com:martin-araya/transbank-rust-sdk.git`. En este host hay OpenJDK 25, donde Maven requiere `-Dmaven.compiler.proc=full` para ejecutar Lombok.
Decision: Crate principal `transbank-rust-sdk`, licencia `BSD-3-Clause` (heredada de `LICENSE.md`), edition Rust `2021` (compatible con MSRV 1.80+ y `rustc 1.97.1`). Los comandos Maven de baseline/recording deben pasar `-Dmaven.compiler.proc=full`.
Consequences: Reproducibilidad garantizada tanto en pruebas Java (`mvn test -P no-gpg -Dmaven.compiler.proc=full`) como en Rust (`cargo test`).
