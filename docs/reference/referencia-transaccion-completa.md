---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/transaccion-completa
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:30.376115Z'
content_hash: ae970ab45d5b42932d243868fabb9711688236d3a833da29129c82e46ceec8f1
breadcrumbs: []
parent: null
order: 3
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:30.376115+00:00'
---

# Transacción Completa <a id="transaccion-completa"></a>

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

```text
// Host: https://webpay3g.transbank.cl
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

```text
// Host: https://webpay3gint.transbank.cl
```

### Tarjetas y usuarios de prueba <a id="tarjetas-y-usuarios-de-prueba"></a>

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

```text
// Tbk-Api-Key-Id: Código de comercio
// Tbk-Api-Key-Secret: Llave secreta
// Content-Type: application/json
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
ambiente.

## Transacción Completa <a id="transaccion-completa_1"></a>

### Crear una Transacción Completa <a id="crear-una-transaccion-completa"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/transaccion-completa#crear-una-transaccion)
Para crear una transacción completa basta llamar al método `Transaction.create()`
**Transaction.create()**
Permite inicializar una transacción completa en Webpay. Como respuesta a la
invocación se genera un token que representa en forma única una transacción.
```text
FullTransaction tx = new FullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
FullTransactionCreateResponse response = tx.create(buyOrder, sessionId, amount, cvv, cardNumber, cardExpirationDate);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new Transaction($option);
$response = $transaction->create(
$buy_order,
$session_id,
$amount,
$cvv,
$card_number,
$card_expiration_date
);
```

```text
var tx = new FullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Create(
              buyOrder: buy_order,
              sessionId: session_id,
              amount: amount,
              cvv: cvv,
              cardNumber: card_number,
              cardExpirationDate: card_expiration_date);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@transaction = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
@resp = @transaction.create(buy_order: @buy_order, session_id: @session_id, amount: @amount, cvv: @cvv, card_number: @card_number, card_expiration_date: @card_expiration_date)
```

```text
tx = Transaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.create(
  buy_order: buy_order, session_id: session_id, amount: amount, cvv: cvv,
  card_number: card_number, card_expiration_date: card_expiration_date
)
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions

Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234564",
  "amount": 10000,
  "cvv": 123,
  "card_number": "4239000000000000",
  "card_expiration_date": "22/10"
}
```

```text
const tx = new TransaccionCompleta.Transaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const response = await tx.create(
  buyOrder,
  sessionId,
  amount,
  cvv,
  cardNumber,
  cardExpirationDate
);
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
  c_3_0["cvv * String *"]
  c_3_1["(Opcional) Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está físicamente ..."]
  c_4_0["card\_number * String *"]
  c_4_1["Número de tarjeta. Largo máximo: 16"]
  c_5_0["card\_expiration\_date * String *"]
  c_5_1["Fecha de expiración de la tarjeta con la que se realiza la transacción. Largo máximo: 5"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra de la tienda. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.   Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| session\_id      * String * | Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61 |
| amount      * Decimal * | Monto de la transacción. Máximo 2 decimales para USD. Largo máximo: 17 |
| cvv      * String * | (Opcional) Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está físicamente presente. Largo máximo: 4. No se debe enviar para comercios con la opción `` sin cvv `` habilitada. |
| card\_number      * String * | Número de tarjeta. Largo máximo: 16 |
| card\_expiration\_date      * String * | Fecha de expiración de la tarjeta con la que se realiza la transacción. Largo máximo: 5 |


**Respuesta Transaction.create**
```text
response.getToken();
```

```text
$response->getToken();
```

```text
response.Token;
```

```text
response.token
```

```text
## Versión 3.x del SDK
response['token']

## Versión 2.x del SDK
response.token
```

```text
OK
Content-Type: application/json

{
  "token": "e074d38c628122c63e5c0986368ece22974d6fee1440617d85873b7b4efa48a3",
}
```

```text
response.token
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. |


**Modalidad sin cvv**
Para modalidad del producto Transacción completa `` sin CVV ``, este campo **no** debe ser enviado.
```text
OK
Content-Type: application/json
{
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234564",
  "amount": 10000,
  "card_number": "4239000000000000",
  "card_expiration_date": "22/10"
}
```

### Consulta de cuotas <a id="consulta-de-cuotas"></a>

Para consultar el valor de las cuotas que pagará el tarjeta habiente en una
transacción completa, es necesario llamar al método `Transaction.installments()`
**Transaction.installments()**
Operación que permite obtener el monto de la cuota a partir del número de cuotas.
El id de la consulta que selecciona el tarjetahabiente debe ser informado en la
invocación de la confirmación.
```text
FullTransaction tx = new FullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final FullTransactionInstallmentResponse response = tx.installments(token, installmentsNumber);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new Transaction($option);
$response = $transaction->installments(
  $token,
  $installmentsNumber
);
```

```text
var tx = new FullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Installments(
                token,
                installments_number);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@transaction = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
@resp = @transaction.installments(token: @token, installments_number: @installments_number )
```

```text
tx = Transaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.installments(token=token, installments_number=installments_number)
```

```text
const tx = new TransaccionCompleta.Transaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const response = await tx.installments(token, installmentsNumber);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/installments

  Tbk-Api-Key-Id: 597055555530
  Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
  Content-Type: application/json

  {
    "installments_number": 10
  }
```

**Parámetros Transaction.installments**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["installments\_number * Number *"]
  c_1_1["Cantidad de cuotas. Largo máximo: 2"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |


**Respuesta Transaction.installments**
```text
response.getInstallmentsAmount();
response.getIdQueryInstallments();
DeferredPeriod deferredPeriod = response.getDeferredPeriods()[0];
deferredPeriod.getAmount();
deferredPeriod.getPeriod();
```

```text
$response->getInstallmentsAmount();
$response->getIdQueryInstallments();
$response->getDeferredPeriods();
```

```text
response.InstallmentsAmount;
respone.IdQueryInstallments;
response.DeferredPeriods;
```

```text
response.installments_amount
response.id_query_installments
response.deferred_periods
```

```text
## Versión 3.x del SDK
response['installments_amount']
response['id_query_installments']
response['deferred_periods']

## Versión 2.x del SDK
response.installments_amount
response.id_query_installments
response.deferred_periods
```

```text
response.installments_amount
response.id_query_installments
response.deferred_periods
```

Si el comercio no tiene configurado periodos diferidos, la respuesta de `deferred_periods` será `[]`:
```text
OK
Content-Type: application/json

{
  "installments_amount": 3334,
  "id_query_installments": 11,
  "deferred_periods": [
    {
      "amount": 1000,
      "period": 1
    }
  ]
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["installments\_amount * String *"]
  c_0_1["Monto de cada cuota. Largo: 17."]
  c_1_0["id\_query\_installments * String *"]
  c_1_1["Identificador de las cuotas. Largo: 19."]
  c_2_0["deferred\_periods * Array *"]
  c_2_1["Arreglo con periodos diferidos."]
  c_3_0["deferred\_periods \(\).amount * String *"]
  c_3_1["Monto. Largo: 17."]
  c_4_0["deferred\_periods \(\).period * String *"]
  c_4_1["Índice de periodo. Largo: 2."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| installments\_amount      * String * | Monto de cada cuota. Largo: 17. |
| id\_query\_installments      * String * | Identificador de las cuotas. Largo: 19. |
| deferred\_periods      * Array * | Arreglo con periodos diferidos. |
| deferred\_periods \[\].amount      * String * | Monto. Largo: 17. |
| deferred\_periods \[\].period      * String * | Índice de periodo. Largo: 2. |


### Confirmación de la transacción <a id="confirmacion-de-la-transaccion"></a>

Una vez iniciada la transacción y consultado el monto de las cuotas, puedes
confirmar y obtener el resultado de una transacción completa usando el metodo
`Transaction.commit()`.
**Transaction.commit()**
Operación que permite confirmar una transacción. Retorna el estado de la
transacción.
```text
  FullTransaction tx = new FullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
  final FullTransactionCommitResponse response = tx.commit(token, idQueryInstallments, deferredPeriodIndex, gracePeriod);
```

```text
  $option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
  $transaction = new Transaction($option);
  $response = $transaction->commit(
      $token,
      $idQueryInstallments,
      $deferredPeriodIndex,
      $gracePeriod
  );
```

```text
  var tx = new FullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
  var response = tx.Commit(token, idQueryInstallments, deferredPeriodsIndex, gracePeriods);
```

```text
  @options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
  @transaction = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
  @resp = @transaction.commit(
    token: @token,
    id_query_installments: @id_query_installments,
    deferred_period_index: @deferred_period_index,
    grace_period: @grace_period
  )
```

```text
  tx = Transaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
  resp = tx.commit(token=token,
                  id_query_installments=id_query_installments,
                  deferred_period_index=deferred_period_index,
                  grace_period=grace_period)
```

```text
  const tx = new TransaccionCompleta.Transaction(
    new Options(
      IntegrationCommerceCodes.TRANSACCION_COMPLETA,
      IntegrationApiKeys.WEBPAY,
      Environment.Integration
    )
  );
  const response = await tx.commit(
    token,
    idQueryInstallments,
    deferredPeriodIndex,
    gracePeriod
  );
```

```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}

Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "id_query_installments": 15,
  "deferred_period_index": 1,
  "grace_period": false
}
```

**Parámetros Transaction.commit**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["id\_query\_installments * Number *"]
  c_1_1["(Opcional) Identificador de cuota. Largo máximo: 19. Solo enviar si el pago es en cuotas"]
  c_2_0["deferred\_period\_index * Number *"]
  c_2_1["(Opcional) Cantidad de periodo diferido. Largo máximo: 2. Solo enviar si el pago es en cuotas"]
  c_3_0["grace\_period * Boolean *"]
  c_3_1["(Opcional) Indicador de periodo de gracia. Solo enviar si el pago es en cuotas"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| id\_query\_installments      * Number * | (Opcional) Identificador de cuota. Largo máximo: 19. Solo enviar si el pago es en cuotas |
| deferred\_period\_index      * Number * | (Opcional) Cantidad de periodo diferido. Largo máximo: 2. Solo enviar si el pago es en cuotas |
| grace\_period      * Boolean * | (Opcional) Indicador de periodo de gracia. Solo enviar si el pago es en cuotas |


**Respuesta Transaction.commit**
```text
response.getAccountingDate();
response.getAmount();
response.getAuthorizationCode();
response.getBuyOrder();
CardDetail cardDetail = response.getCardDetail();
cardDetail.getCardNumber();
response.getInstallmentsAmount();
response.getInstallmentsNumber();
response.getPaymentCodeType();
response.getResponseCode();
response.getSessionId();
response.getTransactionDate();
```

```text
$response->getAccountingDate();
$response->getAmount();
$response->getAuthorizationCode();
$response->getBuyOrder();
$cardDetail = $response->getCardDetail();
$cardDetail->getCardNumber();
$response->getInstallmentsAmount();
$response->getInstallmentsNumber();
$response->getPaymentCodeType();
$response->getResponseCode();
$response->getSessionId();
$response->getTransactionDate();
```

```text
response.AccountingDate;
response.Amount;
response.AuthorizationCoda;
response.BuyOrder;
var cardDetail = response.CardDetail;
cardDetail.CardNumber;
response.InstallmentsAmount;
response.InstallmentsNumber;
response.PaymentTypeCode;
response.ResponseCode;
response.SessionId;
response.Status;
response.TransactionDate;
```

```text
response.amount
response.status
response.buy_order
response.session_id
response.card_number
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_number
response.installments_amount
response.balance
```

```text
## Versión 3.x del SDK
response['amount']
response['status']
response['buy_order']
response['session_id']
response['card_number']
response['accounting_date']
response['transaction_date']
response['authorization_code']
response['payment_type_code']
response['response_code']
response['installments_number']
response['installments_amount']
response['balance']

