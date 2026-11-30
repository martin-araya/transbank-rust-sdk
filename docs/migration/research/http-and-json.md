# Investigación: HTTP (`HttpURLConnection`) y JSON (`Gson`) vs Rust (`reqwest` + `serde_json`)

## Fuentes primarias
- `src/main/java/cl/transbank/util/HttpUtilImpl.java`
- `src/main/java/cl/transbank/util/JsonUtilImpl.java`
- `src/main/java/cl/transbank/util/WebpayApiResource.java`
- `src/test/java/webpayplus/TestBase.java`

## Trampas semánticas detectadas
1. **Gson `FieldNamingPolicy.LOWER_CASE_WITH_UNDERSCORES`**:
   - Convierte `camelCase` a `snake_case` insertando `_` antes de cada mayúscula (ej. `buyOrder` -> `buy_order`, `tbkUser` -> `tbk_user`).
   - Gson por defecto **no serializa campos `null`**; en Rust usar `#[serde(skip_serializing_if = "Option::is_none")]` en requests opcionales.
   - Si una respuesta omite un campo opcional, Gson lo deja en `null`; en Rust debe ser `Option<T>` con `#[serde(default)]` donde aplique.
2. **Mapeo de errores HTTP en `HttpUtilImpl::handleResponse` (L222–254)**:
   - Si `! (200..300)`: intenta parsear el body como JSON Map y leer `"error_message"`. Si es `null` usa `"Unspecified message by Webpay API"`; si `responseBody == null` usa `"Could not obtain a response message from Webpay API"`. Lanza `TransbankHttpApiException(responseCode, errorMessage)`.
   - Si `200..300` y el body (tras `trim()`) **no** empieza con `[` y contiene clave `"error_message"` no nula: lanza `WebpayException(error_message)`.
   - Si la respuesta es `204 No Content` (como `Oneclick` `DELETE`), `Scanner` devuelve `null` (`responseBody == null`), lo cual devuelve `null` / `()` sin error.
3. **Headers y Content-Type en `HttpUtilImpl`**:
   - Para `POST`, `PUT`, `DELETE`: envía `Accept-Charset: UTF-8`, `Accept: application/json`, `Content-Type: application/json;charset=utf-8` y escribe body UTF-8 aunque `query` sea `null`? Nota: `WebpayApiResource.execute` pasa `request = null`, `jsonEncode(null)` en Gson devuelve `"null"`; en `PUT /transactions/{token}` envía `"null"` o body vacío según `HttpUtilImpl` (`gson.toJson(null)` = `"null"`). Verificar en tests qué espera Transbank/MockServer.
   - Redacción en logs: si el header es `Tbk-Api-Key-Secret` (case-insensitive), registrar `"NOT DISPLAYED BY SECURITY REASON"`.
4. **Timeouts**:
   - `ApiConstants.REQUEST_TIMEOUT = 600000` (600 segundos = 10 minutos) tanto para `connectTimeout` como para `readTimeout`.
