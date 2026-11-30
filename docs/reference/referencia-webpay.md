---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/webpay
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:20.979816Z'
content_hash: 50dc97aa27508cb284f2be2ebeee80b67cfe9a2dff51ae177e077e8013fb2eeb
breadcrumbs: []
parent: null
order: 1
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:20.979816+00:00'
---

# Webpay Plus <a id="webpay-plus"></a>

---

## Ambientes y Credenciales <a id="ambientes-y-credenciales"></a>

La API REST de Webpay está protegida para garantizar que solamente comercios autorizados por Transbank hagan uso de las operaciones disponibles. La seguridad esta implementada mediante los siguientes mecanismos:
- Canal seguro a través de TLSv1.2 para la comunicación del cliente con Webpay.
- Autenticación y autorización mediante el intercambio de headers `Tbk-Api-Key-Id` (código de comercio) y `Tbk-Api-Key-Secret` (llave secreta).

### Ambiente de Producción <a id="ambiente-de-produccion"></a>

Las URLs de endpoints de producción están alojados dentro de
[https://webpay3g.transbank.cl/](https://webpay3g.transbank.cl/).
```text
// Host: https://webpay3g.transbank.cl
```

```text
// Host: https://webpay3g.transbank.cl
```

```text
// Host: https://webpay3g.transbank.cl
```

```text
# Host: https://webpay3g.transbank.cl
```

```text
# Host: https://webpay3g.transbank.cl
```

```text
Host: https://webpay3g.transbank.cl
```

### Ambiente de Integración <a id="ambiente-de-integracion"></a>

Las URLs de endpoints de integración están alojados dentro de
[https://webpay3gint.transbank.cl/](https://webpay3gint.transbank.cl/).
```text
// Host: https://webpay3gint.transbank.cl
```

```text
// Host: https://webpay3gint.transbank.cl
```

```text
// Host: https://webpay3gint.transbank.cl
```

```text
# Host: https://webpay3gint.transbank.cl
```

```text
# Host: https://webpay3g.transbank.cl
```

```text
Host: https://webpay3gint.transbank.cl
```

Consulta [la documentación para conocer las tarjetas de prueba que funcionan en
el ambiente de integración](https://www.transbankdevelopers.cl/documentacion/como_empezar#ambientes).
### Credenciales del Comercio <a id="credenciales-del-comercio"></a>

```text
// Tbk-Api-Key-Id: Código de comercio
// Tbk-Api-Key-Secret: Llave secreta
// Content-Type: application/json
```

```text
// Tbk-Api-Key-Id: Código de comercio
// Tbk-Api-Key-Secret: Llave secreta
// Content-Type: application/json
```

```text
// Tbk-Api-Key-Id: Código de comercio
// Tbk-Api-Key-Secret: Llave secreta
// Content-Type: application/json
```

```text
# Tbk-Api-Key-Id: Código de comercio
# Tbk-Api-Key-Secret: Llave secreta
# Content-Type: application/json
```

```text
# Tbk-Api-Key-Id: Código de comercio
# Tbk-Api-Key-Secret: Llave secreta
# Content-Type: application/json
```

```text
Tbk-Api-Key-Id: Código de comercio
Tbk-Api-Key-Secret: Llave secreta
Content-Type: application/json
```

Todas las peticiones que hagas deben incluir el código de comercio y la llave
secreta entregada por Transbank, actuando ambas como las credenciales que autorizan
distintas operaciones.
### Códigos de comercio <a id="codigos-de-comercio"></a>

En la documentación puedes revisar [todos los códigos de comercio](https://www.transbankdevelopers.cl/documentacion/como_empezar#codigos-de-comercio) del ambiente de integración
>
> Los SDKs ya incluyen esos códigos de comercio y llaves secretas
que funcionan en el ambiente de integración, por lo que puedes obtener
rápidamente una configuración lista para hacer tus primeras pruebas en dicho
ambiente:

```text
WebpayPlus.Transaction tx = new WebpayPlus.Transaction(new WebpayOptions(IntegrationCommerceCodes.WEBPAY_PLUS, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
```

```text
use Transbank\Webpay\Options;
use Transbank\Webpay\WebpayPlus\Transaction;
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_INTEGRATION);
$transaction = new Transaction($option);
```

```text
var tx = new Transaction(new Options(IntegrationCommerceCodes.WEBPAY_PLUS, IntegrationApiKeys.WEBPAY, WebpayIntegrationType.Test));
```

```text
@tx = Transbank::Webpay::WebpayPlus::Transaction.new(::Transbank::Common::IntegrationCommerceCodes::WEBPAY_PLUS, ::Transbank::Common::IntegrationApiKeys::WEBPAY, :integration)
```

```text
tx = Transaction(WebpayOptions(IntegrationCommerceCodes.WEBPAY_PLUS, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
```

```text
const tx = new WebpayPlus.Transaction(

new Options(
IntegrationCommerceCodes.WEBPAY_PLUS,
IntegrationApiKeys.WEBPAY,
Environment.Integration)
);
```

```text
Tbk-Api-Key-Id: 597055555532
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
```

## Webpay Plus <a id="webpay-plus_1"></a>

Una transacción de autorización normal (o transacción normal), corresponde a
una solicitud de autorización financiera de un pago con tarjetas de crédito o
débito, en donde quién realiza el pago ingresa al sitio del comercio,
selecciona productos o servicio, y el ingreso asociado a los datos de la tarjeta
de crédito, débito o prepago lo realiza en forma segura en Webpay.
### Flujo en caso de éxito y abortar un pago <a id="flujo-en-caso-de-exito-y-abortar-un-pago"></a>

Revisa [la documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#flujo-en-caso-de-exito) de Webpay plus para revisar los diferentes flujos de pago posibles.
### Crear una transacción <a id="crear-una-transaccion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#crear-una-transaccion)
Permite inicializar una transacción en Webpay. Como respuesta a la invocación
se genera un token que representa en forma única una transacción.
Para crear una transacción basta llamar al método `Transaction.create()`
```text
WebpayPlus.Transaction transaction = WebpayPlus.Transaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusTransactionCreateResponse response = transaction.create(buyOrder, sessionId, amount, returnUrl);
```

```text
$transaction = Transaction::buildForIntegration($apiKey, $commerceCode);
$response = $transaction->create($buy_order, $session_id, $amount, $return_url);
```

```text
Transaction transaction = Transaction.buildForIntegration("commerceCode", "APIKey");
var response = transaction.Create(buyOrder, sessionId, amount, returnUrl);
```

```text
@transaction = Transbank::Webpay::WebpayPlus::Transaction.build_for_integration("commerceCode", "APIKey");
@resp = @transaction.create(
  buy_order: @buy_order,
  session_id: @session_id,
  amount: @amount,
  return_url: @return_url
);
```

```text
tx = Transaction.build_for_integration("commerceCode", "APIKey")
resp = tx.create(buy_order, session_id, amount, return_url)
```

```text
const transaction = WebpayPlus.Transaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.create(
  buyOrder,
  sessionId,
  amount,
  returnUrl
);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions

Tbk-Api-Key-Id: 597055555532
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
 "buy_order": "ordenCompra12345678",
 "session_id": "sesion1234557545",
 "amount": 10000,
 "return_url": "http://www.comercio.cl/webpay/retorno"
}
```

**Parámetros Transaction.create**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra de la tienda. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de com..."]
  c_1_0["session\_id * String *"]
  c_1_1["Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61"]
  c_2_0["amount * Decimal *"]
  c_2_1["Monto de la transacción. Máximo 2 decimales para USD. Largo máximo: 17"]
  c_3_0["return\_url * String *"]
  c_3_1["URL del comercio, a la cual Webpay redireccionará posterior al proceso de autorización. Largo máximo: 256"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra de la tienda. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.    Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| session\_id      * String * | Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61 |
| amount      * Decimal * | Monto de la transacción. Máximo 2 decimales para USD. Largo máximo: 17 |
| return\_url      * String * | URL del comercio, a la cual Webpay redireccionará posterior al proceso de autorización. Largo máximo: 256 |


**Respuesta Transaction.create**
```text
response.getUrl();
response.getToken();
```

```text
// Puedes obtener la URL y el token devuelo utilizando estos métodos del objeto de respuesta:

$response->getUrl();
$response->getToken();
```

```text
response.Url;
response.Token;
```

```text
response.url
response.token
```

```text
## Versión 3.x del SDK
response['url']
response['token']

## Versión 2.x del SDK
response.url
response.token
```

```text
response.url
response.token
```

```text
OK
Content-Type: application/json

{
 "token": "e9d555262db0f989e49d724b4db0b0af367cc415cde41f500a776550fc5fddd3",
 "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64."]
  c_1_0["url * String *"]
  c_1_1["URL de formulario de pago Webpay. Largo máximo: 255."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. |
| url      * String * | URL de formulario de pago Webpay. Largo máximo: 255. |


### Confirmar una transacción <a id="confirmar-una-transaccion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#confirmar-una-transaccion)
Permite confirmar y obtener el resultado de la transacción una vez que Webpay ha resuelto su autorización financiera.
Cuando el comercio retoma el control mediante `return_url` debes confirmar y obtener
el resultado de una transacción usando el método  `Transaction.commit()`.
```text
WebpayPlus.Transaction transaction = WebpayPlus.Transaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusTransactionCommitResponse response = transaction.commit(token);
```

```text
$transaction = Transaction::buildForIntegration($apiKey, $commerceCode);
$response = $transaction->commit($token);
```

```text
Transaction transaction = Transaction.buildForIntegration("commerceCode", "APIKey");
var response = transaction.Commit(token);
```

```text
@transaction = Transbank::Webpay::WebpayPlus::Transaction.build_for_integration("commerceCode", "APIKey");
@resp = @transaction.commit(token: @token);
```

```text
tx = Transaction.build_for_integration("commerceCode", "APIKey")
resp = tx.commit(token)
```

```text
const transaction = WebpayPlus.Transaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.commit(token);
```

```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}
Tbk-Api-Key-Id: 597055555532
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

**Parámetros Transaction.commit**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |


**Respuesta Transaction.commit**
```text
response.getVci();
response.getAmount();
response.getStatus();
response.getBuyOrder();
response.getSessionId();
response.getCardDetail().getCardNumber();
response.getAccountingDate();
response.getTransactionDate();
response.getAuthorizationCode();
response.getPaymentTypeCode();
response.getResponseCode();
response.getInstallmentsAmount();
response.getInstallmentsNumber();
response.getBalance();
```

```text
$response->getVci();
$response->getAmount();
$response->getStatus();
$response->getBuyOrder();
$response->getSessionId();
$response->getCardDetail();
$response->getAccountingDate();
$response->getTransactionDate();
$response->getAuthorizationCode();
$response->getPaymentTypeCode();
$response->getResponseCode();
$response->getInstallmentsAmount();
$response->getInstallmentsNumber();
$response->getBalance();
```

```text
response.Vci;
response.Amount;
response.Status;
response.BuyOrder;
response.SessionId;
response.CardDetail;
response.AccountingDate;
response.TransactionDate;
response.AuthorizationCode;
response.PaymentTypeCode;
response.ResponseCode;
response.InstallmentsAmount;
response.InstallmentsNumber;
response.Balance;
```

```text
response.vci
response.amount
response.status
response.buy_order
response.session_id
response.card_detail
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_amount
response.installments_number
response.balance
```

```text
## Versión 3.x del SDK
response['vci']
response['amount']
response['status']
response['buy_order']
response['session_id']
response['card_detail']
response['accounting_date']
response['transaction_date']
response['authorization_code']
response['payment_type_code']
response['response_code']
response['installments_amount']
response['installments_number']
response['balance']

## Versión 2.x del SDK
response.vci
response.amount
response.status
response.buy_order
response.session_id
response.card_detail
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_amount
response.installments_number
response.balance
```

```text
response.vci
response.amount
response.status
response.buy_order
response.session_id
response.card_detail
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_amount
response.installments_number
response.balance
```

```text
OK
Content-Type: application/json

{
  "vci": "TSY",
  "amount": 10000,
  "status": "AUTHORIZED",
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234557545",
  "card_detail": {
      "card_number": "6623"
  },
  "accounting_date": "0522",
  "transaction_date": "2019-05-22T16:41:21.063Z",
  "authorization_code": "1213",
  "payment_type_code": "VN",
  "response_code": 0,
  "installments_number": 0
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["vci * String *"]
  c_0_1["Resultado de la autenticación del tarjetahabiente. Algunos de ellos son: TSY - Autenticación Exitosa TSN - Autentica..."]
  c_1_0["amount * Decimal *"]
  c_1_1["Formato número entero para transacciones en peso y decimal para transacciones en dólares. Largo máximo: 17"]
  c_2_0["status * String *"]
  c_2_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_3_0["buy\_order * String *"]
  c_3_1["Orden de compra de la tienda indicado en `Transaction.create()`. Largo máximo: 26"]
  c_4_0["session\_id * String *"]
  c_4_1["Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61."]
  c_5_0["card\_detail * carddetails *"]
  c_5_1["Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente."]
  c_6_0["card\_detail.card\_number * String *"]
  c_6_1["4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19."]
  c_7_0["accounting\_date * String *"]
  c_7_1["Fecha de la autorización. Largo: 4, formato MMDD"]
  c_8_0["transaction\_date * String *"]
  c_8_1["Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ)"]
  c_9_0["authorization\_code * String *"]
  c_9_1["Código de autorización de la transacción Largo máximo: 6"]
  c_10_0["payment\_type\_code * String *"]
  c_10_1["Tipo de pago de la transacción. VD = Venta Débito. VN = Venta Normal. VC = Venta en cuotas. SI = 3 cuotas sin inter..."]
  c_11_0["response\_code * Number *"]
  c_11_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_12_0["installments\_amount * Number *"]
  c_12_1["Monto de las cuotas. Largo máximo: 17"]
  c_13_0["installments\_number * Number *"]
  c_13_1["Cantidad de cuotas. Largo máximo: 2"]
  c_14_0["balance * Number *"]
  c_14_1["Monto restante para un detalle anulado. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| vci      * String * | Resultado de la autenticación del tarjetahabiente. Algunos de ellos son:    TSY - Autenticación Exitosa   TSN - Autenticación Rechazada   NP - No Participa, sin autenticación   U3 - Falla conexión, Autenticación Rechazada   INV - Datos Inválidos   A - Intentó   CNP1 - Comercio no participa   EOP - Error operacional   BNA - BIN no adherido   ENA - Emisor no adherido      Para venta extranjera, estos son algunos de los códigos:   TSYS (Autenticación exitosa Sin fricción. Resultado autenticación: Autenticación Existosa)   TSAS (Intento, tarjeta no enrolada / emisor no disponible. Resultado autenticación: Autenticación Exitosa)   TSNS (Fallido, no autenticado, denegado / no permite intentos. Resultado autenticación: Autenticación denegada)   TSRS (Autenticación rechazada - sin fricción. Resultado autenticación: Autenticación rechazada)   TSUS (Autenticación no se pudo realizar por problema técnico u otro motivo. Resultado autenticación: Autenticación fallida)   TSCF (Autenticación con fricción (No aceptada por el comercio). Resultado autenticación: Autenticación incompleta)   TSYF (Autenticación exitosa con fricción. Resultado autenticación: Autenticación exitosa)   TSNF (No autenticado. Transacción denegada con fricción. Resultado autenticación: Autenticación denegada)   TSUF (Autenticación con fricción no se pudo realizar por problema técnico u otro. Resultado autenticación: Autenticación fallida)   NPC (Comercio no Participa. Resultado autenticación: Comercio/BIN no participa)   NPB (BIN no participa. Resultado autenticación: Comercio/BIN no participa)   NPCB (Comercio y BIN no participan. Resultado autenticación: Comercio/BIN no participa)   SPCB (Comercio y BIN sí participan. Resultado autenticación: Autorización incompleta)   Este campo es información adicional suplementaria al `responseCode` pero el comercio **no** debe validar este campo porque constantemente se agregan nuevos mecanismos de autenticación que se traducen en nuevos valores para este campo que no están necesariamente documentados. |
| amount      * Decimal * | Formato número entero para transacciones en peso y decimal para transacciones en dólares. Largo máximo: 17 |
| status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 64 |
| buy\_order      * String * | Orden de compra de la tienda indicado en `Transaction.create()`. Largo máximo: 26 |
| session\_id      * String * | Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61. |
| card\_detail      * carddetails * | Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente. |
| card\_detail.card\_number      * String * | 4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19. |
| accounting\_date      * String * | Fecha de la autorización. Largo: 4, formato MMDD |
| transaction\_date      * String * | Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ) |
| authorization\_code      * String * | Código de autorización de la transacción Largo máximo: 6 |
| payment\_type\_code       * String * | [Tipo de pago](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de la transacción.    VD = Venta Débito.    VN = Venta Normal.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés     VP = Venta Prepago. |
| response\_code      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| installments\_amount     * Number * | Monto de las cuotas. Largo máximo: 17 |
| installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |
| balance      * Number * | Monto restante para un detalle anulado. Largo máximo: 17 |


### Obtener estado de una transacción <a id="obtener-estado-de-una-transaccion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#obtener-estado-de-una-transaccion)
Esta operación permite obtener el estado de la transacción en cualquier momento. En condiciones normales es probable 
que no se requiera ejecutar, pero en caso de ocurrir un error inesperado permite conocer el estado y tomar las 
acciones que correspondan.
**Transaction.status()**
```text
WebpayPlus.Transaction transaction = WebpayPlus.Transaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusTransactionStatusResponse response = transaction.status(token);
```

```text
$transaction = Transaction::buildForIntegration($apiKey, $commerceCode);
$response = $transaction->status($token);
```

```text
using Transbank.Webpay.WebpayPlus;

Transaction transaction = Transaction.buildForIntegration("commerceCode", "APIKey");
var response = transaction.status(token);
```

```text
@transaction = Transbank::Webpay::WebpayPlus::Transaction.build_for_integration("commerceCode", "APIKey");
@resp = @transaction.status(token: @token);
```

```text
tx = Transaction.build_for_integration("commerceCode", "APIKey")
resp = tx.status(token)
```

```text
const transaction = WebpayPlus.Transaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.status(token);
```

```text
GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}
Tbk-Api-Key-Id: 597055555532
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

**Parámetros Transaction.status**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |


**Respuesta Transaction.status**
```text
response.getVci();
response.getAmount();
response.getStatus();
response.getBuyOrder();
response.getSessionId();
response.getCardDetail().getCardNumber();
response.getAccountingDate();
response.getTransactionDate();
response.getAuthorizationCode();
response.getPaymentTypeCode();
response.getResponseCode();
response.getInstallmentsAmount();
response.getInstallmentsNumber();
response.getBalance();
```

```text
$response->getVci();
$response->getAmount();
$response->getStatus();
$response->getBuyOrder();
$response->getSessionId();
$response->getCardDetail();
$response->getAccountingDate();
$response->getTransactionDate();
$response->getAuthorizationCode();
$response->getPaymentTypeCode();
$response->getResponseCode();
$response->getInstallmentsAmount();
$response->getInstallmentsNumber();
$response->getBalance();
```

```text
response.Vci;
response.Amount;
response.Status;
response.BuyOrder;
response.SessionId;
response.CardDetail;
response.AccountingDate;
response.TransactionDate;
response.AuthorizationCode;
response.PaymentTypeCode;
response.ResponseCode;
response.InstallmentsAmount;
response.InstallmentsNumber;
response.Balance;
```

```text
response.vci
response.amount
response.status
response.buy_order
response.session_id
response.card_detail
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_amount
response.installments_number
response.balance
```

```text
## Versión 3.x del SDK
response['vci']
response['amount']
response['status']
response['buy_order']
response['session_id']
response['card_detail']
response['accounting_date']
response['transaction_date']
response['authorization_code']
response['payment_type_code']
response['response_code']
response['installments_amount']
response['installments_number']
response['balance']

## Versión 2.x del SDK
response.vci
response.amount
response.status
response.buy_order
response.session_id
response.card_detail
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_amount
response.installments_number
response.balance
```

```text
response.vci
response.amount
response.status
response.buy_order
response.session_id
response.card_detail
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_amount
response.installments_number
response.balance
```

```text
OK
Content-Type: application/json

{
  "vci": "TSY",
  "amount": 10000,
  "status": "AUTHORIZED",
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234557545",
  "card_detail": {
      "card_number": "6623"
  },
  "accounting_date": "0522",
  "transaction_date": "2019-05-22T16:41:21.063Z",
  "authorization_code": "1213",
  "payment_type_code": "VN",
  "response_code": 0,
  "installments_number": 0
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["vci * String *"]
  c_0_1["Resultado de la autenticación del tarjetahabiente. Algunos de ellos son: TSY - Autenticación Exitosa TSN - Autentica..."]
  c_1_0["amount * Formato número entero para transacciones en peso y decimal para transacciones en dólares. *"]
  c_1_1["Monto de la transacción. Largo máximo: 17"]
  c_2_0["status * String *"]
  c_2_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_3_0["buy\_order * String *"]
  c_3_1["Orden de compra de la tienda indicado en `Transaction.create()`. Largo máximo: 26"]
  c_4_0["session\_id * String *"]
  c_4_1["Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61."]
  c_5_0["card\_detail * carddetails *"]
  c_5_1["Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente."]
  c_6_0["card\_detail.card\_number * String *"]
  c_6_1["4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19."]
  c_7_0["accounting\_date * String *"]
  c_7_1["Fecha de la autorización. Largo: 4, formato MMDD"]
  c_8_0["transaction\_date * String *"]
  c_8_1["Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ)"]
  c_9_0["authorization\_code * String *"]
  c_9_1["Código de autorización de la transacción Largo máximo: 6"]
  c_10_0["payment\_type\_code * String *"]
  c_10_1["Tipo de pago de la transacción. VD = Venta Débito. VN = Venta Normal. VC = Venta en cuotas. SI = 3 cuotas sin inter..."]
  c_11_0["response\_code * Number *"]
  c_11_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_12_0["installments\_amount * Number *"]
  c_12_1["Monto de las cuotas. Largo máximo: 17"]
  c_13_0["installments\_number * Number *"]
  c_13_1["Cantidad de cuotas. Largo máximo: 2"]
  c_14_0["balance * Number *"]
  c_14_1["Monto restante para un detalle anulado. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| vci      * String * | Resultado de la autenticación del tarjetahabiente. Algunos de ellos son:    TSY - Autenticación Exitosa   TSN - Autenticación Rechazada   NP - No Participa, sin autenticación   U3 - Falla conexión, Autenticación Rechazada   INV - Datos Inválidos   A - Intentó   CNP1 - Comercio no participa   EOP - Error operacional   BNA - BIN no adherido   ENA - Emisor no adherido      Para venta extranjera, estos son algunos de los códigos:   TSYS (Autenticación exitosa Sin fricción. Resultado autenticación: Autenticación Existosa)   TSAS (Intento, tarjeta no enrolada / emisor no disponible. Resultado autenticación: Autenticación Exitosa)   TSNS (Fallido, no autenticado, denegado / no permite intentos. Resultado autenticación: Autenticación denegada)   TSRS (Autenticación rechazada - sin fricción. Resultado autenticación: Autenticación rechazada)   TSUS (Autenticación no se pudo realizar por problema técnico u otro motivo. Resultado autenticación: Autenticación fallida)   TSCF (Autenticación con fricción (No aceptada por el comercio). Resultado autenticación: Autenticación incompleta)   TSYF (Autenticación exitosa con fricción. Resultado autenticación: Autenticación exitosa)   TSNF (No autenticado. Transacción denegada con fricción. Resultado autenticación: Autenticación denegada)   TSUF (Autenticación con fricción no se pudo realizar por problema técnico u otro. Resultado autenticación: Autenticación fallida)   NPC (Comercio no Participa. Resultado autenticación: Comercio/BIN no participa)   NPB (BIN no participa. Resultado autenticación: Comercio/BIN no participa)   NPCB (Comercio y BIN no participan. Resultado autenticación: Comercio/BIN no participa)   SPCB (Comercio y BIN sí participan. Resultado autenticación: Autorización incompleta)   Este campo es información adicional suplementaria al `responseCode` pero el comercio **no** debe validar este campo porque constantemente se agregan nuevos mecanismos de autenticación que se traducen en nuevos valores para este campo que no están necesariamente documentados. |
| amount      * Formato número entero para transacciones en peso y decimal para transacciones en dólares. * | Monto de la transacción. Largo máximo: 17 |
| status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 64 |
| buy\_order      * String * | Orden de compra de la tienda indicado en `Transaction.create()`. Largo máximo: 26 |
| session\_id      * String * | Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61. |
| card\_detail      * carddetails * | Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente. |
| card\_detail.card\_number      * String * | 4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19. |
| accounting\_date      * String * | Fecha de la autorización. Largo: 4, formato MMDD |
| transaction\_date      * String * | Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ) |
| authorization\_code      * String * | Código de autorización de la transacción Largo máximo: 6 |
| payment\_type\_code       * String * | [Tipo de pago](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de la transacción.    VD = Venta Débito.    VN = Venta Normal.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés     VP = Venta Prepago. |
| response\_code      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| installments\_amount     * Number * | Monto de las cuotas. Largo máximo: 17 |
| installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |
| balance      * Number * | Monto restante para un detalle anulado. Largo máximo: 17 |


### Reversar o Anular un pago <a id="reversar-o-anular-un-pago"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#reversar-o-anular-una-transaccion)
Para anular una transacción se debe invocar al método `Transaction.refund()`.
**Transaction.refund()**
>
> Los SDKs permiten indicar opcionalmente el código de comercio de la
transacción a anular, para soportar la anulación en comercios Webpay Plus
Mall. En comercios Webpay Plus, no es necesario especificar el código
de comercio pues se usa el indicado en la configuración.

```text
WebpayPlus.Transaction transaction = WebpayPlus.Transaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusTransactionRefundResponse response = transaction.refund(token, amount);
```

```text
$transaction = Transaction::buildForIntegration($apiKey, $commerceCode);
$response = $transaction->refund($token, $amount);
```

```text
Transaction transaction = Transaction.buildForIntegration("commerceCode", "APIKey");
var response = transaction.Refund(token, refundAmount);
```

```text
@transaction = Transbank::Webpay::WebpayPlus::Transaction.build_for_integration("commerceCode", "APIKey");
@resp = @transaction.refund(token: @token, amount: @amount);
```

```text
tx = Transaction.build_for_integration("commerceCode", "APIKey")
resp = tx.refund(token, amount)
```

```text
const transaction = WebpayPlus.Transaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.refund(token, amount);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds
Tbk-Api-Key-Id: 597055555532
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "amount": 1000
}
```

**Parámetros Transaction.refund**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["amount * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. *"]
  c_1_1["Monto que se desea anular o reversar de la transacción. Largo máximo: 17."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| amount      * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. * | Monto que se desea anular o reversar de la transacción. Largo máximo: 17. |


**Respuesta Transaction.refund**
En el caso de que la transacción corresponda a una Reversa solo se retorna el parámetro *type* (REVERSED).**
```text
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getBalance();
response.getNullifiedAmount();
response.getResponseCode();
response.getType();
```

```text
// Puedes obtener los datos de la respuesta usando cualquiera de estos métedos del objeto de respuesta:

$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getBalance();
$response->getNullifiedAmount();
$response->getResponseCode();
$response->getType();
```

```text
response.AuthorizationCode;
response.AuthorizationDate;
response.Balance;
response.NullifiedAmount;
response.ResponseCode;
response.Type;
```

```text
response.authorization_code;
response.authorization_date;
response.balance;
response.nullified_amount;
response.response_code;
response.type;
```

```text
## Versión 3.x del SDK
response['authorization_code']
response['authorization_date']
response['balance']
response['nullified_amount']
response['response_code']
response['type']

## Versión 2.x del SDK
response.authorization_code
response.authorization_date
response.balance
response.nullified_amount
response.response_code
response.type
```

```text
response.authorization_code
response.authorization_date
response.balance
response.nullified_amount
response.response_code
response.type
```

```text
OK
Content-Type: application/json
{
  "type": "NULLIFIED",
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "nullified_amount": 1000.00,
  "balance": 0.00,
  "response_code": 0
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["type * String *"]
  c_0_1["Tipo de reembolso (REVERSED o NULLIFIED). Si es REVERSED no se devolverán datos de la transacción (authorization code..."]
  c_1_0["authorization\_code * String *"]
  c_1_1["(Solo si es NULLIFIED) Código de autorización de la anulación. Largo máximo: 6"]
  c_2_0["authorization\_date * String *"]
  c_2_1["(Solo si es NULLIFIED) Fecha y hora de la autorización."]
  c_3_0["balance * Decimal *"]
  c_3_1["(Solo si es NULLIFIED) Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo..."]
  c_4_0["nullified\_amount * Decimal *"]
  c_4_1["(Solo si es NULLIFIED) Monto anulado. Largo máximo: 17"]
  c_5_0["response\_code * Number *"]
  c_5_1["(Solo si es NULLIFIED) Código de resultado de la reversa/anulacion. Si es exitoso es 0, de lo contrario la reversa/an..."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| type      * String * | Tipo de reembolso (REVERSED o NULLIFIED).  Si es REVERSED no se devolverán datos de la transacción (authorization code, etc). Largo máximo: 10 |
| authorization\_code      * String * | (Solo si es NULLIFIED) Código de autorización de la anulación. Largo máximo: 6 |
| authorization\_date      * String * | (Solo si es NULLIFIED) Fecha y hora de la autorización. |
| balance      * Decimal * | (Solo si es NULLIFIED) Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo: 17 |
| nullified\_amount      * Decimal * | (Solo si es NULLIFIED) Monto anulado. Largo máximo: 17 |
| response\_code     * Number * | (Solo si es NULLIFIED) Código de resultado de la reversa/anulacion. Si es exitoso es 0, de lo contrario la reversa/anulación no fue realizada Largo Máximo: 2 |


En caso de error pueden aparecer los siguientes códigos de error comunes para el método `Transaction.refund()`:
```mermaid
block-beta
columns 2
  h_0["<b>Código</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["304"]
  c_0_1["Validación de campos de entrada nulos"]
  c_1_0["245"]
  c_1_1["Código de comercio no existe"]
  c_2_0["22"]
  c_2_1["El comercio no se encuentra activo"]
  c_3_0["316"]
  c_3_1["El comercio indicado no corresponde al certificado o no es hijo del comercio MALL en caso de transacciones MALL"]
  c_4_0["308"]
  c_4_1["Operación no permitida"]
  c_5_0["274"]
  c_5_1["Transacción no encontrada"]
  c_6_0["16"]
  c_6_1["La transacción no permite anulación"]
  c_7_0["292"]
  c_7_1["La transacción no está autorizada"]
  c_8_0["284"]
  c_8_1["Periodo de anulación excedido"]
  c_9_0["310"]
  c_9_1["Transacción anulada previamente"]
  c_10_0["311"]
  c_10_1["Monto a anular excede el saldo disponible para anular"]
  c_11_0["312"]
  c_11_1["Error genérico para anulaciones"]
  c_12_0["315"]
  c_12_1["Error del autorizador"]
  c_13_0["53"]
  c_13_1["La transacción no permite anulación parcial de transacciones con cuotas"]
```

| Código | Descripción |
|---|---|
| 304 | Validación de campos de entrada nulos |
| 245 | Código de comercio no existe |
| 22 | El comercio no se encuentra activo |
| 316 | El comercio indicado no corresponde al certificado o no es hijo del comercio MALL en caso de transacciones MALL |
| 308 | Operación no permitida |
| 274 | Transacción no encontrada |
| 16 | La transacción no permite anulación |
| 292 | La transacción no está autorizada |
| 284 | Periodo de anulación excedido |
| 310 | Transacción anulada previamente |
| 311 | Monto a anular excede el saldo disponible para anular |
| 312 | Error genérico para anulaciones |
| 315 | Error del autorizador |
| 53 | La transacción no permite anulación parcial de transacciones con cuotas |


### Capturar una transacción <a id="capturar-una-transaccion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#capturar-una-transaccion)
Permite solicitar a Webpay la captura diferida de una transacción con
autorización y sin captura simultánea.
**Transaction.capture()**
```text
WebpayPlus.Transaction transaction = WebpayPlus.Transaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusTransactionCaptureResponse response = transaction.capture(token, buyOrder, authorizationCode, amount);
```

```text
use Transbank\Webpay\WebpayPlus\Transaction;

$transaction = Transaction::buildForIntegration($apiKey, $commerceCode);
$response = $transaction->capture($token, $buyOrder, $authCode, $amount);
```

```text
Transaction transaction = Transaction.buildForIntegration("commerceCode", "APIKey");
var response = transaction.capture(token, buyOrder, authorizationCode, amount);
```

```text
@transaction = Transbank::Webpay::WebpayPlus::Transaction.build_for_integration("commerceCode", "APIKey");
@resp = @transaction.capture(
  token: @token,
  buy_order: @buy_order,
  authorization_code: @auth_code,
  amount: @amount
);
```

```text
tx = Transaction.build_for_integration("commerceCode", "APIKey")
resp = tx.capture(
  token=token, buy_order=buy_order, authorization_code=authorization_code, capture_amount=amount
)
```

```text
const transaction = WebpayPlus.Transaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await tx.capture(
  token,
  buyOrder,
  authorizationCode,
  captureAmount
);
```

```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture
Tbk-Api-Key-Id: 597055555540
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "buy_order": "415034240",
  "authorization_code": "12345",
  "capture_amount": 1000
}
```

**Parámetros Transaction.capture**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["buy\_order * String *"]
  c_1_1["Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Núme..."]
  c_2_0["authorization\_code * String *"]
  c_2_1["Código de autorización de la transacción que se requiere capturar Largo máximo: 6."]
  c_3_0["capture\_amount * Decimal *"]
  c_3_1["Monto que se desea capturar. Largo máximo: 17."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| buy\_order      * String * | Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.    Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| authorization\_code      * String * | Código de autorización de la transacción que se requiere capturar Largo máximo: 6. |
| capture\_amount      * Decimal * | Monto que se desea capturar. Largo máximo: 17. |


**Respuesta Transaction.capture**
```text
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getCapturedAmount();
response.getResponseCode();
```

```text
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getCapturedAmount();
$response->getResponseCode();
```

```text
response.AuthorizationCode;
response.AuthorizationDate;
response.CapturedAmount;
response.ResponseCode;
```

```text
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
## Versión 3.x del SDK
response['authorization_code']
response['authorization_date']
response['captured_amount']
response['response_code']

## Versión 2.x del SDK
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
OK
Content-Type: application/json
{
  "token": "e074d38c628122c63e5c0986368ece22974d6fee1440617d85873b7b4efa48a3",
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "captured_amount": 1000,
  "response_code": 0
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo máximo: 64"]
  c_1_0["authorization\_code * String *"]
  c_1_1["Código de autorización de la captura diferida. Largo máximo: 6"]
  c_2_0["authorization\_date * String *"]
  c_2_1["Fecha y hora de la autorización."]
  c_3_0["captured\_amount * Decimal *"]
  c_3_1["Monto capturado. Largo máximo: 6"]
  c_4_0["response\_code * Number *"]
  c_4_1["Código de resultado de la captura. Si es exitoso es 0,de lo contrario la captura no fue realizada. Largo máximo: 2"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo máximo: 64 |
| authorization\_code      * String * | Código de autorización de la captura diferida. Largo máximo: 6 |
| authorization\_date      * String * | Fecha y hora de la autorización. |
| captured\_amount      * Decimal * | Monto capturado. Largo máximo: 6 |
| response\_code      * Number * | Código de resultado de la captura. Si es exitoso es 0,de lo contrario la captura no fue realizada. Largo máximo: 2 |


En caso de error pueden aparecer los siguientes códigos exclusivos del método
`Transaction.capture()`:
```mermaid
block-beta
columns 2
  h_0["<b>Código</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["304"]
  c_0_1["Validación de campos de entrada nulos"]
  c_1_0["245"]
  c_1_1["Código de comercio no existe"]
  c_2_0["22"]
  c_2_1["El comercio no se encuentra activo"]
  c_3_0["316"]
  c_3_1["El comercio indicado no corresponde al certificado o no es hijo del comercio Mall en caso de transacciones MALL"]
  c_4_0["308"]
  c_4_1["Operación no permitida"]
  c_5_0["274"]
  c_5_1["Transacción no encontrada"]
  c_6_0["16"]
  c_6_1["La transacción no es de captura diferida"]
  c_7_0["292"]
  c_7_1["La transacción no está autorizada"]
  c_8_0["284"]
  c_8_1["Periodo de captura excedido"]
  c_9_0["310"]
  c_9_1["Transacción reversada previamente"]
  c_10_0["309"]
  c_10_1["Transacción capturada previamente"]
  c_11_0["311"]
  c_11_1["Monto a capturar excede el monto autorizado"]
  c_12_0["315"]
  c_12_1["Error del autorizador"]
```

| Código | Descripción |
|---|---|
| 304 | Validación de campos de entrada nulos |
| 245 | Código de comercio no existe |
| 22 | El comercio no se encuentra activo |
| 316 | El comercio indicado no corresponde al certificado o no es hijo del comercio Mall en caso de transacciones MALL |
| 308 | Operación no permitida |
| 274 | Transacción no encontrada |
| 16 | La transacción no es de captura diferida |
| 292 | La transacción no está autorizada |
| 284 | Periodo de captura excedido |
| 310 | Transacción reversada previamente |
| 309 | Transacción capturada previamente |
| 311 | Monto a capturar excede el monto autorizado |
| 315 | Error del autorizador |


## Webpay Plus Mall <a id="webpay-plus-mall"></a>

Una transacción Mall Normal corresponde a una solicitud de autorización
financiera de un conjunto de pagos con tarjetas de crédito o débito, en donde
quién realiza el pago ingresa al sitio del comercio, selecciona productos o
servicios, y el ingreso asociado a los datos de la tarjeta de crédito o débito
lo realiza una única vez en forma segura en Webpay para el conjunto de pagos.
Cada pago tendrá su propio resultado, autorizado o rechazado.
Revisa más detalles sobre esta modalidad en [la documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#webpay-plus-mall)
### Crear una transacción mall <a id="crear-una-transaccion-mall"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#crear-una-transaccion-mall)
Para crear una transacción basta llamar al método `Transaction.create()`
**Transaction.create() Mall**
```text
WebpayPlus.MallTransaction mallTransaction = WebpayPlus.MallTransaction.buildForIntegration("commerceCode", "APIKey");
MallTransactionCreateDetails mallDetails = MallTransactionCreateDetails.build()
                .add(amountMallOne, commerceCodeStoreOne, buyOrderMallOne)
                .add(amountMallTwo, commerceCodeStoreTwo, buyOrderMallTwo);
final WebpayPlusMallTransactionCreateResponse response = mallTransaction.create(buyOrder, sessionId, returnUrl, mallDetails);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$transaction_details = [
  [
      "amount" => 10000,
      "commerce_code" => 'commerceCodeStoreOne',
      "buy_order" => "ordenCompraDetalle1234"
  ],
  [
      "amount" =>12000,
      "commerce_code" => 'commerceCodeStoreTwo',
      "buy_order" => "ordenCompraDetalle4321"
  ],
];
$response = $mallTransaction->create($buy_order, $session_id, $return_url, $transaction_details);
```

```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var transactionDetails = new List();
transactionDetails.Add(new TransactionDetail(
    amountMallOne,
    commerceCodeStoreOne,
    buyOrderMallOne
));
transactionDetails.Add(new TransactionDetail(
    amountMallTwo,
    commerceCodeStoreTwo,
    buyOrderMallTwo
));
var result = mallTransaction.Create(buyOrder, sessionId, returnUrl, transactionDetails);
```

```text
@mall_transaction = Transbank::Webpay::WebpayPlus::MallTransaction.build_for_integration("commerceCode", "APIKey");
@transaction_details = [
  {
      amount: 10000,
      commerce_code: "commerce_store_1",
      buy_order: "ordenCompraDetalle1234"
  },
  {
      amount: 12000,
      commerce_code: "commerce_store_2",
      buy_order: "ordenCompraDetalle4321"
  },
];
@resp = @mall_transaction.create(
  buy_order: @buy_order,
  session_id: @session_id,
  return_url: @return_url,
  details: @transaction_details
);
```

```text
mall_tx = MallTransaction.build_for_integration("commerceCode", "APIKey")
transaction_details = MallTransactionCreateDetails(
  amount_child_1, commerce_store_1, buy_order_child_1
).add(
  amount_child_2, commerce_store_2, buy_order_child_2
)
resp = mall_tx.create(
    buy_order=buy_order,
    session_id=session_id,
    return_url=return_url,
    details = transaction_details,
)
```

```text
const mallTransaction = WebpayPlus.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
let details = [
  new TransactionDetail(amount, commerceCodeStoreOne, buyOrder),
  new TransactionDetail(amount2, commerceCodeStoreTwo, buyOrder2),
];
const response = await mallTransaction.create(
  buyOrder,
  sessionId,
  returnUrl,
  details
);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions

Tbk-Api-Key-Id: 597055555535
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
 "buy_order": "ordenCompra12345678",
 "session_id": "sesion1234557545",
 "return_url": "http://www.comercio.cl/webpay/retorno",
 "details": [
     {
         "amount": 10000,
         "commerce_code": 597055555536,
         "buy_order": "ordenCompraDetalle1234"
     },
     {
        "amount": 12000,
        "commerce_code":  597055555537,
        "buy_order": "ordenCompraDetalle4321"
     },
 ]
}
```

**Parámetros Transaction.create Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Es el código único de la orden de compra generada por el comercio mall. Este número debe ser único para cada transa..."]
  c_1_0["session\_id * String *"]
  c_1_1["Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61"]
  c_2_0["return\_url * String *"]
  c_2_1["URL del comercio, a la cual Webpay redireccionará posterior al proceso de autorización Largo máximo: 256."]
  c_3_0["details * Array *"]
  c_3_1["Lista de objetos, uno por cada tienda diferente del mall que participa en la transacción."]
  c_4_0["details \(\).amount * Decimal *"]
  c_4_1["Monto de la transacción de una tienda del mall. Máximo 2 decimales para USD. Largo máximo: 10."]
  c_5_0["details \(\).commerce\_code *String *"]
  c_5_1["Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. ..."]
  c_6_0["details \(\).buy\_order * String *"]
  c_6_1["Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La ord..."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Es el código único de la orden de compra generada por el comercio mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| session\_id      * String * | Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61 |
| return\_url      * String * | URL del comercio, a la cual Webpay redireccionará posterior al proceso de autorización Largo máximo: 256. |
| details      * Array * | Lista de objetos, uno por cada tienda diferente del mall que participa en la transacción. |
| details \[\].amount      * Decimal * | Monto de la transacción de una tienda del mall. Máximo 2 decimales para USD. Largo máximo: 10. |
| details \[\].commerce\_code      *String * | Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. Largo: 12. |
| details \[\].buy\_order      * String * | Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.   Los caracteres con signos no están soportados, como los acentos o signos no especificados. |


**Respuesta Transaction.create() Mall**
```text
response.getToken();
response.getUrl();
```

```text
$response->getToken();
$response->getUrl();
```

```text
response.Token;
response.Url;
```

```text
response.token
response.url
```

```text
## Versión 3.x del SDK
response['token']
response['url']

## Versión 2.x del SDK
response.token
response.url
```

```text
response.token
response.url
```

```text
OK
Content-Type: application/json

{
 "token": "e9d555262db0f989e49d724b4db0b0af367cc415cde41f500a776550fc5fddd3",
 "url": "https://webpay3gint.transbank.cl/webpayserver/initTransaction"
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64."]
  c_1_0["url * String *"]
  c_1_1["URL de formulario de pago Webpay. Largo máximo: 256."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. |
| url      * String * | URL de formulario de pago Webpay. Largo máximo: 256. |


### Confirmar una transacción mall <a id="confirmar-una-transaccion-mall"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#confirmar-una-transaccion-mall)
Permite confirmar una tranascción y obtener el resultado de la transacción
una vez que Webpay ha resueltosu autorización financiera.
**Transaction.commit() Mall**
```text
WebpayPlus.MallTransaction mallTransaction = WebpayPlus.MallTransaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusMallTransactionCommitResponse response = mallTransaction.commit(token);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$response = $mallTransaction->commit($token);
```

```text
using Transbank.Webpay.WebpayPlus;

MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var response = mallTransaction.Commit(token);
```

```text
@mall_transaction = Transbank::Webpay::WebpayPlus::MallTransaction.build_for_integration("commerceCode", "APIKey");
@resp = @mall_transaction.commit(token: @token);
```

```text
mall_tx = MallTransaction.build_for_integration("commerceCode", "APIKey")
resp = mall_tx.commit(token)
```

```text
const mallTransaction = WebpayPlus.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await mallTransaction.commit(token);
```

```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}
Tbk-Api-Key-Id: 597055555535
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

**Parámetros Transaction.commit Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |


**Respuesta Transaction.commit Mall**
```text
response.getAccountingDate();
response.getBuyOrder();
final CardDetail cardDetail = response.getCardDetail();
cardDetail.getCardNumber();
response.getSessionId();
response.getTransactionDate();
response.getVci();
final List<Detail> details = response.getDetails();
for (Detail detail : details) {
    detail.getAmount();
    detail.getAuthorizationCode();
    detail.getBuyOrder();
    detail.getCommerceCode();
    detail.getInstallmentsNumber();
    detail.getPaymentTypeCode();
    detail.getResponseCode();
    detail.getStatus();
}
```

```text
$response->getAccountingDate();
$response->getBuyOrder();
$response->getCardDetail();
$response->getCardNumber(); // Solo en SDK 2.x
$response->getSessionId();
$response->getTransactionDate();
$response->getVci();
$details = $response->getDetails();
foreach($details as $detail){ // En SDk 2.x cada $detail es un Objeto TransactionDetails
    $detail->getAmount();
    $detail->getAuthorizationCode();
    $detail->getBuyOrder();
    $detail->getCommerceCode();
    $detail->getInstallmentsNumber();
    $detail->getPaymentTypeCode();
    $detail->getResponseCode();
    $detail->getStatus();
    $detail->isApproved(); // Solo en SDK 2.x - Indica si esta sub transacción puede ser considerada como aprobada

}
$response->isApproved(); // Solo en SDK 2.x - Devuelve true si al menos una de las subtransacciones fue autorizada.
```

```text
response.AccountingDate;
response.BuyOrder;
var cardDetail = response.CardDetail;
cardDetail.CardNumber;
response.SessionId;
response.TransactionDate;
response.Vci;
var details = response.Details;
foreach (var detail in details) {
    detail.Amount;
    detail.AuthorizationCode;
    detail.BuyOrder;
    detail.CommerceCode;
    detail.InstallmentsNumber;
    detail.PaymentTypeCode;
    detail.ResponseCode;
    detail.Status;
}
```

```text
response.accounting_date
response.buy_order
card_detail = response.card_detail
card_detail.card_number
response.session_id
response.transaction_date
response.vci
details = response.details
details.each do |detail|
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
end
```

```text
## Versión 3.x del SDK
response['accounting_date']
response['buy_order']
response['card_detail']
response['session_id']
response['transaction_date']
response['vci']

## Versión 2.x del SDK
response.accounting_date
response.buy_order
card_detail = response.card_detail
card_detail.card_number
response.session_id
response.transaction_date
response.vci
details = response.details
for detail in details:
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
```

```text
response.accounting_date
response.buy_order
cardDetail = response.card_detail
cardDetail.card_number
response.session_id
response.transaction_date
response.vci
details = response.details
details.forEach(detail => {
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
});
```

```text
OK
Content-Type: application/json

{
  "buy_order": "415034240",
  "card_detail": {
    "card_number": "6623"
  },
  "accounting_date": "0321",
  "transaction_date": "2019-03-21T15:43:48.523Z",
  "details": [
    {
      "amount": 10000,
      "status": "AUTHORIZED",
      "authorization_code": "1213",
      "payment_type_code": "VN",
      "response_code": 0,
      "installments_number": 0,
      "commerce_code": "597055555536",
      "buy_order": "505479072",
      "status": "AUTHORIZED"
  }]
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra del mall. Largo máximo: 26"]
  c_1_0["session\_id * String *"]
  c_1_1["Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61."]
  c_2_0["card\_detail * carddetails *"]
  c_2_1["Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente."]
  c_3_0["card\_detail.card\_number * String *"]
  c_3_1["4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19."]
  c_4_0["accouting\_date * String *"]
  c_4_1["Fecha de la autorización. Largo: 4, formato MMDD"]
  c_5_0["transaction\_date * String *"]
  c_5_1["Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ)"]
  c_6_0["vci * String *"]
  c_6_1["Resultado de la autenticación del tarjetahabiente. Algunos de ellos son: TSY - Autenticación Exitosa TSN - Autentica..."]
  c_7_0["details * Array *"]
  c_7_1["Lista con resultado de cada una de las transacciones enviados en `Transaction.create()`."]
  c_8_0["details \(\).authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción Largo máximo: 6"]
  c_9_0["details \(\).payment\_type\_code * String *"]
  c_9_1["Tipo de pago de la transacción. VD = Venta Débito. VN = Venta Normal. VC = Venta en cuotas. SI = 3 cuotas sin inter..."]
  c_10_0["details \(\).response\_code * Number *"]
  c_10_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_11_0["details \(\).amount * Formato número entero para transacciones en peso y decimal para transacciones en dólares. *"]
  c_11_1["Monto de la transacción. Largo máximo: 10"]
  c_12_0["details \(\).installments\_amount * Number *"]
  c_12_1["Monto de cada cuota. Largo máximo: 17"]
  c_13_0["details \(\).installments\_number * Number *"]
  c_13_1["Cantidad de cuotas. Largo máximo: 2"]
  c_14_0["details \(\).commerce\_code * String *"]
  c_14_1["Código comercio de la tienda. Largo: 12"]
  c_15_0["details \(\).buy\_order * String *"]
  c_15_1["Orden de compra de la tienda. Largo máximo: 26"]
  c_16_0["details \(\).status * String *"]
  c_16_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_17_0["details \(\).balance * Number *"]
  c_17_1["Monto restante para un detalle anulado. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra del mall. Largo máximo: 26 |
| session\_id      * String * | Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61. |
| card\_detail      * carddetails * | Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente. |
| card\_detail.card\_number      * String * | 4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19. |
| accouting\_date      * String * | Fecha de la autorización. Largo: 4, formato MMDD |
| transaction\_date      * String * | Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ) |
| vci      * String * | Resultado de la autenticación del tarjetahabiente. Algunos de ellos son:    TSY - Autenticación Exitosa   TSN - Autenticación Rechazada   NP - No Participa, sin autenticación   U3 - Falla conexión, Autenticación Rechazada   INV - Datos Inválidos   A - Intentó   CNP1 - Comercio no participa   EOP - Error operacional   BNA - BIN no adherido   ENA - Emisor no adherido      Para venta extranjera, estos son algunos de los códigos:   TSYS (Autenticación exitosa Sin fricción. Resultado autenticación: Autenticación Existosa)   TSAS (Intento, tarjeta no enrolada / emisor no disponible. Resultado autenticación: Autenticación Exitosa)   TSNS (Fallido, no autenticado, denegado / no permite intentos. Resultado autenticación: Autenticación denegada)   TSRS (Autenticación rechazada - sin fricción. Resultado autenticación: Autenticación rechazada)   TSUS (Autenticación no se pudo realizar por problema técnico u otro motivo. Resultado autenticación: Autenticación fallida)   TSCF (Autenticación con fricción (No aceptada por el comercio). Resultado autenticación: Autenticación incompleta)   TSYF (Autenticación exitosa con fricción. Resultado autenticación: Autenticación exitosa)   TSNF (No autenticado. Transacción denegada con fricción. Resultado autenticación: Autenticación denegada)   TSUF (Autenticación con fricción no se pudo realizar por problema técnico u otro. Resultado autenticación: Autenticación fallida)   NPC (Comercio no Participa. Resultado autenticación: Comercio/BIN no participa)   NPB (BIN no participa. Resultado autenticación: Comercio/BIN no participa)   NPCB (Comercio y BIN no participan. Resultado autenticación: Comercio/BIN no participa)   SPCB (Comercio y BIN sí participan. Resultado autenticación: Autorización incompleta)   Este campo es información adicional suplementaria al `responseCode` pero el comercio **no** debe validar este campo porque constantemente se agregan nuevos mecanismos de autenticación que se traducen en nuevos valores para este campo que no están necesariamente documentados. |
| details      * Array * | Lista con resultado de cada una de las transacciones enviados en `Transaction.create()`. |
| details \[\].authorization\_code      * String * | Código de autorización de la transacción Largo máximo: 6 |
| details \[\].payment\_type\_code       * String * | [Tipo de pago](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de la transacción.    VD = Venta Débito.    VN = Venta Normal.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés     VP = Venta Prepago. |
| details \[\].response\_code      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| details \[\].amount      * Formato número entero para transacciones en peso y decimal para transacciones en dólares. * | Monto de la transacción. Largo máximo: 10 |
| details \[\].installments\_amount      * Number * | Monto de cada cuota. Largo máximo: 17 |
| details \[\].installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |
| details \[\].commerce\_code      * String * | Código comercio de la tienda. Largo: 12 |
| details \[\].buy\_order      * String * | Orden de compra de la tienda. Largo máximo: 26 |
| details \[\].status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 26 |
| details \[\].balance     * Number * | Monto restante para un detalle anulado. Largo máximo: 17 |


### Obtener estado de una transacción mall <a id="obtener-estado-de-una-transaccion-mall"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#obtener-estado-de-una-transaccion-mall)
Esta operación permite obtener el estado de la transacción en cualquier momento. En condiciones normales es probable que no se requiera ejecutar, pero en caso de ocurrir un error inesperado permite conocer el estado y tomar las acciones que correspondan.
**Transaction.status() Mall**
Obtiene resultado de transacción a partir de un token.
```text
WebpayPlus.MallTransaction mallTransaction = WebpayPlus.MallTransaction.buildForIntegration("commerceCode", "APIKey");
final WebpayPlusMallTransactionStatusResponse response = mallTransaction.status(token);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$response = $mallTransaction->status($token);
```

```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var response = mallTransaction.Status(token);
```

```text
@mall_transaction = Transbank::Webpay::WebpayPlus::MallTransaction.build_for_integration("commerceCode", "APIKey");
@resp = @mall_transaction.status(token: @token);
```

```text
mall_tx = MallTransaction.build_for_integration("commerceCode", "APIKey")
resp = mall_tx.status(token)
```

```text
const mallTransaction = WebpayPlus.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await mallTransaction.status(token);
```

```text
GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}
Tbk-Api-Key-Id: 597055555535
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

**Parámetros Transaction.status Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |


**Respuesta Transaction.status Mall**
```text
response.getAccountingDate();
response.getBuyOrder();
final CardDetail cardDetail = response.getCardDetail();
cardDetail.getCardNumber();
response.getSessionId();
response.getTransactionDate();
response.getVci();
final List<Detail> details = response.getDetails();
for (Detail detail : details) {
    detail.getAmount();
    detail.getAuthorizationCode();
    detail.getBuyOrder();
    detail.getCommerceCode();
    detail.getInstallmentsNumber();
    detail.getPaymentTypeCode();
    detail.getResponseCode();
    detail.getStatus();
}
```

```text
$response->getAccountingDate();
$response->getBuyOrder();
$response->getCardDetail();
$response->getCardNumber(); // Solo en SDK 2.x
$response->getSessionId();
$response->getTransactionDate();
$response->getVci();
$details = $response->getDetails();
foreach($details as $detail){ // En SDk 2.x cada $detail es un Objeto TransactionDetails
    $detail->getAmount();
    $detail->getAuthorizationCode();
    $detail->getBuyOrder();
    $detail->getCommerceCode();
    $detail->getInstallmentsNumber();
    $detail->getPaymentTypeCode();
    $detail->getResponseCode();
    $detail->getStatus();
    $detail->isApproved(); // Solo en SDK 2.x - Indica si esta sub transacción puede ser considerada como aprobada

}
$response->isApproved(); // Solo en SDK 2.x - Devuelve true si al menos una de las subtransacciones fue autorizada.
```

```text
response.AccountingDate;
response.BuyOrder;
var cardDetail = response.CardDetail;
cardDetail.CardNumber;
response.SessionId;
response.TransactionDate;
response.Vci;
var details = response.Details;
foreach (var detail in details) {
    detail.Amount;
    detail.AuthorizationCode;
    detail.BuyOrder;
    detail.CommerceCode;
    detail.InstallmentsNumber;
    detail.PaymentTypeCode;
    detail.ResponseCode;
    detail.Status;
}
```

```text
response.accounting_date
response.buy_order
card_detail = response.card_detail
card_detail.card_number
response.session_id
response.transaction_date
response.vci
details = response.details
details.each do |detail|
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
end
```

```text
## Versión 3.x del SDK
response['accounting_date']
response['buy_order']
response['card_detail']
response['session_id']
response['transaction_date']
response['vci']

## Versión 2.x del SDK
response.accounting_date
response.buy_order
card_detail = response.card_detail
card_detail.card_number
response.session_id
response.transaction_date
response.vci
details = response.details
for detail in details:
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
```

```text
response.accounting_date
response.buy_order
cardDetail = response.card_detail
cardDetail.card_number
response.session_id
response.transaction_date
response.vci
details = response.details
details.forEach(detail => {
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
});
```

```text
OK
Content-Type: application/json
{
  "buy_order": "415034240",
  "card_detail": {
    "card_number": "6623"
  },
  "accounting_date": "0321",
  "transaction_date": "2019-03-21T15:43:48.523Z",
  "vci": "TSY",
  "details": [
    {
      "amount": 10000,
      "status": "AUTHORIZED",
      "authorization_code": "1213",
      "payment_type_code": "VN",
      "response_code": 0,
      "installments_number": 0,
      "commerce_code": "597055555536",
      "buy_order": "505479072",
      "status": "AUTHORIZED"
  }]
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra del mall. Largo máximo: 26"]
  c_1_0["session\_id * String *"]
  c_1_1["Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61."]
  c_2_0["card\_detail * carddetails *"]
  c_2_1["Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente."]
  c_3_0["card\_detail.card\_number * String *"]
  c_3_1["4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 16."]
  c_4_0["accouting\_date * String *"]
  c_4_1["Fecha de la autorización. Largo: 4, formato MMDD"]
  c_5_0["transaction\_date * String *"]
  c_5_1["Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ)"]
  c_6_0["vci * String *"]
  c_6_1["Resultado de la autenticación del tarjetahabiente. Algunos de ellos son: TSY - Autenticación Exitosa TSN - Autentica..."]
  c_7_0["details * Array *"]
  c_7_1["Lista con resultado de cada una de las transacciones enviados en `Transaction.create()`."]
  c_8_0["details \(\).authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción Largo máximo: 6"]
  c_9_0["details \(\).payment\_type\_code * String *"]
  c_9_1["Tipo de pago de la transacción. VD = Venta Débito. VN = Venta Normal. VC = Venta en cuotas. SI = 3 cuotas sin inter..."]
  c_10_0["details \(\).response\_code * Number *"]
  c_10_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_11_0["details \(\).amount * Formato número entero para transacciones en peso y decimal para transacciones en dólares. *"]
  c_11_1["Monto de la transacción. Largo máximo: 10"]
  c_12_0["details \(\).installments\_number * Number *"]
  c_12_1["Cantidad de cuotas. Largo máximo: 2"]
  c_13_0["details \(\).installments\_amount * Number *"]
  c_13_1["Monto de cada cuota. Largo máximo: 17"]
  c_14_0["details \(\).commerce\_code * String *"]
  c_14_1["Código comercio de la tienda. Largo: 12"]
  c_15_0["details \(\).buy\_order * String *"]
  c_15_1["Orden de compra de la tienda. Largo máximo: 26"]
  c_16_0["details \(\).status * String *"]
  c_16_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_17_0["details \(\).balance * Number *"]
  c_17_1["Monto restante para un detalle anulado. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra del mall. Largo máximo: 26 |
| session\_id      * String * | Identificador de sesión, el mismo enviado originalmente por el comercio en `Transaction.create()`. Largo máximo: 61. |
| card\_detail      * carddetails * | Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente. |
| card\_detail.card\_number      * String * | 4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 16. |
| accouting\_date      * String * | Fecha de la autorización. Largo: 4, formato MMDD |
| transaction\_date      * String * | Fecha y hora de la autorización. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ) |
| vci      * String * | Resultado de la autenticación del tarjetahabiente. Algunos de ellos son:    TSY - Autenticación Exitosa   TSN - Autenticación Rechazada   NP - No Participa, sin autenticación   U3 - Falla conexión, Autenticación Rechazada   INV - Datos Inválidos   A - Intentó   CNP1 - Comercio no participa   EOP - Error operacional   BNA - BIN no adherido   ENA - Emisor no adherido      Para venta extranjera, estos son algunos de los códigos:   TSYS (Autenticación exitosa Sin fricción. Resultado autenticación: Autenticación Existosa)   TSAS (Intento, tarjeta no enrolada / emisor no disponible. Resultado autenticación: Autenticación Exitosa)   TSNS (Fallido, no autenticado, denegado / no permite intentos. Resultado autenticación: Autenticación denegada)   TSRS (Autenticación rechazada - sin fricción. Resultado autenticación: Autenticación rechazada)   TSUS (Autenticación no se pudo realizar por problema técnico u otro motivo. Resultado autenticación: Autenticación fallida)   TSCF (Autenticación con fricción (No aceptada por el comercio). Resultado autenticación: Autenticación incompleta)   TSYF (Autenticación exitosa con fricción. Resultado autenticación: Autenticación exitosa)   TSNF (No autenticado. Transacción denegada con fricción. Resultado autenticación: Autenticación denegada)   TSUF (Autenticación con fricción no se pudo realizar por problema técnico u otro. Resultado autenticación: Autenticación fallida)   NPC (Comercio no Participa. Resultado autenticación: Comercio/BIN no participa)   NPB (BIN no participa. Resultado autenticación: Comercio/BIN no participa)   NPCB (Comercio y BIN no participan. Resultado autenticación: Comercio/BIN no participa)   SPCB (Comercio y BIN sí participan. Resultado autenticación: Autorización incompleta)   Este campo es información adicional suplementaria al `responseCode` pero el comercio **no** debe validar este campo porque constantemente se agregan nuevos mecanismos de autenticación que se traducen en nuevos valores para este campo que no están necesariamente documentados. |
| details      * Array * | Lista con resultado de cada una de las transacciones enviados en `Transaction.create()`. |
| details \[\].authorization\_code      * String * | Código de autorización de la transacción Largo máximo: 6 |
| details \[\].payment\_type\_code       * String * | [Tipo de pago](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de la transacción.    VD = Venta Débito.    VN = Venta Normal.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés     VP = Venta Prepago. |
| details \[\].response\_code      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| details \[\].amount      * Formato número entero para transacciones en peso y decimal para transacciones en dólares. * | Monto de la transacción. Largo máximo: 10 |
| details \[\].installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |
| details \[\].installments\_amount      * Number * | Monto de cada cuota. Largo máximo: 17 |
| details \[\].commerce\_code      * String * | Código comercio de la tienda. Largo: 12 |
| details \[\].buy\_order      * String * | Orden de compra de la tienda. Largo máximo: 26 |
| details \[\].status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 26 |
| details \[\].balance     * Number * | Monto restante para un detalle anulado. Largo máximo: 17 |


### Reversar o anular una transaccion mall <a id="reversar-o-anular-una-transaccion-mall"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#reversar-o-anular-una-transaccion-mall)
Este método permite a todo comercio habilitado reversar o anular una transacción
que fue generada en Webpay Plus Mall.
Para anular una transacción se debe invocar al método `Transaction.refund()`.
**Transaction.refund() Mall**
```text
  WebpayPlus.MallTransaction mallTransaction = WebpayPlus.MallTransaction.buildForIntegration("commerceCode", "APIKey");
  final WebpayPlusTransactionRefundResponse response = mallTransaction.refund(token, childBuyOrder, commerceCodeStoreOne, amount);
```

```text
  $mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
  $response = $mallTransaction->refund($token, $buy_order, $commerce_code, $amount);
```

```text
  MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
  var response = mallTransaction.Refund(token, buyOrder, commerceCode, amount);
```

```text
  @mall_transaction = Transbank::Webpay::WebpayPlus::MallTransaction.build_for_integration("commerceCode", "APIKey");
  @resp = @mall_transaction.refund(token: @token, buy_order: @child_buy_order, child_commerce_code: @commerce_store_1,  amount: @amount);
```

```text
  mall_tx = MallTransaction.build_for_integration("commerceCode", "APIKey")
  resp = mall_tx.refund(token, child_buy_order, commerce_store_1, amount)
```

```text
  const mallTransaction = WebpayPlus.MallTransaction.buildForIntegration(
    "commerceCode",
    "APIKey"
  );
  const response = await mallTransaction.refund(
    token,
    buyOrder,
    commerceCodeStoreOne,
    amount
  );
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds
Tbk-Api-Key-Id: 597055555535
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "commerce_code": "597055555536",
  "buy_order": "ordenCompra12345678",
  "amount": 1000
}
```

**Parámetros Transaction.refund Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["buy\_order * String *"]
  c_1_1["Orden de compra de la transacción que se requiere anular. Largo máximo: 26."]
  c_2_0["amount * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. *"]
  c_2_1["Monto que se desea anular o reversar de la transacción. Largo máximo: 17."]
  c_3_0["commerce\_code * Number *"]
  c_3_1["Código de comercio de la tienda mall que realizó la transacción. Largo: 12."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| buy\_order      * String * | Orden de compra de la transacción que se requiere anular. Largo máximo: 26. |
| amount      * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. * | Monto que se desea anular o reversar de la transacción. Largo máximo: 17. |
| commerce\_code      * Number * | Código de comercio de la tienda mall que realizó la transacción. Largo: 12. |


**Respuesta Transaction.refund Mall**
En el caso de que la transacción corresponda a una Reversa solo se retorna el parámetro *type* (REVERSED).**
```text
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getBalance();
response.getNullifiedAmount();
response.getResponseCode();
response.getType();
```

```text
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getBalance();
$response->getNullifiedAmount();
$response->getResponseCode();
$response->getType();
```

```text
response.AuthorizationCode;
response.AuthorizationDate;
response.Balance;
response.NullifiedAmount;
response.ResponseCode;
response.Type;
```

```text
response.authorization_code
response.authorization_date
response.balance
response.nullified_amount
response.response_code
response.type
```

```text
## Versión 3.x del SDK
response['authorization_code']
response['authorization_date']
response['balance']
response['nullified_amount']
response['response_code']
response['type']

## Versión 2.x del SDK
response.authorization_code
response.authorization_date
response.balance
response.nullified_amount
response.response_code
response.type
```

```text
  response.authorization_code
  response.authorization_date
  response.balance
  response.nullified_amount
  response.response_code
  response.type
```

```text
OK
Content-Type: application/json
{
  "type": "NULLIFIED",
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "nullified_amount": 1000.00,
  "balance": 0.00,
  "response_code": 0
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["type * String *"]
  c_0_1["Tipo de reembolso (REVERSED o NULLIFIED). Si es REVERSED no se devolverán datos de la transacción (authorization code..."]
  c_1_0["authorization\_code * String *"]
  c_1_1["(Solo si es NULLIFIED) Código de autorización de la anulación. Largo máximo: 6"]
  c_2_0["authorization\_date * String *"]
  c_2_1["(Solo si es NULLIFIED) Fecha y hora de la autorización."]
  c_3_0["balance * Decimal *"]
  c_3_1["(Solo si es NULLIFIED) Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo..."]
  c_4_0["nullified\_amount * Decimal *"]
  c_4_1["(Solo si es NULLIFIED) Monto anulado. Largo máximo: 17"]
  c_5_0["response\_code * Number *"]
  c_5_1["(Solo si es NULLIFIED) Código de resultado de la reversa/anulación. Si es exitoso es 0, de lo contrario la reversa/an..."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| type      * String * | Tipo de reembolso (REVERSED o NULLIFIED).  Si es REVERSED no se devolverán datos de la transacción (authorization code, etc). Largo máximo: 10 |
| authorization\_code      * String * | (Solo si es NULLIFIED) Código de autorización de la anulación. Largo máximo: 6 |
| authorization\_date      * String * | (Solo si es NULLIFIED) Fecha y hora de la autorización. |
| balance      * Decimal * | (Solo si es NULLIFIED) Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo: 17 |
| nullified\_amount      * Decimal * | (Solo si es NULLIFIED) Monto anulado. Largo máximo: 17 |
| response\_code     * Number * | (Solo si es NULLIFIED) Código de resultado de la reversa/anulación. Si es exitoso es 0, de lo contrario la reversa/anulación no fue realizada. Largo máximo: 2 |


En caso de error pueden aparecer los siguientes códigos de error comunes para el método `Transaction.refund()`:
```mermaid
block-beta
columns 2
  h_0["<b>Código</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["304"]
  c_0_1["Validación de campos de entrada nulos"]
  c_1_0["245"]
  c_1_1["Código de comercio no existe"]
  c_2_0["22"]
  c_2_1["El comercio no se encuentra activo"]
  c_3_0["316"]
  c_3_1["El comercio indicado no corresponde al certificado o no es hijo del comercio MALL en caso de transacciones MALL"]
  c_4_0["308"]
  c_4_1["Operación no permitida"]
  c_5_0["274"]
  c_5_1["Transacción no encontrada"]
  c_6_0["16"]
  c_6_1["La transacción no permite anulación"]
  c_7_0["292"]
  c_7_1["La transacción no está autorizada"]
  c_8_0["284"]
  c_8_1["Periodo de anulación excedido"]
  c_9_0["310"]
  c_9_1["Transacción anulada previamente"]
  c_10_0["311"]
  c_10_1["Monto a anular excede el saldo disponible para anular"]
  c_11_0["312"]
  c_11_1["Error genérico para anulaciones"]
  c_12_0["315"]
  c_12_1["Error del autorizador"]
  c_13_0["53"]
  c_13_1["La transacción no permite anulación parcial de transacciones con cuotas"]
```

| Código | Descripción |
|---|---|
| 304 | Validación de campos de entrada nulos |
| 245 | Código de comercio no existe |
| 22 | El comercio no se encuentra activo |
| 316 | El comercio indicado no corresponde al certificado o no es hijo del comercio MALL en caso de transacciones MALL |
| 308 | Operación no permitida |
| 274 | Transacción no encontrada |
| 16 | La transacción no permite anulación |
| 292 | La transacción no está autorizada |
| 284 | Periodo de anulación excedido |
| 310 | Transacción anulada previamente |
| 311 | Monto a anular excede el saldo disponible para anular |
| 312 | Error genérico para anulaciones |
| 315 | Error del autorizador |
| 53 | La transacción no permite anulación parcial de transacciones con cuotas |


### Capturar una transacción mall <a id="capturar-una-transaccion-mall"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/webpay-plus#capturar-una-transaccion-mall)
Permite solicitar a Webpay la captura diferida de una transacción con
autorización y sin captura simultánea.
**Transaction.capture()**
```text
  WebpayPlus.MallTransaction mallTransaction = WebpayPlus.MallTransaction.buildForIntegration("commerceCode", "APIKey");
  final WebpayPlusMallTransactionCaptureResponse response = mallTransaction.capture(token, commerceCodeStoreOne, childBuyOrder, authorizationCode, amount);
```

```text
  $mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
  $response = $mallTransaction->capture($commerceCodeStoreOne, $token, $buyOrder, $authorizationCode, $captureAmount);
```

```text
  MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
  var response = mallTransaction.Capture(token, commerceCodeStoreOne, buyOrder, authorizationCode, captureAmount);
```

```text
  @mall_transaction = Transbank::Webpay::WebpayPlus::MallTransaction.build_for_integration("commerceCode", "APIKey");
  @resp = @mall_transaction.capture(child_commerce_code: @commerce_store_1, token: @token, buy_order: @buy_order, authorization_code: @authorization_code, capture_amount: @capture_amount);
```

```text
  mall_tx = MallTransaction.build_for_integration("commerceCode", "APIKey")
  resp = mall_tx.capture(
    token=token, capture_amount=amount, commerce_code=commerce_store_1,
    buy_order=buy_order, authorization_code=authorization_code
  )
```

```text
  const mallTransaction = WebpayPlus.MallTransaction.buildForIntegration(
    "commerceCode",
    "APIKey"
  );
  const response = await mallTransaction.capture(
    token,
    commerceCodeStoreOne,
    buyOrder,
    authorizationCode,
    captureAmount
  );
```

```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture
Tbk-Api-Key-Id: 597055555581
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "commerce_code": "597055555582",
  "buy_order": "your_buy_order_here",
  "authorization_code": "your_authorization_code_here",
  "capture_amount": 1000
}
```

**Parámetros Transaction.capture**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["commerce\_code * Number *"]
  c_1_1["Tienda **hija** (no usar el código de comercio mall) que realizó la transacción. Largo: 12."]
  c_2_0["buy\_order * String*"]
  c_2_1["Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Núme..."]
  c_3_0["authorization\_code * String *"]
  c_3_1["Código de autorización de la transacción que se requiere capturar Largo máximo: 6."]
  c_4_0["capture\_amount * Decimal *"]
  c_4_1["Monto que se desea capturar. Largo máximo: 17."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| commerce\_code      * Number * | Tienda **hija** (no usar el código de comercio mall) que realizó la transacción. Largo: 12. |
| buy\_order      * String* | Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.    Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| authorization\_code      * String * | Código de autorización de la transacción que se requiere capturar Largo máximo: 6. |
| capture\_amount      * Decimal * | Monto que se desea capturar. Largo máximo: 17. |


**Respuesta Transaction.capture**
```text
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getCapturedAmount();
response.getResponseCode();
```

```text
$response->getAuthorizationCode();
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getCapturedAmount();
$response->getResponseCode();
```

```text
response.AuthorizationCode;
response.AuthorizationDate;
response.CapturedAmount;
response.ResponseCode;
```

```text
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
## Versión 3.x del SDK
response['authorization_code']
response['authorization_date']
response['captured_amount']
response['response_code']

## Versión 2.x del SDK
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
OK
Content-Type: application/json
{
  "token": "e074d38c628122c63e5c0986368ece22974d6fee1440617d85873b7b4efa48a3",
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "captured_amount": 1000,
  "response_code": 0
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo máximo: 64"]
  c_1_0["authorization\_code * String *"]
  c_1_1["Código de autorización de la captura diferida. Largo máximo: 6"]
  c_2_0["authorization\_date * String *"]
  c_2_1["Fecha y hora de la autorización."]
  c_3_0["captured\_amount * Decimal *"]
  c_3_1["Monto capturado. Largo máximo: 6"]
  c_4_0["response\_code * Number *"]
  c_4_1["Código de resultado de la captura. Si es exitoso es 0,de lo contrario la captura no fue realizada. Largo máximo: 2"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo máximo: 64 |
| authorization\_code      * String * | Código de autorización de la captura diferida. Largo máximo: 6 |
| authorization\_date      * String * | Fecha y hora de la autorización. |
| captured\_amount      * Decimal * | Monto capturado. Largo máximo: 6 |
| response\_code      * Number * | Código de resultado de la captura. Si es exitoso es 0,de lo contrario la captura no fue realizada. Largo máximo: 2 |


En caso de error pueden aparecer los siguientes códigos exclusivos del método
`Transaction.capture()`:
```mermaid
block-beta
columns 2
  h_0["<b>Código</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["304"]
  c_0_1["Validación de campos de entrada nulos"]
  c_1_0["245"]
  c_1_1["Código de comercio no existe"]
  c_2_0["22"]
  c_2_1["El comercio no se encuentra activo"]
  c_3_0["316"]
  c_3_1["El comercio indicado no corresponde al certificado o no es hijo del comercio Mall en caso de transacciones MALL"]
  c_4_0["308"]
  c_4_1["Operación no permitida"]
  c_5_0["274"]
  c_5_1["Transacción no encontrada"]
  c_6_0["16"]
  c_6_1["La transacción no es de captura diferida"]
  c_7_0["292"]
  c_7_1["La transacción no está autorizada"]
  c_8_0["284"]
  c_8_1["Periodo de captura excedido"]
  c_9_0["310"]
  c_9_1["Transacción reversada previamente"]
  c_10_0["309"]
  c_10_1["Transacción capturada previamente"]
  c_11_0["311"]
  c_11_1["Monto a capturar excede el monto autorizado"]
  c_12_0["315"]
  c_12_1["Error del autorizador"]
```

| Código | Descripción |
|---|---|
| 304 | Validación de campos de entrada nulos |
| 245 | Código de comercio no existe |
| 22 | El comercio no se encuentra activo |
| 316 | El comercio indicado no corresponde al certificado o no es hijo del comercio Mall en caso de transacciones MALL |
| 308 | Operación no permitida |
| 274 | Transacción no encontrada |
| 16 | La transacción no es de captura diferida |
| 292 | La transacción no está autorizada |
| 284 | Periodo de captura excedido |
| 310 | Transacción reversada previamente |
| 309 | Transacción capturada previamente |
| 311 | Monto a capturar excede el monto autorizado |
| 315 | Error del autorizador |


## Códigos y mensajes de error <a id="codigos-y-mensajes-de-error"></a>

Al realizar cualquier solicitud al API REST, además de los datos de respuesta, se incluirá uno de los siguientes códigos de estado de respuesta HTTP dependiendo del resultado obtenido:
### Solicitud exitosa <a id="solicitud-exitosa"></a>

Cuando la operación solicitada es ejecutada correctamente, se pueden recibir estos status HTTP:
```mermaid
block-beta
columns 2
  h_0["<b>Código de estado HTTP</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["200"]
  c_0_1["La operación se ha ejecutado exitosamente"]
  c_1_0["204"]
  c_1_1["La operación DELETE se ha ejecutado exitosamente"]
```

| Código de estado HTTP | Descripción |
|---|---|
| 200 | La operación se ha ejecutado exitosamente |
| 204 | La operación DELETE se ha ejecutado exitosamente |


**Códigos de error**
Todos los errores reportados por la API REST de Webpay despliegan un mensaje JSON con una descripción del error.
```text
{
  "error_message": "token is required"
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Código de estado HTTP</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["400"]
  c_0_1["El mensaje JSON es inválido. Puedes ser que no corresponda a un mensaje bien estructurado o que contenga un campo no ..."]
  c_1_0["401"]
  c_1_1["No autorizado. API Key y/o API Secret inválidos"]
  c_2_0["404"]
  c_2_1["La transacción no ha sido encontrada."]
  c_3_0["405"]
  c_3_1["Método no permitido."]
  c_4_0["406"]
  c_4_1["No fue posible procesar la respuesta en el formato que el cliente indica."]
  c_5_0["415"]
  c_5_1["Tipo de mensaje no permitido."]
  c_6_0["422"]
  c_6_1["El requerimiento no ha podido ser procesado ya sea por validaciones de datos o por lógica de negocios."]
  c_7_0["500"]
  c_7_1["Ha ocurrido un error inesperado."]
```

| Código de estado HTTP | Descripción |
|---|---|
| 400 | El mensaje JSON es inválido. Puedes ser que no corresponda a un mensaje bien estructurado o que contenga un campo no esperado. |
| 401 | No autorizado. API Key y/o API Secret inválidos |
| 404 | La transacción no ha sido encontrada. |
| 405 | Método no permitido. |
| 406 | No fue posible procesar la respuesta en el formato que el cliente indica. |
| 415 | Tipo de mensaje no permitido. |
| 422 | El requerimiento no ha podido ser procesado ya sea por validaciones de datos o por lógica de negocios. |
| 500 | Ha ocurrido un error inesperado. |


## Puesta en Producción <a id="puesta-en-produccion"></a>

Puedes revisar el proceso necesario para operar en el ambiente de producción en [la documentación](https://www.transbankdevelopers.cl/documentacion/como_empezar#puesta-en-produccion)
### Configuración SDK <a id="configuracion-sdk"></a>

Los SDK deben configurarse explícitamente para apuntar al ambiente que quieras
utilizar (producción / integración). Para esto puedes crear los objetos de 2 maneras:
- 
    Utilizar los métodos definidos para ello (`buildForIntegration` o `buildForProduction`).
  
- 
    Utilizar un objeto `Options` que contenga la configuración y pasarlo en el constructor de cada objeto.
  

Puede encontrar más información al respecto [en este link](https://www.transbankdevelopers.cl/documentacion/como_empezar#b-utilizando-los-sdk)
### Configuración para producción utilizando los SDK <a id="configuracion-para-produccion-utilizando-los-sdk"></a>

Si estas utilizando algún SDK oficial de Transbank, entonces debes seguir los siguientes pasos.
Revisa la [esta sección](https://www.transbankdevelopers.cl/documentacion/como_empezar#b-utilizando-los-sdk) de la documentación para ver el código necesario para configurar tu propio código de comercio y Api Key Secret.