## Versión 2.x del SDK
response.amount
response.status
response.buy_order
response.session_id
response.card_number
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_number
response.installments_amount
response.balance
```

```text
OK
Content-Type: application/json

{
  "amount": 10000,
  "status": "AUTHORIZED",
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234557545",
  "card_detail": {
    "card_number": "1234"
  },
  "accounting_date": "0320",
  "transaction_date": "2019-03-20T20:18:20Z",
  "authorization_code": "877550",
  "payment_type_code": "VN",
  "response_code": 0,
  "installments_number": 0,
  "installmentsAmount": 0
}
```

```text
response.amount
response.status
response.buy_order
response.session_id
response.card_number
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_number
response.installments_amount
response.balance
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["amount * Number *"]
  c_0_1["Monto de la transacción. Sólo en caso de dolar acepta dos decimales. Largo máximo: 17"]
  c_1_0["status * String *"]
  c_1_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_2_0["buy\_order * String *"]
  c_2_1["Número de orden de compra. Largo máximo: 26"]
  c_3_0["session\_id * String *"]
  c_3_1["ID de sesión de la compra. Largo máximo: 61"]
  c_4_0["card\_detail * cardDetail *"]
  c_4_1["Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente."]
  c_5_0["card\_detail.card\_number * String *"]
  c_5_1["Los últimos 4 dígitos de la tarjeta usada en la transacción. Largo máximo: 19"]
  c_6_0["accounting\_date * String *"]
  c_6_1["Fecha contable de la transacción en formato MMYY."]
  c_7_0["transaction\_date * ISO8601 *"]
  c_7_1["Fecha de la transacción."]
  c_8_0["authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción de pago. Largo máximo: 6"]
  c_9_0["payment\_type\_code * String *"]
  c_9_1["Indica el tipo de tarjeta utilizada. Largo máximo: 2 VD = Venta Débito. VN = Venta Normal. VP = Venta Prepago. VC = ..."]
  c_10_0["response\_code * Number *"]
  c_10_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_11_0["installments\_amount * Number *"]
  c_11_1["Monto de la cuota. Se envía solo si tiene valor cuota. * Largo máximo: 17 *"]
  c_12_0["installments\_number * Number *"]
  c_12_1["Número de cuotas de la transacción. *Largo máximo: 2 *"]
  c_13_0["prepaid\_balance * Number *"]
  c_13_1["Saldo de la tarjeta de prepago. Se envía solo si se informa saldo. * Largo máximo: 17 *"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| amount      * Number * | Monto de la transacción. Sólo en caso de dolar acepta dos decimales. Largo máximo: 17 |
| status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 64 |
| buy\_order      * String * | Número de orden de compra. Largo máximo: 26 |
| session\_id      * String * | ID de sesión de la compra. Largo máximo: 61 |
| card\_detail      * cardDetail * | Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente. |
| card\_detail.card\_number      * String * | Los últimos 4 dígitos de la tarjeta usada en la transacción. Largo máximo: 19 |
| accounting\_date      * String * | Fecha contable de la transacción en formato MMYY. |
| transaction\_date      * ISO8601 * | Fecha de la transacción. |
| authorization\_code      * String * | Código de autorización de la transacción de pago. Largo máximo: 6 |
| payment\_type\_code      * String * | Indica el tipo de tarjeta utilizada. Largo máximo: 2     VD = Venta Débito.     VN = Venta Normal.     VP = Venta Prepago.    VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés |
| response\_code      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| installments\_amount     * Number * | Monto de la cuota. Se envía solo si tiene valor cuota.     * Largo máximo: 17 * |
| installments\_number     * Number * | Número de cuotas de la transacción.     *Largo máximo: 2 * |
| prepaid\_balance     * Number * | Saldo de la tarjeta de prepago. Se envía solo si se informa saldo.     * Largo máximo: 17 * |


### Consultar estado de una transacción completa <a id="consultar-estado-de-una-transaccion-completa"></a>

Esta operación permite obtener el estado de la transacción en cualquier momento. En condiciones normales es probable que no se requiera ejecutar, pero en caso de ocurrir un error inesperado permite conocer el estado y tomar las acciones que correspondan.
**Transaction.status()**
Obtiene resultado de transacción a partir de un token.
```text
FullTransaction tx = new FullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final FullTransactionStatusResponse response = tx.status(token);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new Transaction($option);
$response = $transaction->status($token_ws);
```

```text
var tx = new FullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Status(token);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@transaction = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
@resp = @transaction.status(token: @token)
```

```text
tx = Transaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.status(token=token)
```

```text
const tx = new TransaccionCompleta.Transaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const response = await tx.status(token);
```

```text
GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}
Tbk-Api-Key-Id: 597055555530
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
response.getAccountingDate();
response.getAmount();
response.getAuthorizationCode();
response.getBuyOrder();
CardDetail cardDetail = response.getCardDetail();
cardDetail.getCardNumber();
response.getInstallmentsAmount();
response.getInstallmentsNumber();
response.getPaymentCodeType();
response.getResponseCode();
response.getSessionId();
response.getTransactionDate();
```

```text
$response->getAccountingDate();
$response->getAmount();
$response->getAuthorizationCode();
$response->getBuyOrder();
$cardDetail = $response->getCardDetail();
$cardDetail->getCardNumber();
$response->getInstallmentsAmount();
$response->getInstallmentsNumber();
$response->getPaymentCodeType();
$response->getResponseCode();
$response->getSessionId();
$response->getTransactionDate();
```

```text
response.AccountingDate;
response.Amount;
response.AuthorizationCoda;
response.BuyOrder;
var cardDetail = response.CardDetail;
cardDetail.CardNumber;
response.InstallmentsAmount;
response.InstallmentsNumber;
response.PaymentTypeCode;
response.ResponseCode;
response.SessionId;
response.Status;
response.TransactionDate;
```

```text
response.amount
response.status
response.buy_order
response.session_id
response.card_number
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_number
response.installments_amount
response.balance
```

```text
## Versión 3.x del SDK
response['amount']
response['status']
response['buy_order']
response['session_id']
response['card_number']
response['accounting_date']
response['transaction_date']
response['authorization_code']
response['payment_type_code']
response['response_code']
response['installments_number']
response['installments_amount']
response['balance']

## Versión 2.x del SDK
response.amount
response.status
response.buy_order
response.session_id
response.card_number
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_number
response.installments_amount
response.balance
```

```text
OK
Content-Type: application/json

{
  "amount": 10000,
  "status": "AUTHORIZED",
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234557545",
  "card_detail": {
    "card_number": "1234"
  },
  "accounting_date": "0320",
  "transaction_date": "2019-03-20T20:18:20Z",
  "authorization_code": "877550",
  "payment_type_code": "VN",
  "response_code": 0,
  "installments_number": 0
}
```

```text
response.amount
response.status
response.buy_order
response.session_id
response.card_number
response.accounting_date
response.transaction_date
response.authorization_code
response.payment_type_code
response.response_code
response.installments_number
response.installments_amount
response.balance
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["amount * Number *"]
  c_0_1["Monto de la transacción. Sólo en caso de dolar acepta dos decimales. Largo máximo: 17"]
  c_1_0["status * String *"]
  c_1_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_2_0["buy\_order * String *"]
  c_2_1["Número de orden de compra. Largo máximo: 26"]
  c_3_0["session\_id * String *"]
  c_3_1["ID de sesión de la compra. Largo máximo: 61"]
  c_4_0["card\_detail * cardDetail *"]
  c_4_1["Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente."]
  c_5_0["card\_detail.card\_number * String *"]
  c_5_1["Los últimos 4 dígitos de la tarjeta usada en la transacción. Largo máximo: 19"]
  c_6_0["accounting\_date * String *"]
  c_6_1["Fecha contable de la transacción."]
  c_7_0["transaction\_date * ISO8601 *"]
  c_7_1["Fecha de la transacción."]
  c_8_0["authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción de pago. Largo máximo: 6"]
  c_9_0["payment\_type\_code * String *"]
  c_9_1["Indica el tipo de tarjeta utilizada. Largo máximo: 2 VD = Venta Débito. VN = Venta Normal. VP = Venta Prepago. VC = ..."]
  c_10_0["response\_code * Number *"]
  c_10_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_11_0["installments\_number * Number *"]
  c_11_1["Número de cuotas de la transacción. Largo máximo: 2"]
  c_12_0["installments\_amount * Number *"]
  c_12_1["Monto de la cuota. Se envía solo si tiene valor cuota. * Largo máximo 17 *"]
  c_13_0["balance * Number *"]
  c_13_1["Monto restante. Largo máximo: 17. Este campo solo viene cuando la transacción fue anulada"]
  c_14_0["prepaid\_balance * Number *"]
  c_14_1["Saldo de la tarjeta de prepago. Se envía solo si se informa saldo. * Largo máximo: 17 *"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| amount      * Number * | Monto de la transacción. Sólo en caso de dolar acepta dos decimales. Largo máximo: 17 |
| status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 64 |
| buy\_order      * String * | Número de orden de compra. Largo máximo: 26 |
| session\_id      * String * | ID de sesión de la compra. Largo máximo: 61 |
| card\_detail      * cardDetail * | Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente. |
| card\_detail.card\_number      * String * | Los últimos 4 dígitos de la tarjeta usada en la transacción. Largo máximo: 19 |
| accounting\_date      * String * | Fecha contable de la transacción. |
| transaction\_date      * ISO8601 * | Fecha de la transacción. |
| authorization\_code      * String * | Código de autorización de la transacción de pago. Largo máximo: 6 |
| payment\_type\_code      * String * | Indica el tipo de tarjeta utilizada. Largo máximo: 2     VD = Venta Débito.     VN = Venta Normal.     VP = Venta Prepago.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés |
| response\_code      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| installments\_number     * Number * | Número de cuotas de la transacción. Largo máximo: 2 |
| installments\_amount     * Number * | Monto de la cuota. Se envía solo si tiene valor cuota.     * Largo máximo 17 * |
| balance     * Number * | Monto restante. Largo máximo: 17. Este campo solo viene cuando la transacción fue anulada |
| prepaid\_balance     * Number * | Saldo de la tarjeta de prepago. Se envía solo si se informa saldo.     * Largo máximo: 17 * |


### Reversar o Anular un pago Transacción Completa <a id="reversar-o-anular-un-pago-transaccion-completa"></a>

Puedes [leer más sobre la anulación en la información del
producto Webpay](https://www.transbankdevelopers.cl/producto/webpay#anulaciones) para conocer
más detalles y restricciones.
Para anular una transacción se debe invocar al método `Transaction.refund()`.
**Transaction.refund()**
Permite solicitar a Webpay la anulación de una transacción realizada previamente y que se encuentre vigente.
```text
FullTransaction tx = new FullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final FullTransactionRefundResponse response = tx.refund(token, amount);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new Transaction($option);
$response = $transaction->refund($token, $amount);
```

```text
var tx = new FullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Refund(token, amount);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@transaction = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
@resp = @transaction.refund(token: @token, amount: @amount)
```

```text
tx = Transaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.refund(token=token, amount=amount)
```

```text
const tx = new TransaccionCompleta.Transaction(
new Options(
IntegrationCommerceCodes.TRANSACCION_COMPLETA,
IntegrationApiKeys.WEBPAY,
Environment.Integration
)
);
const response = await tx.refund(token, amount);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds
Tbk-Api-Key-Id: 597055555530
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
response.getType();
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getNullifiedAmount();
response.getBalance();
response.getResponse();
```

```text
$response->getType();
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getNullifiedAmount();
$response->getBalance();
$response->getResponse();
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
response.type
response.authorization_code
response.authorization_date
response.nullified_amount
response.balance
response.response_code
```

```text
## Versión 3.x del SDK
response['type']
response['authorization_code']
response['authorization_date']
response['nullified_amount']
response['balance']
response['response_code']

## Versión 2.x del SDK
response.type
response.authorization_code
response.authorization_date
response.nullified_amount
response.balance
response.response_code
```

```text
OK
Content-Type: application/json
{
  "type": "NULLIFY",
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "nullified_amount": 1000.00,
  "balance": 0.00,
  "response_code": 0
}
```

```text
response.type
response.authorization_code
response.authorization_date
response.nullified_amount
response.balance
response.response_code
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["type * String *"]
  c_0_1["Tipo de reembolso (REVERSE. NULLIFY). Largo máximo: 10"]
  c_1_0["authorization\_code * String *"]
  c_1_1["Código de autorización de la anulación. Largo máximo: 6. Solo viene en caso de anulación."]
  c_2_0["authorization\_date * String *"]
  c_2_1["Fecha y hora de la autorización. Solo viene en caso de anulación."]
  c_3_0["nullified\_amount * Decimal *"]
  c_3_1["Monto anulado. Largo máximo: 17. Solo viene en caso de anulación."]
  c_4_0["balance * Decimal *"]
  c_4_1["Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo: 17. Solo viene en cas..."]
  c_5_0["response\_code * Number *"]
  c_5_1["Código de resultado de la anulación. Si es exitoso es 0, de lo contrario la anulación no fue realizada. Largo máximo:..."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| type      * String * | Tipo de reembolso (REVERSE. NULLIFY). Largo máximo: 10 |
| authorization\_code      * String * | Código de autorización de la anulación. Largo máximo: 6. Solo viene en caso de anulación. |
| authorization\_date      * String * | Fecha y hora de la autorización. Solo viene en caso de anulación. |
| nullified\_amount      * Decimal * | Monto anulado. Largo máximo: 17. Solo viene en caso de anulación. |
| balance      * Decimal * | Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo: 17. Solo viene en caso de anulación. |
| response\_code      * Number * | Código de resultado de la anulación. Si es exitoso es 0, de lo contrario la anulación no fue realizada. Largo máximo: 2. Solo viene en caso de anulación. |


## Captura Diferida <a id="captura-diferida"></a>

Los comercios que están configurados para operar con captura diferida deben ejecutar el método de captura para realizar el cargo al tarjetahabiente.
### Ejecutar captura diferida Transacción Completa <a id="ejecutar-captura-diferida-transaccion-completa"></a>

Puedes [leer más sobre la captura en la información del
producto Webpay](https://www.transbankdevelopers.cl/producto/webpay#autorizacion-y-captura)
para conocer más detalles y restricciones.
Para realizar esa captura explícita debe usarse el método `Transaction.capture()`
**Transaction.capture()**
Permite solicitar a Webpay la captura diferida de una transacción con
autorización y sin captura simultánea.
```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture
Tbk-Api-Key-Id: 597055555531
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "buy_order": "415034240",
  "authorization_code": "12345",
  "capture_amount": 1000
}
```

```text
FullTransaction tx = new FullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final FullTransactionCaptureResponse response = tx.capture(token, buyOrder, authorizationCode, captureAmount);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new Transaction($option);
$response = $transaction->capture($token, $buyOrder, $authorizationCode, $captureAmount);
```

```text
var tx = new FullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Capture(token, buyOrder, authorizationCode, captureAmount);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@transaction = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
@resp = @transaction.capture(
  token: @token,
  buy_order: @buy_order,
  authorization_code: @authorization_code,
  capture_amount: @capture_amount
)
```

```text
tx = Transaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.capture(token, buy_order, authorization_code, capture_amount)
```

```text
const tx = new TransaccionCompleta.Transaction(
new Options(
IntegrationCommerceCodes.TRANSACCION_COMPLETA,
IntegrationApiKeys.WEBPAY,
Environment.Integration
)
);
const response = await tx.capture(token, buyOrder, authorizationCode, amount);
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
OK
Content-Type: application/json
{
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "captured_amount": 1000,
  "response_code": 0
}
```

```text
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getCapturedAmount();
$response->getResponseCode();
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
response.token
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getCapturedAmount();
response.getResponseCode();
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["authorization\_code * String *"]
  c_0_1["Código de autorización de la captura diferida. Largo máximo: 6"]
  c_1_0["authorization\_date * String *"]
  c_1_1["Fecha y hora de la autorización."]
  c_2_0["captured\_amount * Decimal *"]
  c_2_1["Monto capturado. Largo máximo: 6"]
  c_3_0["response\_code * Number *"]
  c_3_1["Código de resultado de la captura. Si es exitoso es 0,de lo contrario la captura no fue realizada. Largo máximo: 2"]
```

| Nombre      * tipo * | Descripción |
|---|---|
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


## Transacción Completa Mall <a id="transaccion-completa-mall"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/transaccion-completa#)
### Crear una Transacción Completa Mall <a id="crear-una-transaccion-completa-mall"></a>

Para crear una Transacción Completa Mall basta llamar al método `Transaction.create()`
**Transaction.create() Completa Mall**
Permite inicializar una transacción Completa Mall en Webpay. Como respuesta a la
invocación se genera un token que representa en forma única una transacción.
```text
MallFullTransaction tx = new MallFullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
MallTransactionCreateDetails transactionDetails = MallTransactionCreateDetails.build()
  .add(amountMallOne, commerceCodeStoreOne, buyOrderMallOne, installmentsNumberMallOne)
  .add(amountMallTwo, commerceCodeStoreTwo, buyOrderMallTwo, installmentsNumberMallTwo);
MallFullTransactionCreateResponse response = tx.create(buyOrder, sessionId, cardNumber, cardExpirationDate, transactionDetails);
```

```text
$transaction_details = [
[
    'amount' => 10000,
    'commerce_code' => "commerceCodeStoreOne",
    'buy_order' => '123456789'
],
[
    'amount' => 12000,
    'commerce_code' => "commerceCodeStoreTwo",
    'buy_order' => '123456790'
],
];
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new MallTransaction($option);
$response = $transaction->create(
$buyOrder,
$sessionId,
$cardNumber,
$cardExpirationDate,
$transaction_details,
$cvv);
```

```text
var tx = new MallFullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var details = new List();
details.Add(new CreateDetails(amountMallOne, commerceCodeStoreOne, buyOrderMallOne));
details.Add(new CreateDetails(amountMallTwo, commerceCodeStoreTwo, buyOrderMallTwo));
var response = tx.Create(
    buyOrder: buy_order,
    sessionId: session_id,
    cardNumber: card_number,
    cardExpirationDate: card_expiration_date,
    details,
    cvv: cvv
);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@tx = Transbank::Webpay::TransaccionCompleta::Transaction.new(@options)
@resp = @tx.create(buy_order: @buy_order, session_id: @session_id, card_number: @card_number, card_expiration_date: @card_expiration_date, @details, cvv: @cvv)
```

```text
tx = MallTransaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
details = [
  {
      'commerce_code': 'commerce_store_1',
      'buy_order': '123456789',
      'amount': 10000
  },
  {
      'commerce_code': 'commerce_store_1',
      'buy_order': '123456790',
      'amount': 12000
  }
]
resp = tx.create(
  buy_order=buy_order,
  session_id=session_id,
  card_number=card_number,
  card_expiration_date=card_expiration_date,
  details=details,
  cvv=None
)
```

```text
const tx = new TransaccionCompleta.MallTransaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const details = [
  new TransactionDetail(amount, commerceCodeStoreOne, childBuyOrder),
  new TransactionDetail(amount2, commerceCodeStoreTwo, childBuyOrder2),
];
const response = await tx.create(
  parentBuyOrder,
  sessionId,
  cardNumber,
  cardExpirationDate,
  details,
  cvv
);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions

Tbk-Api-Key-Id: 597055555551
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "buy_order": "ordenCompra12345678",
  "session_id": "sesion1234564",
  "card_number": "4239000000000000",
  "cvv": 123,
  "card_expiration_date": "22/10",
  "details": [
    {
      "amount": 10000,
      "commerce_code": "597055555552",
      "buy_order": "123456789"
    },
    {
      "amount": 10000,
      "commerce_code": "597055555553",
      "buy_order": "123456790"
    }
  ]
}
```

**Parámetros Transaction.create Completa Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Es el código único de la orden de compra generada por el comercio mall. Este número debe ser único para cada transacc..."]
  c_1_0["session\_id * String *"]
  c_1_1["Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61"]
  c_2_0["card\_number * String *"]
  c_2_1["Número de la tarjeta con la que se debe hacer la transacción. Largo máximo: 19"]
  c_3_0["cvv * String *"]
  c_3_1["(Opcional) Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está físicamente ..."]
  c_4_0["card\_expiration\_date * String *"]
  c_4_1["Fecha de expiración de la tarjeta con la que se realiza la transacción. Largo máximo: 5"]
  c_5_0["details * Array *"]
  c_5_1["Lista de objetos, uno por cada tienda diferente del mall que participa en la transacción."]
  c_6_0["details \(\).amount * Decimal *"]
  c_6_1["Monto de la transacción de una tienda del mall. Máximo 2 decimales para USD. Largo máximo: 17."]
  c_7_0["details \(\).commerce\_code *String *"]
  c_7_1["Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. ..."]
  c_8_0["details \(\).buy\_order * String *"]
  c_8_1["Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden d..."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Es el código único de la orden de compra generada por el comercio mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| session\_id      * String * | Identificador de sesión, uso interno de comercio, este valor es devuelto al final de la transacción. Largo máximo: 61 |
| card\_number      * String * | Número de la tarjeta con la que se debe hacer la transacción. Largo máximo: 19 |
| cvv      * String * | (Opcional) Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está físicamente presente. Largo máximo: 4. No se debe enviar para comercios con la opción `` sin cvv `` habilitada. |
| card\_expiration\_date      * String * | Fecha de expiración de la tarjeta con la que se realiza la transacción. Largo máximo: 5 |
| details      * Array * | Lista de objetos, uno por cada tienda diferente del mall que participa en la transacción. |
| details \[\].amount      * Decimal * | Monto de la transacción de una tienda del mall. Máximo 2 decimales para USD. Largo máximo: 17. |
| details \[\].commerce\_code      *String * | Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. Largo: 12. |
| details \[\].buy\_order      * String * | Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |


**Respuesta Transaction.create Completa Mall**
```text
response.getToken();
```

```text
$response->getToken();
```

```text
response.Token;
```

```text
response.token
```

```text
## Versión 3.x del SDK
response['token']

## Versión 2.x del SDK
response.token
```

```text
OK
Content-Type: application/json

{
  "token": "e074d38c628122c63e5c0986368ece22974d6fee1440617d85873b7b4efa48a3",
}
```

```text
response.token
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token identificador de la transacción. Largo: 64."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token identificador de la transacción. Largo: 64. |


### Consulta de cuotas Completa Mall <a id="consulta-de-cuotas-completa-mall"></a>

Para consultar el valor de las cuotas que pagará el tarjeta habiente en cada transacción dentro transacción Completa Mall, es necesario llamar al método `Transaction.installments()`
**Transaction.installments() Completa Mall**
Operación que permite obtener el monto de la cuota a partir del número de cuotas.
El id de la consulta que selecciona el tarjetahabiente debe ser informado en la
invocación de la confirmación.
```text
  MallFullTransaction tx = new MallFullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
  MallFullTransactionInstallmentsDetails installmentsDetails =
    MallFullTransactionInstallmentsDetails.build().add(commerceCodeStoreOne, buyOrder, installmentsNumber);
  final MallFullTransactionInstallmentsResponse response = tx.installments(token, installmentsDetails);
```

```text
  $option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
  $transaction = new MallTransaction($option);
  $installments_details = [
      [
          'commerce_code' => 'commerceCodeStoreOne',
          'buy_order' => '123456789',
          'installments_number' => 2
      ],
      [
          'commerce_code' => 'commerceCodeStoreTwo',
          'buy_order' => '123456790',
          'installments_number' => 2
      ],
  ];
  $response = $transaction->installments($token, $installments_details);
```

```text
  var tx = new MallFullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
  var details = new List();
  details.Add(new CreateDetails(amountMallOne, commerceCodeStoreOne, buyOrderMallOne));
  details.Add(new CreateDetails(amountMallTwo, commerceCodeStoreTwo, buyOrderMallTwo));
  var response = tx.Installments(
    token, details
  );
```

```text
  @options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
  @tx = Transbank::Webpay::TransaccionCompleta::Transaction.new(options)
  @installment_details = [
    {
      commerce_code: 'commerce_store_1',
      buy_order: '123456789',
      installments_number: 2
    },
    {
      commerce_code: 'commerce_store_2',
      buy_order: '123456790',
      installments_number: 2
    },
  ]
  @resp = @tx.installments(token, installment_details)
```

```text
  tx = MallTransaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
  details = [
    {
      'commerce_code': 'commerce_store_1',
      'buy_order': '123456789',
      'installments_number': 2
    },
    {
      'commerce_code': 'commerce_store_2',
      'buy_order': '123456790',
      'installments_number': 2
    }
  ]
  resp = tx.installments(token=token, details=details)
```

```text
  const tx = new TransaccionCompleta.MallTransaction(
    new Options(
      IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL,
      IntegrationApiKeys.WEBPAY,
      Environment.Integration
    )
  );
  const details = [
    new InstallmentDetail(
      commerceCodeStoreOne,
      childBuyOrder,
      installmentsNumber
    ),
    new InstallmentDetail(
      commerceCodeStoreTwo,
      childBuyOrder2,
      installmentsNumber2
    ),
  ];
  const response = await tx.installments(token, details);
```

```text
POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/installments

  Tbk-Api-Key-Id: 597055555551
  Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
  Content-Type: application/json

  {
    "commerce_code": 597055555552,
    "buy_order": "123456789",
    "installments_number": 10
  }
```

**Parámetros Transaction.installments Completa Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["commerce\_code * String *"]
  c_1_1["Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. ..."]
  c_2_0["buy\_order * String *"]
  c_2_1["Orden de compra de la tienda del mall. Largo máximo: 26"]
  c_3_0["installments\_number * Number *"]
  c_3_1["Cantidad de cuotas. Largo máximo: 2"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| commerce\_code      * String * | Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. Largo: 12 |
| buy\_order      * String * | Orden de compra de la tienda del mall. Largo máximo: 26 |
| installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |


**Respuesta Transaction.installments Completa Mall**
```text
response.getInstallmentsAmount();
response.getIdQueryInstallments();
DeferredPeriod deferredPeriod = response.getDeferredPeriods()[0];
deferredPeriod.getAmount();
deferredPeriod.getPeriod();
```

```text
$firstResponse = $response[0];
$firstResponse->getInstallmentsAmount();
$firstResponse->getIdQueryInstallments();
$deferredPeriods = $firstResponse->getDeferredPeriods();
if (isset($deferredPeriods[0])) {
    $deferredPeriod = $deferredPeriods[0];
    $deferredPeriod->getAmount();
    $deferredPeriod->getPeriod();
}
```

```text
response.InstallmentsAmount;
response.IdQueryInstallments;
var deferredPeriod = response.DeferredPeriods[0];
deferredPeriod.Amount;
deferredPeriod.Period;
```

```text
response.installments_amount
response.id_query_installments
deferred_period = response.deferred_periods[0]
deferred_period.amount
deferred_period.period
```

```text
## Versión 3.x del SDK
response['installments_amount']
response['id_query_installments']
response['deferred_periods']

## Versión 2.x del SDK
response.installments_amount
response.id_query_installments
deferred_period = response.deferred_periods[0]
deferred_period.amount
deferred_period.period
```

```text
OK
Content-Type: application/json

{
  "installments_amount": 3334,
  "id_query_installments": 11,
  "deferred_periods": [
    {
      "amount": 1000,
      "period": 1
    }
  ]
}
```

```text
response.installment_amount
response.id_query_installment
deferred_period = response.deferred_periods[0]
deferred_period.amount
deferred_period.period
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["installments\_amount * String *"]
  c_0_1["Monto de cada cuota. Largo: 17."]
  c_1_0["id\_query\_installments * String *"]
  c_1_1["Identificador de las cuotas. Largo: 19."]
  c_2_0["deferred\_periods * Array *"]
  c_2_1["Arreglo con periodos diferidos."]
  c_3_0["deferred\_periods \(\).amount * String *"]
  c_3_1["Monto. Largo: 17."]
  c_4_0["deferred\_periods \(\).period * String *"]
  c_4_1["Índice de periodo. Largo: 2."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| installments\_amount      * String * | Monto de cada cuota. Largo: 17. |
| id\_query\_installments      * String * | Identificador de las cuotas. Largo: 19. |
| deferred\_periods      * Array * | Arreglo con periodos diferidos. |
| deferred\_periods \[\].amount      * String * | Monto. Largo: 17. |
| deferred\_periods \[\].period      * String * | Índice de periodo. Largo: 2. |


### Confirmación de la transacción Completa Mall <a id="confirmacion-de-la-transaccion-completa-mall"></a>

Una vez iniciada la transacción y consultado el monto de las cuotas por cada subtransacción, puedes confirmar y obtener el resultado de una transacción completa usando el metodo `Transaction.commit()`.
**Transaction.commit() Completa Mall**
Operación que permite confirmar una transacción. Retorna el estado de la
transacción.
```text
  MallFullTransaction tx = new MallFullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
  MallTransactionCommitDetails details = MallTransactionCommitDetails.build().add(
    commerceCodeStoreOne,buyOrder,idQueryInstallments,deferredPeriodIndex,gracePeriod
  );
  final MallFullTransactionCommitResponse response = tx.commit(token, details);
```

```text
  $option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
  $transaction = new MallTransaction($option);
  $details = [
      [
          'commerce_code' => 'commerceCodeStoreOne',
          'buy_order' => '123456789',
          'id_query_installments' => $firstInstallmentResponse->getIdQueryInstallments(),
          'deferred_period_index' => null,
          'grace_period' => false
      ],
      [
          'commerce_code' => 'commerceCodeStoreTwo',
          'buy_order' => '123456790',
          'id_query_installments' => $secondInstallmentResponse->getIdQueryInstallments(),
          'deferred_period_index' => null,
          'grace_period' => false
      ]
  ];
  $response = $transaction->commit($token, $details);
```

```text
  var tx = new MallFullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
  var transactionDetails = new List();
  transactionDetails.Add(new MallCommitDetails(
      commerceCodeStoreOne,
      buyOrderMallOne,
      idQueryInstallmentsOne,
      deferredPeriodIndexOne,
      gracePeriodOne
  ));
  transactionDetails.Add(new MallCommitDetails(
      commerceCodeStoreTwo,
      buyOrderMallTwo,
      idQueryInstallmentsTwo,
      deferredPeriodIndexTwo,
      gracePeriodTwo
  ));
  var response = tx.Commit(
    token, transactionDetails
  );
```

```text
  @options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
  @tx = Transbank::Webpay::TransaccionCompleta::Transaction.new(options)
  @details = [
    {
      commerce_code: 'commerce_store_1',
      buy_order: 'ordenCompra1234',
      id_query_installments: 12,
      deferred_period_index: 1,
      grace_period: false
    },
    {
      commerce_code: 'commerce_store_2',
      buy_order: 'ordenCompra12345',
      id_query_installments: 12,
      deferred_period_index: 1,
      grace_period: false
    }
  ]
  @resp = @tx.commit(token: token, details: details)
```

```text
  tx = MallTransaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
  details = [
    {
      "commerce_code": 'commerce_store_1',
      "buy_order": 'ordenCompra1234',
      "id_query_installments": 12,
      "deferred_period_index": 1,
      "grace_period": false
    },
    {
      "commerce_code": 'commerce_store_2',
      "buy_order": 'ordenCompra12345',
      "id_query_installments": 12,
      "deferred_period_index": 1,
      "grace_period": false
    }
  ]
  resp = tx.commit(
    token=token, details=details
  )
```

```text
  const tx = new TransaccionCompleta.MallTransaction(
    new Options(
      IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL,
      IntegrationApiKeys.WEBPAY,
      Environment.Integration
    )
  );
  let commitDetails = [
    new CommitDetail(commerceCodeStoreOne, childBuyOrder),
    new CommitDetail(commerceCodeStoreTwo, childBuyOrder2),
  ];
  const response = await tx.commit(token, commitDetails);
```

```text
  PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}

Tbk-Api-Key-Id: 597055555551
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "details": [
    {
      "commerce_code": 597055555552,
      "buy_order": "ordenCompra1234",
      "id_query_installments": 12,
      "deferred_period_index": 1,
      "grace_period": false
    }
  ]
}
```

```text
print_r($response);
//Transbank\TransaccionCompleta\Responses\MallTransactionCommitResponse Object
//(
//    [buyOrder] => buyOrder1
//    [cardDetail] => Array
//        (
//            [card_number] => 6623
//        )
//
//    [accountingDate] => 0414
//    [transactionDate] =>
//    [details] => Array
//        (
//            [0] => Array
//                (
//                    [amount] => 10000
//                    [status] => AUTHORIZED
//                    [authorization_code] => 1213
//                    [payment_type_code] => S2
//                    [response_code] => 0
//                    [installments_amount] => 5000
//                    [installments_number] => 2
//                    [commerce_code] => 597055555574
//                    [buy_order] => 123456789
//                )
//
//            [1] => Array
//                (
//                    [amount] => 12000
//                    [status] => AUTHORIZED
//                    [authorization_code] => 1213
//                    [payment_type_code] => S2
//                    [response_code] => 0
//                    [installments_amount] => 5000
//                    [installments_number] => 2
//                    [commerce_code] => 597055555575
//                    [buy_order] => 123456790
//                )
//
//        )
//
//)
```

**Parámetros Transaction.commit Completa Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["details * details *"]
  c_1_1["Listado con las transacciones mall."]
  c_2_0["commerce\_code * String *"]
  c_2_1["Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. ..."]
  c_3_0["buy\_order * String *"]
  c_3_1["Orden de compra de la tienda del mall. Largo máximo: 26"]
  c_4_0["id\_query\_installments * Number *"]
  c_4_1["(Opcional) Identificador de cuota. Largo máximo: 19. Solo enviar si el pago es en cuotas"]
  c_5_0["deferred\_period\_index * Number *"]
  c_5_1["(Opcional) Cantidad de periodo diferido. Largo máximo: 2. Solo enviar si el pago es en cuotas"]
  c_6_0["grace\_period * Boolean *"]
  c_6_1["(Opcional) Indicador de periodo de gracia. Solo enviar si el pago es en cuotas"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| details     * details * | Listado con las transacciones mall. |
| commerce\_code      * String * | Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. Largo máximo: 12 |
| buy\_order      * String * | Orden de compra de la tienda del mall. Largo máximo: 26 |
| id\_query\_installments      * Number * | (Opcional) Identificador de cuota. Largo máximo: 19. Solo enviar si el pago es en cuotas |
| deferred\_period\_index      * Number * | (Opcional) Cantidad de periodo diferido. Largo máximo: 2. Solo enviar si el pago es en cuotas |
| grace\_period      * Boolean * | (Opcional) Indicador de periodo de gracia. Solo enviar si el pago es en cuotas |


**Respuesta Transaction.commit Completa Mall**
```text
response.getBuyOrder();
response.getCardNumber();
response.getAccountingDate();
response.getTransactionDate();
Detail detail = response.getDetails()[0];
detail.getAuthorizationCode();
detail.getPaymentCodeType();
detail.getResponseCode();
detail.getInstallmentsAmount();
detail.getInstallmentsNumber();
detail.getAmount();
detail.getCommerceCode();
detail.getBuyOrder();
detail.getStatus();
detail.getBalance();
```

```text
$response->getBuyOrder();
$response->getCardNumber();
$response->getAccountingDate();
$response->getTransactionDate();
$detail = $response->getDetails()[0];
$detail->getAuthorizationCode();
$detail->getPaymentTypeCode();
$detail->getResponseCode();
$detail->getInstallmentsAmount();
$detail->getInstallmentsNumber();
$detail->getAmount();
$detail->getCommerceCode();
$detail->getBuyOrder();
$detail->getStatus();
```

```text
response.BuyOrder;
response.CardNumber;
response.AccountingDate;
response.TransactionDate;
detail = response.Details[0];
detail.AuthorizationCode;
detail.PaymentCodeType;
detail.ResponseCode;
detail.InstallmentsAmount;
detail.InstallmentsNumber;
detail.Amount;
detail.CommerceCode;
detail.BuyOrder;
detail.Status;
detail.Balance;
```

```text
response.buy_order
response.card_number
response.accounting_date
response.transaction_date
detail = response.details[0]
detail.authorization_code
detail.payment_code_type
detail.response_code
detail.installments_amount
detail.installments_number
detail.amount
detail.commerce_code
detail.buy_order
detail.status
detail.balance
```

```text
## Versión 3.x del SDK
response['buy_order']
response['card_number']
response['accounting_date']
response['transaction_date']
response['details']

## Versión 2.x del SDK
response.buy_order
response.card_number
response.accounting_date
response.transaction_date
detail = response.details[0]
detail.authorization_code
detail.payment_code_type
detail.response_code
detail.installments_amount
detail.installments_number
detail.amount
detail.commerce_code
detail.buy_order
detail.status
detail.balance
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
      "amount": 500,
      "status": "AUTHORIZED",
      "authorization_code": "1213",
      "payment_type_code": "VN",
      "response_code": 0,
      "installments_number": 0,
      "commerce_code": "597055555552",
      "buy_order": "505479072"
    }
  ]
}
```

```text
response.buy_order
response.card_number
response.accounting_date
response.transaction_date
detail = response.details[0]
detail.authorization_code
detail.payment_code_type
detail.response_code
detail.installments_amount
detail.installments_number
detail.amount
detail.commerce_code
detail.buy_order
detail.status
detail.balance
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra del mall. Largo máximo: 26"]
  c_1_0["card\_detail * carddetails *"]
  c_1_1["Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente."]
  c_2_0["card\_detail.card\_number * String *"]
  c_2_1["4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19."]
  c_3_0["accounting\_date * String *"]
  c_3_1["Fecha de la autorización. Largo: 4, formato MMYY"]
  c_4_0["transaction\_date * String *"]
  c_4_1["Fecha y hora de la autorización. formato: ISO8601"]
  c_5_0["details * Array *"]
  c_5_1["Lista con resultado de cada una de las transacciones enviadas."]
  c_6_0["details \(\).amount * Number *"]
  c_6_1["Monto de la transacción. Largo máximo: 17 * Acepta decimales en caso de ser operación en dolares *"]
  c_7_0["details \(\).status * String *"]
  c_7_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_8_0["details \(\).authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción Largo máximo: 6"]
  c_9_0["details \(\).payment\_type\_code * String *"]
  c_9_1["Tipo de pago de la transacción. VN = Venta Normal. VC = Venta en cuotas. SI = 3 cuotas sin interés. S2 = 2 cuotas s..."]
  c_10_0["details \(\).responseCode * Number *"]
  c_10_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_11_0["details \(\).installments\_number * Number *"]
  c_11_1["Cantidad de cuotas. Largo máximo: 2"]
  c_12_0["details \(\).installments\_amount * Number *"]
  c_12_1["Monto de cada cuota. Largo máximo: 17"]
  c_13_0["details \(\).commerce\_code * String *"]
  c_13_1["Código comercio de la tienda. Largo: 12"]
  c_14_0["details \(\).buy\_order * String *"]
  c_14_1["Orden de compra de la tienda. Largo máximo: 26"]
  c_15_0["prepaid\_balance * Number *"]
  c_15_1["Saldo de la tarjeta de prepago. Se envía solo si se informa saldo. * Largo máximo 17 *"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra del mall. Largo máximo: 26 |
| card\_detail      * carddetails * | Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente. |
| card\_detail.card\_number      * String * | 4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19. |
| accounting\_date      * String * | Fecha de la autorización. Largo: 4, formato MMYY |
| transaction\_date      * String * | Fecha y hora de la autorización. formato: ISO8601 |
| details      * Array * | Lista con resultado de cada una de las transacciones enviadas. |
| details \[\].amount      * Number * | Monto de la transacción. Largo máximo: 17     * Acepta decimales en caso de ser operación en dolares * |
| details \[\].status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 64 |
| details \[\].authorization\_code      * String * | Código de autorización de la transacción Largo máximo: 6 |
| details \[\].payment\_type\_code       * String * | [Tipo de pago](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de la transacción.    VN = Venta Normal.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés.     VD = Venta Débito.    VP = Venta Prepago. |
| details \[\].responseCode      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| details \[\].installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |
| details \[\].installments\_amount      * Number * | Monto de cada cuota. Largo máximo: 17 |
| details \[\].commerce\_code      * String * | Código comercio de la tienda. Largo: 12 |
| details \[\].buy\_order      * String * | Orden de compra de la tienda. Largo máximo: 26 |
| prepaid\_balance     * Number * | Saldo de la tarjeta de prepago. Se envía solo si se informa saldo.     * Largo máximo 17 * |


### Consultar estado de una Transacción Completa Mall <a id="consultar-estado-de-una-transaccion-completa-mall"></a>

Esta operación permite obtener el estado de la transacción Completa Mall en cualquier momento. En condiciones normales es probable que no se requiera ejecutar, pero en caso de ocurrir un error inesperado permite conocer el estado y tomar las acciones que correspondan.
**Transaction.status() Completa Mall**
Obtiene resultado de transacción a partir de un token.
```text
MallFullTransaction tx = new MallFullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final MallFullTransactionStatusResponse response = tx.status(tokenWs);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new MallTransaction($option);
$response = $transaction->status(token);
```

```text
var tx = new MallFullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Status(token);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@tx = Transbank::Webpay::TransaccionCompleta::Transaction.new(options)
@resp = @tx.status(token)
```

```text
tx = MallTransaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.status(token)
```

```text
const tx = new TransaccionCompleta.MallTransaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const response = await tx.status(token);
```

```text
  GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}
Tbk-Api-Key-Id: 597055555551
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

**Parámetros Transaction.status Completa Mall**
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


**Respuesta Transaction.status Completa Mall**
```text
response.getBuyOrder();
response.getCardNumber();
response.getAccountingDate();
response.getTransactionDate();
Detail detail = response.getDetails()[0];
detail.getAuthorizationCode();
detail.getPaymentCodeType();
detail.getResponseCode();
detail.getInstallmentsAmount();
detail.getInstallmentsNumber();
detail.getAmount();
detail.getCommerceCode();
detail.getBuyOrder();
detail.getStatus();
detail.getBalance();
```

```text
$response->getBuyOrder();
$response->getCardNumber();
$response->getAccountingDate();
$response->getTransactionDate();
$detail = $response->getDetails()[0];
$detail->getAuthorizationCode();
$detail->getPaymentTypeCode();
$detail->getResponseCode();
$detail->getInstallmentsAmount();
$detail->getInstallmentsNumber();
$detail->getAmount();
$detail->getCommerceCode();
$detail->getBuyOrder();
$detail->getStatus();
```

```text
response.BuyOrder;
response.CardNumber;
response.AccountingDate;
response.TransactionDate;
detail = response.Details[0];
detail.AuthorizationCode;
detail.PaymentCodeType;
detail.ResponseCode;
detail.InstallmentsAmount;
detail.InstallmentsNumber;
detail.Amount;
detail.CommerceCode;
detail.BuyOrder;
detail.Status;
detail.Balance;
```

```text
response.buy_order
response.card_number
response.accounting_date
response.transaction_date
detail = response.details[0]
detail.authorization_code
detail.payment_code_type
detail.response_code
detail.installments_amount
detail.installments_number
detail.amount
detail.commerce_code
detail.buy_order
detail.status
detail.balance
```

```text
## Versión 3.x del SDK
response['buy_order']
response['card_number']
response['accounting_date']
response['transaction_date']
response['details']

## Versión 2.x del SDK
response.buy_order
response.card_number
response.accounting_date
response.transaction_date
detail = response.details[0]
detail.authorization_code
detail.payment_code_type
detail.response_code
detail.installments_amount
detail.installments_number
detail.amount
detail.commerce_code
detail.buy_order
detail.status
detail.balance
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
      "amount": 500,
      "status": "AUTHORIZED",
      "authorization_code": "1213",
      "payment_type_code": "VN",
      "response_code": 0,
      "installments_number": 0,
      "commerce_code": "597055555552",
      "buy_order": "505479072"
    }
  ]
}
```

```text
response.buy_order
response.card_number
response.accounting_date
response.transaction_date
detail = response.details[0]
detail.authorization_code
detail.payment_code_type
detail.response_code
detail.installments_amount
detail.installments_number
detail.amount
detail.commerce_code
detail.buy_order
detail.status
detail.balance
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra del mall. Largo máximo: 26"]
  c_1_0["card\_detail * carddetails *"]
  c_1_1["Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente."]
  c_2_0["card\_detail.card\_number * String *"]
  c_2_1["4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19."]
  c_3_0["accouting\_date * String *"]
  c_3_1["Fecha de la autorización. Largo: 4, formato MMDD"]
  c_4_0["transaction\_date * String *"]
  c_4_1["Fecha y hora de la autorización. Largo: 6, formato: ISO8601"]
  c_5_0["details * Array *"]
  c_5_1["Lista con resultado de cada una de las transacciones enviadas."]
  c_6_0["details \(\).amount * Number *"]
  c_6_1["Monto de la transacción. Largo máximo: 17 * Acepta decimales en caso de ser operación en dolares *"]
  c_7_0["details \(\).status * String *"]
  c_7_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Lar..."]
  c_8_0["details \(\).authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción Largo máximo: 6"]
  c_9_0["details \(\).payment\_type\_code * String *"]
  c_9_1["Tipo de pago de la transacción. VN = Venta Normal. VC = Venta en cuotas. SI = 3 cuotas sin interés. S2 = 2 cuotas s..."]
  c_10_0["details \(\).responseCode * Number *"]
  c_10_1["Código de respuesta de la autorización. Valores posibles: 0 = Transacción aprobada Puedes revisar los códigos de r..."]
  c_11_0["details \(\).installments\_number * Number *"]
  c_11_1["Cantidad de cuotas. Largo máximo: 2"]
  c_12_0["details \(\).installments\_amount * Number *"]
  c_12_1["Monto de cada cuota. Largo máximo: 17"]
  c_13_0["details \(\).commerce\_code * String *"]
  c_13_1["Código comercio de la tienda. Largo: 12"]
  c_14_0["details \(\).buy\_order * String *"]
  c_14_1["Orden de compra de la tienda. Largo máximo: 26"]
  c_15_0["balance * Number *"]
  c_15_1["Monto restante para un detalle anulado. Largo máximo: 17"]
  c_16_0["prepaid\_balance * Number *"]
  c_16_1["Saldo de la tarjeta de prepago. Se envía solo si se informa saldo. * Largo máximo 17 *"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra del mall. Largo máximo: 26 |
| card\_detail      * carddetails * | Objeto que representa los datos de la tarjeta de crédito del tarjeta habiente. |
| card\_detail.card\_number      * String * | 4 últimos números de la tarjeta de crédito del tarjetahabiente. Largo máximo: 19. |
| accouting\_date      * String * | Fecha de la autorización. Largo: 4, formato MMDD |
| transaction\_date      * String * | Fecha y hora de la autorización. Largo: 6, formato: ISO8601 |
| details      * Array * | Lista con resultado de cada una de las transacciones enviadas. |
| details \[\].amount      * Number * | Monto de la transacción. Largo máximo: 17     * Acepta decimales en caso de ser operación en dolares * |
| details \[\].status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Largo máximo: 64 |
| details \[\].authorization\_code      * String * | Código de autorización de la transacción Largo máximo: 6 |
| details \[\].payment\_type\_code       * String * | [Tipo de pago](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de la transacción.    VN = Venta Normal.     VC = Venta en cuotas.     SI = 3 cuotas sin interés.     S2 = 2 cuotas sin interés.     NC = N Cuotas sin interés.     VD = Venta Débito.     VP = Venta Prepago. |
| details \[\].responseCode      * Number * | Código de respuesta de la autorización. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| details \[\].installments\_number      * Number * | Cantidad de cuotas. Largo máximo: 2 |
| details \[\].installments\_amount      * Number * | Monto de cada cuota. Largo máximo: 17 |
| details \[\].commerce\_code      * String * | Código comercio de la tienda. Largo: 12 |
| details \[\].buy\_order      * String * | Orden de compra de la tienda. Largo máximo: 26 |
| balance     * Number * | Monto restante para un detalle anulado. Largo máximo: 17 |
| prepaid\_balance     * Number * | Saldo de la tarjeta de prepago. Se envía solo si se informa saldo.     * Largo máximo 17 * |


### Anulación Transacción Completa Mall <a id="anulacion-transaccion-completa-mall"></a>

Permite generar el reembolso del total o parte del monto de una transacción completa.
Dependiendo de la siguiente lógica de negocio la invocación a esta operación generará una reversa o una anulación:
- Si se especifica un valor en el campo “amount” se ejecutará siempre una anulación.
- Si se supera el tiempo máximo para ejecutar una reversa se ejecutará una anulación.
- Si no se ha dado ninguno de los casos anteriores se ejecutará una reversa.

**Transaction.refund() Completa Mall**
Permite solicitar a Webpay la anulación de una transacción realizada previamente y que se encuentre vigente.
```text
MallFullTransaction tx = new MallFullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final MallFullTransactionRefundResponse response = tx.refund(token, buyOrder, commerceCodeStoreOne, amount);
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new MallTransaction($option);
$response = $transaction->refund(
  $token,
  $childBuyOrder,
  $commerceCodeStoreOne,
  $amount
);
```

```text
var tx = new MallFullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Refund(
  token,
  buyOrder,
  commerceCodeStoreOne,
  amount
);
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@tx = Transbank::Webpay::TransaccionCompleta::Transaction.new(options)
@resp = @tx.refund(
  token: token,
  buy_order: child_buy_order,
  commerce_code_child: commerce_store_1,
  amount: amount
)
```

```text
tx = MallTransaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.refund(token: token, child_buy_order: child_buy_order, child_commerce_code: commerce_store_1, amount: amount)
```

```text
const tx = new TransaccionCompleta.MallTransaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const response = await tx.refund(token, buyOrder, commerceCodeStoreOne, amount);
```

```text
  POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds
  Tbk-Api-Key-Id: 597055555551
  Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
  Content-Type: application/json

  {
    "buy_order": "415034240",
    "commerce_code": "597055555552",
    "amount": 1000
  }
```

**Parámetros Transaction.refund Completa Mall**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Token de la transacción. Largo: 64. (Se envía en la URL, no en el body)"]
  c_1_0["buy\_order * String *"]
  c_1_1["Orden de compra de la transacción que se requiere capturar. Largo máximo: 26."]
  c_2_0["commerce\_code * Number *"]
  c_2_1["Tienda hija que realizó la transacción. Largo: 12."]
  c_3_0["amount * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. *"]
  c_3_1["Monto que se desea anular o reversar de la transacción. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| buy\_order      * String * | Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. |
| commerce\_code      * Number * | Tienda hija que realizó la transacción. Largo: 12. |
| amount      * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. * | Monto que se desea anular o reversar de la transacción. Largo máximo: 17 |


**Respuesta Transaction.refund Completa Mall**
En el caso de que la transacción corresponda a una Reversa solo se retorna el parámetro *type* (REVERSED).**
```text
response.getType();
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getNullifiedAmount();
response.getBalance();
response.getResponseCode();
```

```text
$response->getType();
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getNullifiedAmount();
$response->getBalance();
$response->getResponseCode();
```

```text
response.Type;
response.AuthorizationCode;
response.AuthorizationDate;
response.NullifiedAmount;
response.Balance;
response.ResponseCode;
```

```text
response.type
response.authorization_code
response.authorization_date
response.nullified_amount
response.balance
response.response_code
```

```text
## Versión 3.x del SDK
response['type']
response['authorization_code']
response['authorization_date']
response['nullified_amount']
response['balance']
response['response_code']

## Versión 2.x del SDK
response.type
response.authorization_code
response.authorization_date
response.nullified_amount
response.balance
response.response_code
```

```text
OK
Content-Type: application/json
{
  "type": "NULLIFY",
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "nullified_amount": 1000.00,
  "balance": 0.00,
  "response_code": 0
}
```

```text
response.type
response.authorization_code
response.authorization_date
response.nullified_amount
response.balance
response.response_code
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["type * String *"]
  c_0_1["Tipo de reembolso (REVERSE o NULLIFY). Si es REVERSE no se devolverán datos de la transacción. Largo máximo: 10"]
  c_1_0["authorization\_code * String *"]
  c_1_1["Código de autorización de la anulación. Largo máximo: 6. Solo viene en caso de anulación."]
  c_2_0["authorization\_date * String *"]
  c_2_1["Fecha y hora de la autorización. Solo viene en caso de anulación."]
  c_3_0["nullified\_amount * Decimal *"]
  c_3_1["Monto anulado. Largo máximo: 17. Solo viene en caso de anulación."]
  c_4_0["balance * Decimal *"]
  c_4_1["Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo: 17. Solo viene en cas..."]
  c_5_0["response\_code * Number *"]
  c_5_1["Código del resultado del pago. Si es exitoso es 0, de lo contrario el pago no fue realizado. Largo máximo: 2. Solo vi..."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| type      * String * | Tipo de reembolso (REVERSE o NULLIFY). Si es REVERSE no se devolverán datos de la transacción. Largo máximo: 10 |
| authorization\_code      * String * | Código de autorización de la anulación. Largo máximo: 6. Solo viene en caso de anulación. |
| authorization\_date      * String * | Fecha y hora de la autorización. Solo viene en caso de anulación. |
| nullified\_amount      * Decimal * | Monto anulado. Largo máximo: 17. Solo viene en caso de anulación. |
| balance      * Decimal * | Saldo actualizado de la transacción (considera la venta menos el monto anulado). Largo máximo: 17. Solo viene en caso de anulación. |
| response\_code     * Number * | Código del resultado del pago. Si es exitoso es 0, de lo contrario el pago no fue realizado. Largo máximo: 2. Solo viene en caso de anulación. |


## Captura Diferida mall <a id="captura-diferida-mall"></a>

Los comercios que están configurados para operar con captura diferida deben ejecutar el método de captura para realizar el cargo al tarjetahabiente.
### Ejecutar captura diferida mall <a id="ejecutar-captura-diferida-mall"></a>

Puedes [leer más sobre la captura en la información del
producto Webpay](https://www.transbankdevelopers.cl/producto/webpay#autorizacion-y-captura)
para conocer más detalles y restricciones.
Para realizar esa captura explícita debe usarse el método `Transaction.capture()`
**Transaction.capture()**
>
> Los SDKs permiten indicar opcionalmente el código de comercio de la
transacción a capturar, para soportar la captura en comercios Webpay Plus
Mall o Transacción Completa Mall. En comercios sin modalidad Mall no es necesario especificar el código
de comercio, ya que se usa el indicado en la configuración.

```text
PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture
Tbk-Api-Key-Id: 597055555531
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "commerce_code": "597055555531",
  "buy_order": "415034240",
  "authorization_code": "12345",
  "capture_amount": 1000
}
```

```text
@options = Transbank::Webpay::Options.new("commerceCode", "APIKey", :integration)
@tx = Transbank::Webpay::TransaccionCompleta::Transaction.new(options)
@resp = @tx.capture(
  token: token,
  commerce_code: commerce_store_1,
  buy_order: buy_order,
  authorization_code: authorization_code,
  amount: capture_amount
)
```

```text
$option = new Options($apiKey, $commerceCode, Options::ENVIRONMENT_PRODUCTION);
$transaction = new MallTransaction($option);
$response = $transaction->capture($token, $commerceCodeStoreOne, $buyOrder, $authorizationCode, $captureAmount);
```

```text
const tx = new TransaccionCompleta.MallTransaction(
  new Options(
    IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL,
    IntegrationApiKeys.WEBPAY,
    Environment.Integration
  )
);
const response = await tx.capture(
  token,
  commerceCodeStoreOne,
  childBuyOrder,
  authorizationCode,
  captureAmount
);
```

```text
var tx = new MallFullTransaction(new Options(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
var response = tx.Capture(
  token,
  commerceCodeStoreOne,
  buyOrder,
  authorizationCode,
  captureAmount
);
```

```text
tx = MallTransaction(WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA_MALL, IntegrationApiKeys.WEBPAY, IntegrationType.TEST))
resp = tx.capture(token, commerce_store_1, child_buy_order, authorization_code, capture_amount)
```

```text
MallFullTransaction tx = new MallFullTransaction(new WebpayOptions(IntegrationCommerceCodes.TRANSACCION_COMPLETA, IntegrationApiKeys.WEBPAY, IntegrationType.TEST));
final MallFullTransactionCaptureResponse response = tx.capture(token, commerceCodeStoreOne, buyOrder, authorizationCode, captureAmount);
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
  c_1_1["(Opcional, solo usar en caso Mall) Tienda hija que realizó la transacción. Largo: 12."]
  c_2_0["buy\_order * String *"]
  c_2_1["Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Núme..."]
  c_3_0["authorization\_code * String *"]
  c_3_1["Código de autorización de la transacción que se requiere capturar Largo máximo: 6."]
  c_4_0["capture\_amount * Decimal *"]
  c_4_1["Monto que se desea capturar. Largo máximo: 17."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Token de la transacción. Largo: 64. (Se envía en la URL, no en el body) |
| commerce\_code      * Number * | (Opcional, solo usar en caso Mall) Tienda hija que realizó la transacción. Largo: 12. |
| buy\_order      * String * | Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.    Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| authorization\_code      * String * | Código de autorización de la transacción que se requiere capturar Largo máximo: 6. |
| capture\_amount      * Decimal * | Monto que se desea capturar. Largo máximo: 17. |


**Respuesta Transaction.capture**
```text
OK
Content-Type: application/json
{
  "authorization_code": "123456",
  "authorization_date": "2019-03-20T20:18:20Z",
  "captured_amount": 1000,
  "response_code": 0
}
```

```text
$response->getAuthorizationCode();
$response->getAuthorizationDate();
$response->getCapturedAmount();
$response->getResponseCode();
```

```text
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```text
response.getAuthorizationCode();
response.getAuthorizationDate();
response.getCapturedAmount();
response.getResponseCode();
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
response.token
response.authorization_code
response.authorization_date
response.captured_amount
response.response_code
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["authorization\_code * String *"]
  c_0_1["Código de autorización de la captura diferida. Largo máximo: 6"]
  c_1_0["authorization\_date * String *"]
  c_1_1["Fecha y hora de la autorización."]
  c_2_0["captured\_amount * Decimal *"]
  c_2_1["Monto capturado. Largo máximo: 6"]
  c_3_0["response\_code * Number *"]
  c_3_1["Código de resultado de la captura. Si es exitoso es 0,de lo contrario la captura no fue realizada. Largo máximo: 2"]
```

| Nombre      * tipo * | Descripción |
|---|---|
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

Cuando la operación solcitada es ejecutada correctamente, se pueden recibir estos status HTTP:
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
### Configuración para producción utilizando los SDK <a id="configuracion-para-produccion-utilizando-los-sdk"></a>

Si estas utilizando algún SDK oficial de Transbank, entonces debes seguir los siguientes pasos.
Revisa [esta sección](https://www.transbankdevelopers.cl/documentacion/como_empezar#b-utilizando-los-sdk) de la documentación para ver el código necesario para configurar tu propio código de comercio y Api Key Secret.