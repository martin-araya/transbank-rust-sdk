---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/oneclick
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:35.976001Z'
content_hash: 552be418984318fa623211d87af4f80e7bff91baf5279589992d8f496657ff80
breadcrumbs: []
parent: null
order: 2
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:35.976001+00:00'
---

# Oneclick <a id="oneclick"></a>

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

### Tarjetas y usuarios de prueba <a id="tarjetas-y-usuarios-de-prueba"></a>

Consulta [la documentación para conocer las tarjetas de prueba que funcionan en
el ambiente de integración](https://www.transbankdevelopers.cl/documentacion/como_empezar#ambientes).
### Credenciales del comercio <a id="credenciales-del-comercio"></a>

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

## Oneclick Mall <a id="oneclick-mall"></a>

Revisa la [documentación de Oneclick Mall](https://www.transbankdevelopers.cl/documentacion/oneclick) para tener más información sobre como funciona
el producto y tener más detalles sobre como realizar tu integración.
### Crear una inscripción <a id="crear-una-inscripcion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/oneclick#crear-una-inscripcion)
Permite comenzar con el proceso de inscripción.
```text
Oneclick.MallInscription mallInscription = Oneclick.MallInscription.buildForIntegration("commerceCode", "APIKey");
final OneclickMallInscriptionStartResponse response = mallInscription.start(username, email, response_url);
```

```text
$mallInscription = MallInscription::buildForIntegration($apiKey, $commerceCode);
$response = $mallInscription->start($username, $email, $response_url);
```

```text
MallInscription mallInscription = MallInscription.buildForIntegration("commerceCode", "APIKey");
var response = mallInscription.Start(userName, email, returnUrl);
```

```text
@mall_inscription = Transbank::Webpay::Oneclick::MallInscription.build_for_integration("commerceCode", "APIKey");
@resp = @mall_inscription.start(username: @username, email: @email, response_url: @response_url);
```

```text
inscription = MallInscription.build_for_integration("commerceCode", "APIKey")
resp = inscription.start(username=user_name, email=email, response_url=response_url)
```

```text
const inscription = Oneclick.MallInscription.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await inscription.start(username, email, responseUrl);
```

```text
POST /rswebpaytransaction/api/oneclick/v1.2/inscriptions

Tbk-Api-Key-Id: 597055555541
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
 "username": "juanperez",
 "email": "juan.perez@gmail.com",
 "response_url": "http://www.comercio.cl/return_inscription"
}
```

**Parámetros Crear una inscripción**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["username * String *"]
  c_0_1["Identificador del usuario registrado en el comercio. Largo máximo: 40."]
  c_1_0["email * String *"]
  c_1_1["Email del usuario registrado en el comercio. Largo máximo: 100."]
  c_2_0["response\_url * String *"]
  c_2_1["URL del comercio a la cual Webpay redireccionará posterior al proceso de inscripción. Largo máximo: 255."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| username      * String * | Identificador del usuario registrado en el comercio. Largo máximo: 40. |
| email      * String * | Email del usuario registrado en el comercio. Largo máximo: 100. |
| response\_url      * String * | URL del comercio a la cual Webpay redireccionará posterior al proceso de inscripción. Largo máximo: 255. |


**Respuesta Crear una inscripción**
```text
response.getToken();
response.getUrlWebpay();
```

```text
$response->getToken();
$response->getUrlWebpay();
```

```text
response.Token;
response.UrlWebpay
```

```text
response.token
response.url_webpay
```

```text
## Versión 3.x del SDK
response['token']
response['url_webpay']

## Versión 2.x del SDK
response.token
response.url_webpay
```

```text
response.token
response.url_webpay
```

```text
OK
Content-Type: application/json

{
  "token": "e128a9c24c0a3cbc09223973327b97c8c474f6b74be509196cce4caf162a016a",
  "url_webpay": "https://webpay3g.transbank.cl/webpayserver/bp_inscription.cgi"
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Identificador, único, del proceso de inscripción. Largo: 64."]
  c_1_0["url\_webpay * String *"]
  c_1_1["URL de Webpay para iniciar la inscripción. Largo: 255."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Identificador, único, del proceso de inscripción. Largo: 64. |
| url\_webpay      * String * | URL de Webpay para iniciar la inscripción. Largo: 255. |


### Confirmar una inscripción <a id="confirmar-una-inscripcion"></a>

Permite finalizar el proceso de inscripción obteniendo el usuario tbk.
Más información en [la documentación](https://www.transbankdevelopers.cl/documentacion/oneclick).
```text
Oneclick.MallInscription mallInscription = Oneclick.MallInscription.buildForIntegration("commerceCode", "APIKey");
final OneclickMallInscriptionFinishResponse response = mallInscription.finish(tbk_token);
```

```text
$mallInscription = MallInscription::buildForIntegration($apiKey, $commerceCode);
$response = $mallInscription->finish($tbk_token);
```

```text
MallInscription mallInscription = MallInscription.buildForIntegration("commerceCode", "APIKey");
var response = mallInscription.Finish(tbk_token);
```

```text
@mall_inscription = Transbank::Webpay::Oneclick::MallInscription.build_for_integration("commerceCode", "APIKey");
@resp = @mall_inscription.finish(token: @tbk_token);
```

```text
inscription = MallInscription.build_for_integration("commerceCode", "APIKey")
resp = inscription.finish(token=tbk_token)
```

```text
const inscription = Oneclick.MallInscription.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await inscription.finish(token);
```

```text
PUT /rswebpaytransaction/api/oneclick/v1.2/inscriptions/{token}

Tbk-Api-Key-Id: 597055555541
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
}
```

**Parámetros Confirmar una inscripción**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * String *"]
  c_0_1["Identificador del proceso de inscripción. Es entregado por Webpay en la respuesta del método `Inscription.start()`...."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| token      * String * | Identificador del proceso de inscripción. Es entregado por Webpay en la respuesta del método `Inscription.start()`. (See envía en la URL, no en el body) |


**Respuesta Confirmar una inscripción**
```text
response.getAuthorizationCode();
response.getCardType();
response.getCardNumber();
response.getResponseCode();
response.getTbkUser();
```

```text
$response->getAuthorizationCode();
$response->getCardType();
$response->getCardNumber();
$response->getResponseCode();
$response->getTbkUser();
```

```text
response.ResponseCode;
response.TransbankUser;
response.AuthorizationCode;
response.CardType;
response.CardNumber;
```

```text
response.response_code
response.transbank_user
response.authorization_code
response.card_type
response.card_number
```

```text
## Versión 3.x del SDK
response['response_code']
response['transbank_user']
response['authorization_code']
response['card_type']
response['card_number']

## Versión 2.x del SDK
response.response_code
response.transbank_user
response.authorization_code
response.card_type
response.card_number
```

```text
response.response_code
response.transbank_user
response.authorization_code
response.card_type
response.card_number
```

```text
OK
Content-Type: application/json

{
  "response_code": 0,
  "tbk_user": "b6bd6ba3-e718-4107-9386-d2b099a8dd42",
  "authorization_code": "123456",
  "card_type": "Visa",
  "card_number": "XXXXXXXXXXXX6623"
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["response\_code * Number *"]
  c_0_1["Código de respuesta de la autorización. Largo: 2. Valores posibles: 0 = Transacción aprobada Puedes revisar los có..."]
  c_1_0["tbk\_user * String *"]
  c_1_1["Identificador único de la inscripción del cliente en Oneclick, que debe ser usado para realizar pagos o borrar la i..."]
  c_2_0["authorization\_code * String *"]
  c_2_1["Código que identifica la autorización de la inscripción. Largo: 6."]
  c_3_0["card\_type * cardType *"]
  c_3_1["Indica el tipo de tarjeta inscrita por el cliente (Visa, AmericanExpress, MasterCard, Diners, Magna, Redcompra, Prepa..."]
  c_4_0["card\_number * String *"]
  c_4_1["Últimos 4 dígitos de la tarjeta inscrito."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| response\_code     * Number * | Código de respuesta de la autorización.     Largo: 2.     Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion) |
| tbk\_user     * String * | Identificador único de la inscripción del cliente en Oneclick, que debe ser usado para realizar pagos o borrar la inscripción.     Largo: 40. |
| authorization\_code      * String * | Código que identifica la autorización de la inscripción.     Largo: 6. |
| card\_type     * cardType * | Indica el tipo de tarjeta inscrita por el cliente (Visa, AmericanExpress, MasterCard, Diners, Magna, Redcompra, Prepago).     Largo: 15. |
| card\_number     * String * | Últimos 4 dígitos de la tarjeta inscrito. |


### Eliminar una inscripción <a id="eliminar-una-inscripcion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/oneclick#eliminar-una-inscripcion)
Una vez finalizado el proceso de inscripción es posible eliminarla de ser necesario. Para esto debes usar el método llamado `Inscription.remove()`.
**Inscription.remove()**
Permite eliminar un usuario enrolado a Oneclick Mall.
```text
Oneclick.MallInscription mallInscription = Oneclick.MallInscription.buildForIntegration("commerceCode", "APIKey");
mallInscription.delete(tbkUser, username);
```

```text
$mallInscription = MallInscription::buildForIntegration($apiKey, $commerceCode);
$response = $mallInscription->delete($tbkUser, $username);
```

```text
MallInscription mallInscription = MallInscription.buildForIntegration("commerceCode", "APIKey");
var response = mallInscription.Delete(tbkUser, username);
```

```text
@mall_inscription = Transbank::Webpay::Oneclick::MallInscription.build_for_integration("commerceCode", "APIKey");
@mall_inscription.delete(tbk_user: @tbkUser, username: @username);
```

```text
inscription = MallInscription.build_for_integration("commerceCode", "APIKey")
inscription.delete(tbk_user=tbkUser, username=username)
```

```text
const inscription = Oneclick.MallInscription.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await inscription.delete(tbkUser, username);
```

```text
DELETE /rswebpaytransaction/api/oneclick/v1.2/inscriptions

Tbk-Api-Key-Id: 597055555541
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "tbk_user": "b6bd6ba3-e718-4107-9386-d2b099a8dd42",
  "username": "juanperez",
}
```

**Parámetros Eliminar una inscripción**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["tbk\_user * String *"]
  c_0_1["Identificador único de la inscripción del cliente (devuelto por `Inscription.finish()`). Largo: 40."]
  c_1_0["username * String *"]
  c_1_1["Identificador del usuario en los sistemas del comercio (el mismo indicado en `Inscription.start()`). Largo máximo: 40."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| tbk\_user      * String * | Identificador único de la inscripción del cliente (devuelto por `Inscription.finish()`). Largo: 40. |
| username      * String * | Identificador del usuario en los sistemas del comercio (el mismo indicado en `Inscription.start()`). Largo máximo: 40. |


**Respuesta Eliminar una inscripción**
Esta petición no posee cuerpo de respuesta, solo entrega un 204 cuando se realiza correctamente
```text
// 204 OK
```

```text
// 204 OK
```

```text
// 204 OK
```

```text
# 204 OK
```

```text
# 204 OK
```

```text
// 204 OK
```

```text
OK
Content-Type: application/json
```

### Autorizar una transacción <a id="autorizar-una-transaccion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/oneclick#autorizar-una-transaccion)
Una vez realizada la inscripción, el comercio puede usar el `tbkUser` recibido
para realizar transacciones. Para eso debes usar el método `Transaction.authorize()`.
**Transaction.authorize()**
Permite autorizar un pago.
```text
  Oneclick.MallTransaction mallTransaction = Oneclick.MallTransaction.buildForIntegration("commerceCode", "APIKey");
  double amountOne = 10000;
  String commerceCodeStoreOne = "597055555542";
  String buyOrderMallOne = String.valueOf(new Random().nextInt(Integer.MAX_VALUE));
  byte installmentNumberOne = 3;
  double amountTwo = 50000;
  String commerceCodeStoreTwo = "597055555543";
  String buyOrderMallTwo = String.valueOf(new Random().nextInt(Integer.MAX_VALUE));
  byte installmentNumberTwo = 3;
  MallTransactionCreateDetails details = MallTransactionCreateDetails.build()
          .add(amountOne, commerceCodeStoreOne, buyOrderMallOne, installmentNumberOne)
          .add(amountTwo, commerceCodeStoreTwo, buyOrderMallTwo, installmentNumberTwo);

  final OneclickMallTransactionAuthorizeResponse response = mallTransaction.authorize(username, tbkUser, buyOrder, details);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$parentBuyOrder = rand(100000, 999999999);
$details = [
    [
        "commerce_code" => "commerceCodeStoreOne",
        "buy_order" => rand(100000, 999999999), // Tu propio buyOrder
        "amount" => 50000,
        "installments_number" => 1
    ],
    [
        "commerce_code" => "commerceCodeStoreTwo",
        "buy_order" => rand(100000, 999999999), // Tu propio buyOrder
        "amount" => 20000,
        "installments_number" => 1
    ]
];
$response = $mallTransaction->authorize($username, $tbkUser, $parentBuyOrder, $details);
```

```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var commerceCodeStoreOne = "597055555542";
var installmentsNumber = 1;
List details = new List();
details.Add(new PaymentRequest(commerceCodeStoreOne, childBuyOrder, amount, installmentsNumber));
var result = mallTransaction.Authorize(userName, tbkUser, buyOrder, details);
```

```text
@mall_transaction = Transbank::Webpay::Oneclick::MallTransaction.build_for_integration("commerceCode", "APIKey");
@details =
  [{
    commerce_code: "commerce_store_1",
    buy_order: "abcdef" + Time.now.to_i.to_s,
    amount: 10000,
    installments_number: 3
  },
  {
    commerce_code: "commerce_store_2",
    buy_order: "abcdef" + Time.now.to_i.to_s,
    amount: 50000,
    installments_number: 3
  }];
end
@resp = @mall_transaction.authorize(username: @username, tbk_user: @tbkUser, parent_buy_order: @buy_order, details: @details);
```

```text
transaction = MallTransaction.build_for_integration("commerceCode", "APIKey")
commerce_store_1 = "597055555542"
buy_order_child1 = str(random.randrange(1000000, 99999999))
installments_number1 = 3
amount1 = 10000
commerce_store_1 = "597055555543"
buy_order_child2 = str(random.randrange(1000000, 99999999))
installments_number2 = 4
amount2 = 50000
details = MallTransactionAuthorizeDetails(commerce_store_1, buy_order_child1, installments_number1, amount1).add(commerce_store_2, buy_order_child2, installments_number2, amount2)
resp = transaction.authorize(username= username, tbk_user= tbkUser, parent_buy_order= buy_order, details= details)
```

```text
const transaction = Oneclick.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const details = [
  new TransactionDetail(amount, commerceCodeStoreOne, childBuyOrder),
  new TransactionDetail(amount2, commerceCodeStoreTwo, childBuyOrder2),
];
const response = await transaction.authorize(
  userName,
  tbkUser,
  buyOrder,
  details
);
```

```text
POST /rswebpaytransaction/api/oneclick/v1.2/transactions

Tbk-Api-Key-Id: 597055555541
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "username": "juanperez",
  "tbk_user": "b6bd6ba3-e718-4107-9386-d2b099a8dd42",
  "buy_order": "ordenCompra123456789",
  "details": [
    {
      "commerce_code": "597055555542",
      "buy_order": "ordenCompra123445",
      "amount": 1000,
      "installments_number": 5
  }]
}
```

**Parámetros Autorizar un pago**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["username * String *"]
  c_0_1["Identificador del usuario en los sistemas del comercio (el mismo indicado en `Inscription.start()`). Largo máximo: 40."]
  c_1_0["tbk\_user * String *"]
  c_1_1["Identificador único de la inscripción del cliente (devuelto por `Inscription.finish()`). Largo: 40."]
  c_2_0["buy\_order * Number *"]
  c_2_1["Es el código único de la orden de compra generada por el comercio mall. Este número debe ser único para cada transacc..."]
  c_3_0["details * Array *"]
  c_3_1["Lista de objetos, uno por cada tienda diferente del mall que participa en la transacción."]
  c_4_0["details \(\).commerce\_code *String *"]
  c_4_1["Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. ..."]
  c_5_0["details \(\).buy\_order * String *"]
  c_5_1["Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden d..."]
  c_6_0["details \(\).amount * Decimal *"]
  c_6_1["Monto de la transacción de pago. Largo máximo: 17."]
  c_7_0["details \(\).installments\_number * Number *"]
  c_7_1["Cantidad de cuotas de la transacción de pago. Largo 2. No obligatorio."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| username      * String * | Identificador del usuario en los sistemas del comercio (el mismo indicado en `Inscription.start()`). Largo máximo: 40. |
| tbk\_user      * String * | Identificador único de la inscripción del cliente (devuelto por `Inscription.finish()`). Largo: 40. |
| buy\_order      * Number * | Es el código único de la orden de compra generada por el comercio mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| details      * Array * | Lista de objetos, uno por cada tienda diferente del mall que participa en la transacción. |
| details \[\].commerce\_code      *String * | Código comercio asignado por Transbank para la tienda perteneciente al mall a la cual corresponde esta transacción. Largo: 12. |
| details \[\].buy\_order      * String * | Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| details \[\].amount      * Decimal * | Monto de la transacción de pago. Largo máximo: 17. |
| details \[\].installments\_number      * Number * | Cantidad de cuotas de la transacción de pago. Largo 2. No obligatorio. |


**Respuesta Autorizar un pago**
```text
response.getAccountingDate();
response.getBuyOrder();
response.getTransactionDate();
final CardDetail cardDetail = response.getCardDetail();
cardDetail.getCardNumber();
final List<Detail> detailsResp = response.getDetails();
for (Detail detail : detailsResp) {
    detail.getAmount();
    detail.getAuthorizationCode();
    detail.getBuyOrder();
    detail.getCommerceCode();
    detail.getInstallmentsNumber();
    detail.getPaymentTypeCode();
    detail.getStatus();
}
```

```text
print_r($response);
$response->getAccountingDate();
$response->getBuyOrder();
$response->getTransactionDate();
$details = $response->getDetails();
foreach($details as $detail){
    $detail->getAmount();
    $detail->getAuthorizationCode();
    $detail->getBuyOrder();
    $detail->getCommerceCode();
    $detail->getInstallmentsNumber();
    $detail->getPaymentTypeCode();
    $detail->getResponseCode();
    $detail->getStatus();
}

// Transbank\Webpay\Oneclick\Responses\MallTransactionAuthorizeResponse Object
// (
//     [buyOrder] => 433025339
//     [sessionId] =>
//     [cardNumber] => 6623
//     [expirationDate] =>
//     [accountingDate] => 0413
//     [transactionDate] => 2021-04-13T22:59:53.767Z
//     [details] => Array
//         (
//             [0] => Transbank\Webpay\Oneclick\Responses\TransactionDetail Object
//                 (
//                     [amount] => 50000
//                     [status] => AUTHORIZED
//                     [authorizationCode] => 1213
//                     [paymentTypeCode] => VN
//                     [responseCode] => 0
//                     [installmentsNumber] => 0
//                     [installmentsAmount] =>
//                     [commerceCode] => 597055555542
//                     [buyOrder] => 523485045
//                 )

//             [1] => Transbank\Webpay\Oneclick\Responses\TransactionDetail Object
//                 (
//                     [amount] => 20000
//                     [status] => AUTHORIZED
//                     [authorizationCode] => 1213
//                     [paymentTypeCode] => VN
//                     [responseCode] => 0
//                     [installmentsNumber] => 0
//                     [installmentsAmount] =>
//                     [commerceCode] => 597055555543
//                     [buyOrder] => 224502696
//                 )

//         )

// )
```

```text
response.AccountingDate;
response.BuyOrder;
var cardDetail = response.CardDetail;
cardDetail.CardNumber;
response.TransactionDate;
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
response.transaction_date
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
response['transaction_date']
response['details']

## Versión 2.x del SDK
response.accounting_date
response.buy_order
card_detail = response.card_detail
card_detail.card_number
response.transaction_date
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
response.transaction_date
details = response.details
for(let detail of details) {
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
}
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
      "commerce_code": "597055555542",
      "buy_order": "505479072"
  }]
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden d..."]
  c_1_0["card\_detail * cardDetail *"]
  c_1_1["Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente."]
  c_2_0["card\_detail.card\_number * String *"]
  c_2_1["Los últimos 4 dígitos de la tarjeta usada en la transacción."]
  c_3_0["accounting\_date * String *"]
  c_3_1["Fecha contable de la autorización del pago."]
  c_4_0["transaction\_date * DateTime *"]
  c_4_1["Fecha completa (timestamp) de la autorización del pago. ISO 8601"]
  c_5_0["details * Array *"]
  c_5_1["Lista con el resultado de cada transacción de las tiendas hijas."]
  c_6_0["details \(\).amount * Decimal *"]
  c_6_1["Monto de la transacción de pago."]
  c_7_0["details \(\).status * String *"]
  c_7_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED)."]
  c_8_0["details \(\).authorization\_code * String *"]
  c_8_1["Código de autorización de la transacción de pago."]
  c_9_0["details \(\).payment\_type\_code * String *"]
  c_9_1["Tipo de pago de la transaccion. VD = Venta Débito. VP = Venta prepago VN = Venta Normal. VC = Venta en cuotas. SI = ..."]
  c_10_0["details \(\).response\_code * Number *"]
  c_10_1["Código del resultado del pago, donde: 0 (cero) es aprobado. Valores posibles: 0 = Transacción aprobada Puedes revis..."]
  c_11_0["details \(\).installments\_number * Number *"]
  c_11_1["Cantidad de cuotas de la transacción de pago."]
  c_12_0["details \(\).commerce\_code * Number *"]
  c_12_1["Código de comercio del comercio hijo (tienda)."]
  c_13_0["details \(\).buy\_order * String *"]
  c_13_1["Orden de compra generada por el comercio hijo para la transacción de pago."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra de la tienda del mall. Este número debe ser único para cada transacción. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| card\_detail      * cardDetail * | Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente. |
| card\_detail.card\_number      * String * | Los últimos 4 dígitos de la tarjeta usada en la transacción. |
| accounting\_date      * String * | Fecha contable de la autorización del pago. |
| transaction\_date      * DateTime * | Fecha completa (timestamp) de la autorización del pago. ISO 8601 |
| details      * Array * | Lista con el resultado de cada transacción de las tiendas hijas. |
| details \[\].amount      * Decimal * | Monto de la transacción de pago. |
| details \[\].status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). |
| details \[\].authorization\_code      * String * | Código de autorización de la transacción de pago. |
| details \[\].payment\_type\_code      * String * | [Tipo](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de pago de la transaccion.     VD = Venta Débito.   VP = Venta prepago   VN = Venta Normal.   VC = Venta en cuotas.   SI = 3 cuotas sin interés.   S2 = 2 cuotas sin interés.   NC = N Cuotas sin interés |
| details \[\].response\_code      * Number * | Código del resultado del pago, donde: 0 (cero) es aprobado. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion)    Algunos códigos específicos para Oneclick son:    -96: `tbk_user` no existente     -97: Límites Oneclick, máximo monto diario de pago excedido.     -98: Límites Oneclick, máximo monto de pago excedido     -99: Límites Oneclick, máxima cantidad de pagos diarios excedido. |
| details \[\].installments\_number      * Number * | Cantidad de cuotas de la transacción de pago. |
| details \[\].commerce\_code      * Number * | Código de comercio del comercio hijo (tienda). |
| details \[\].buy\_order      * String * | Orden de compra generada por el comercio hijo para la transacción de pago. |


### Obtener estado de una transacción <a id="obtener-estado-de-una-transaccion"></a>

Permite consultar el estado de pago realizado a través de Oneclick.
Retorna el resultado de la autorización.
Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/oneclick#obtener-estado-de-una-transaccion)
```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
final OneclickMallTransactionStatusResponse response = mallTransaction.status(buyOrder);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$response = $mallTransaction->status($buyOrder);
```

```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var result = mallTransaction.Status(buyOrder);
```

```text
@mall_transaction = Transbank::Webpay::Oneclick::MallTransaction.build_for_integration("commerceCode", "APIKey");
@resp = @mall_transaction.status(buy_order: @buy_order);
```

```text
transaction = MallTransaction.build_for_integration("commerceCode", "APIKey")
resp = transaction.status(buy_order)
```

```text
const transaction = Oneclick.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.status(token);
```

```text
GET /rswebpaytransaction/api/oneclick/v1.2/transactions/{buyOrder}

Tbk-Api-Key-Id: 597055555541
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

**Parámetros Consultar un pago realizado**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra de la transacción a consultar (se envía en la URL, no en el body)."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra de la transacción a consultar (se envía en la URL, no en el body). |


**Respuesta Consultar un pago realizado**
```text
response.getAccountingDate();
response.getBuyOrder();
response.getTransactionDate();
final CardDetail cardDetail = response.getCardDetail();
cardDetail.getCardNumber();
final List<Detail> detailsResp = response.getDetails();
for (Detail detail : detailsResp) {
    detail.getAmount();
    detail.getAuthorizationCode();
    detail.getBuyOrder();
    detail.getCommerceCode();
    detail.getInstallmentsNumber();
    detail.getPaymentTypeCode();
    detail.getStatus();
}
```

```text
print_r($response);
$response->getAccountingDate();
$response->getBuyOrder();
$response->getTransactionDate();
$details = $response->getDetails();
foreach($details as $detail){
    $detail->getAmount();
    $detail->getAuthorizationCode();
    $detail->getBuyOrder();
    $detail->getCommerceCode();
    $detail->getInstallmentsNumber();
    $detail->getPaymentTypeCode();
    $detail->getResponseCode();
    $detail->getStatus();
}

// Transbank\Webpay\Oneclick\Responses\MallTransactionAuthorizeResponse Object
// (
//     [buyOrder] => 433025339
//     [sessionId] =>
//     [cardNumber] => 6623
//     [expirationDate] =>
//     [accountingDate] => 0413
//     [transactionDate] => 2021-04-13T22:59:53.767Z
//     [details] => Array
//         (
//             [0] => Transbank\Webpay\Oneclick\Responses\TransactionDetail Object
//                 (
//                     [amount] => 50000
//                     [status] => AUTHORIZED
//                     [authorizationCode] => 1213
//                     [paymentTypeCode] => VN
//                     [responseCode] => 0
//                     [installmentsNumber] => 0
//                     [installmentsAmount] =>
//                     [commerceCode] => 597055555542
//                     [buyOrder] => 523485045
//                 )

//             [1] => Transbank\Webpay\Oneclick\Responses\TransactionDetail Object
//                 (
//                     [amount] => 20000
//                     [status] => AUTHORIZED
//                     [authorizationCode] => 1213
//                     [paymentTypeCode] => VN
//                     [responseCode] => 0
//                     [installmentsNumber] => 0
//                     [installmentsAmount] =>
//                     [commerceCode] => 597055555543
//                     [buyOrder] => 224502696
//                 )

//         )

// )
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
response['details']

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
for(detail on details) {
  detail.amount
  detail.authorization_code
  detail.buy_order
  detail.commerce_code
  detail.installments_number
  detail.payment_type_code
  detail.response_code
  detail.status
}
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
      "commerce_code": "597055555542",
      "buy_order": "505479072"
  }]
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra generada por el comercio padre."]
  c_1_0["card\_detail * cardDetail *"]
  c_1_1["Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente."]
  c_2_0["card\_detail.card\_number * String *"]
  c_2_1["Los últimos 4 dígitos de la tarjeta usada en la transacción."]
  c_3_0["accounting\_date * String *"]
  c_3_1["Fecha contable de la autorización del pago."]
  c_4_0["transaction\_date * DateTime *"]
  c_4_1["Fecha completa (timestamp) de la autorización del pago. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ)"]
  c_5_0["details * Array *"]
  c_5_1["Lista con el resultado de cada transacción de las tiendas hijas."]
  c_6_0["details \(\).amount * Decimal *"]
  c_6_1["Monto de la sub-transacción de pago."]
  c_7_0["details \(\).status * String *"]
  c_7_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED)."]
  c_8_0["details \(\).authorization\_code * String *"]
  c_8_1["Código de autorización de la sub-transacción de pago."]
  c_9_0["details \(\).payment\_type\_code * String *"]
  c_9_1["Tipo de pago de la transaccion. VD = Venta Débito. VP = Venta prepago VN = Venta Normal. VC = Venta en cuotas. SI = ..."]
  c_10_0["details \(\).response\_code * Number *"]
  c_10_1["Código de retorno del proceso de pago, donde: 0 (cero) es aprobado. Valores posibles: 0 = Transacción aprobada Pued..."]
  c_11_0["details \(\).installments\_number * Number *"]
  c_11_1["Cantidad de cuotas de la sub-transacción de pago."]
  c_12_0["details \(\).commerce\_code * Number *"]
  c_12_1["Código de comercio del comercio hijo (tienda)."]
  c_13_0["details \(\).buy\_order * String *"]
  c_13_1["Orden de compra generada por el comercio hijo para la sub-transacción de pago."]
  c_14_0["details \(\).balance * Decimal *"]
  c_14_1["Monto restante de la sub-transacción de pago original: monto inicial – monto anulado. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra generada por el comercio padre. |
| card\_detail      * cardDetail * | Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente. |
| card\_detail.card\_number      * String * | Los últimos 4 dígitos de la tarjeta usada en la transacción. |
| accounting\_date      * String * | Fecha contable de la autorización del pago. |
| transaction\_date      * DateTime * | Fecha completa (timestamp) de la autorización del pago. Largo: 24, formato: ISO 8601 (Ej: yyyy-mm-ddTHH:mm:ss.xxxZ) |
| details      * Array * | Lista con el resultado de cada transacción de las tiendas hijas. |
| details \[\].amount      * Decimal * | Monto de la sub-transacción de pago. |
| details \[\].status      * String * | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). |
| details \[\].authorization\_code      * String * | Código de autorización de la sub-transacción de pago. |
| details \[\].payment\_type\_code      * String * | [Tipo](https://www.transbankdevelopers.cl/producto/webpay#tipos-de-pago) de pago de la transaccion.     VD = Venta Débito.   VP = Venta prepago   VN = Venta Normal.   VC = Venta en cuotas.   SI = 3 cuotas sin interés.   S2 = 2 cuotas sin interés.   NC = N Cuotas sin interés |
| details \[\].response\_code      * Number * | Código de retorno del proceso de pago, donde:     0 (cero) es aprobado. Valores posibles:     0 = Transacción aprobada     Puedes revisar los códigos de respuesta de rechazo en el siguiente [link](https://www.transbankdevelopers.cl/producto/webpay#codigos-de-respuesta-de-autorizacion)    Algunos códigos específicos para Oneclick son:    -96: `tbk_user` no existente     -97: Límites Oneclick, máximo monto diario de pago excedido.     -98: Límites Oneclick, máximo monto de pago excedido     -99: Límites Oneclick, máxima cantidad de pagos diarios excedido. |
| details \[\].installments\_number      * Number * | Cantidad de cuotas de la sub-transacción de pago. |
| details \[\].commerce\_code      * Number * | Código de comercio del comercio hijo (tienda). |
| details \[\].buy\_order      * String * | Orden de compra generada por el comercio hijo para la sub-transacción de pago. |
| details \[\].balance      * Decimal * | Monto restante de la sub-transacción de pago original: monto inicial – monto anulado. Largo máximo: 17 |


### Reversar o anular una transacción <a id="reversar-o-anular-una-transaccion"></a>

Puedes revisar más detalles de esta operación en [su documentación](https://www.transbankdevelopers.cl/documentacion/oneclick#reversar-o-anular-una-transaccion)
```text
  MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
  final OneclickMallTransactionRefundResponse response = mallTransaction.refund(buyOrder, commerceCodeStoreOne, childBuyOrder, amount);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$response = $mallTransaction$->refund($buyOrder, $commerceCodeStoreOne, $childBuyOrder, $amount);
```

```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var result = mallTransaction.Refund(buyOrder, commerceCodeStoreOne, childBuyOrder, amount);
```

```text
@mall_transaction = Transbank::Webpay::Oneclick::MallTransaction.build_for_integration("commerceCode", "APIKey");
@resp = @mall_transaction.refund(buy_order: @buy_order, child_commerce_code: @commerce_store_1, child_buy_order: @child_buy_order, amount: @amount);
```

```text
transaction = MallTransaction.build_for_integration("commerceCode", "APIKey")
resp = transaction.refund(buy_order, commerce_store_1, child_buy_order, amount)
```

```text
const transaction = Oneclick.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.refund(
  buyOrder,
  commerceCodeStoreOne,
  buyOrderChild,
  amount
);
```

```text
POST /rswebpaytransaction/api/oneclick/v1.2/transactions/{buyOrder}/refunds

Tbk-Api-Key-Id: 597055555541
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
  "commerce_code": "597055555542",
  "detail_buy_order": "ordenCompra12345",
  "amount": 1000
}
```

**Parámetros Reversar o Anular**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order * String *"]
  c_0_1["Orden de compra de la transacción a reversar o anular. Se envía en la URL, no en el body. Largo máximo: 26."]
  c_1_0["commerce\_code * String *"]
  c_1_1["Código de comercio hijo. Largo máximo: 12."]
  c_2_0["detail\_buy\_order * String *"]
  c_2_1["Orden de compra hija de la transacción a reversar o anular. Largo máximo: 26."]
  c_3_0["amount * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. *"]
  c_3_1["Monto que se desea anular o reversar de la transacción. Largo máximo: 17"]
```

| Nombre      * tipo * | Descripción |
|---|---|
| buy\_order      * String * | Orden de compra de la transacción a  reversar o anular. Se envía en la URL, no en el body. Largo máximo: 26. |
| commerce\_code      * String * | Código de comercio hijo. Largo máximo: 12. |
| detail\_buy\_order      * String * | Orden de compra hija de la transacción a  reversar o anular. Largo máximo: 26. |
| amount      * Formato número entero para transacciones en peso. Sólo en caso de dólar acepta dos decimales. * | Monto que se desea anular o reversar de la transacción. Largo máximo: 17 |


**Respuesta Reversar o Anular**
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

En caso de una reversa no devuelve más información
{
  "type": "REVERSED",
}
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["type * String *"]
  c_0_1["Tipo de reembolso, REVERSED o NULLIFIED, si es REVERSED no se devolverán datos de la transacción (authorization code,..."]
  c_1_0["authorization\_code * String *"]
  c_1_1["(Solo si es NULLIFIED) Código de autorización. Largo máximo: 6"]
  c_2_0["authorization\_date * ISO8601 *"]
  c_2_1["(Solo si es NULLIFIED) Fecha de la autorización de la transacción."]
  c_3_0["nullified\_amount * Decimal *"]
  c_3_1["(Solo si es NULLIFIED) Monto anulado. Largo máximo: 17"]
  c_4_0["balance * Decimal *"]
  c_4_1["(Solo si es NULLIFIED) Monto restante de la transacción de pago original: monto inicial – monto anulado. Largo máxim..."]
  c_5_0["response\_code * Number *"]
  c_5_1["(Solo si es NULLIFIED) Código del resultado del pago, donde: 0 (cero) es aprobado. Largo máximo: 2"]
  c_6_0["buy\_order * String *"]
  c_6_1["(Solo si es NULLIFIED) Orden de compra generada por el comercio hijo para la transacción de pago. Largo máximo: 26."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| type      * String * | Tipo de reembolso, REVERSED o NULLIFIED, si es REVERSED no se devolverán datos de la transacción (authorization code, etc). Largo máximo: 10 |
| authorization\_code      * String * | (Solo si es NULLIFIED)  Código de autorización. Largo máximo: 6 |
| authorization\_date      * ISO8601 * | (Solo si es NULLIFIED)  Fecha de la autorización de la transacción. |
| nullified\_amount      * Decimal * | (Solo si es NULLIFIED)  Monto anulado. Largo máximo: 17 |
| balance      * Decimal * | (Solo si es NULLIFIED)  Monto restante de la transacción de pago original: monto inicial – monto anulado. Largo máximo: 17 |
| response\_code     * Number * | (Solo si es NULLIFIED)  Código del resultado del pago, donde: 0 (cero) es aprobado. Largo máximo: 2 |
| buy\_order      * String * | (Solo si es NULLIFIED)  Orden de compra generada por el comercio hijo para la transacción de pago. Largo máximo: 26. |


### Captura diferida de una transacción <a id="captura-diferida-de-una-transaccion"></a>

Revisa más detalles sobre esta modalidad en [la documentación](https://www.transbankdevelopers.cl/documentacion/oneclick#capturar-una-transaccion)
```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
final OneclickMallTransactionCaptureResponse response = mallTransaction.capture(commerceCodeStoreOne, childBuyOrder, authorizationCode, amount);
```

```text
$mallTransaction = MallTransaction::buildForIntegration($apiKey, $commerceCode);
$response = $mallTransaction$->capture($commerceCodeStoreOne, $child_buy_order, $authorization_code, $amount);
```

```text
MallTransaction mallTransaction = MallTransaction.buildForIntegration("commerceCode", "APIKey");
var result = mallTransaction.Capture(commerceCodeStoreOne, ChildbuyOrder, authorizationCode, amount);
```

```text
@mall_transaction = Transbank::Webpay::Oneclick::MallTransaction.build_for_integration("commerceCode", "APIKey");
@resp = @mall_transaction.capture(child_commerce_code: @commerce_store_1, child_buy_order: @buy_order, authorization_code: @authorization_code, amount: @capture_amount);
```

```text
transaction = MallTransaction.build_for_integration("commerceCode", "APIKey")
response = transaction.capture(commerce_store_1, child_buy_order, authorization_code, amount)
```

```text
const transaction = Oneclick.MallTransaction.buildForIntegration(
  "commerceCode",
  "APIKey"
);
const response = await transaction.capture(
  commerceCodeStoreOne,
  buyOrder,
  authorizationCode,
  amount
);
```

```text
PUT /rswebpaytransaction/api/oneclick/v1.2/transactions/capture
Tbk-Api-Key-Id: 597055555547
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
{
    "commerce_code": 597055555548,
    "buy_order": "OCDT12345678",
    "capture_amount": 50,
    "authorization_code": "1213"
}
```

**Parámetros Captura Diferida**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["commerce\_code * Number *"]
  c_0_1["Tienda hija que realizó la transacción. Largo: 6."]
  c_1_0["buy\_order * String *"]
  c_1_1["Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Número..."]
  c_2_0["capture\_amount * Decimal *"]
  c_2_1["Monto que se desea capturar. Largo máximo: 17."]
  c_3_0["authorization\_code * String *"]
  c_3_1["Código de autorización de la transacción que se requiere capturar Largo máximo: 6."]
```

| Nombre      * tipo * | Descripción |
|---|---|
| commerce\_code      * Number * | Tienda hija que realizó la transacción. Largo: 6. |
| buy\_order      * String * | Orden de compra de la transacción que se requiere capturar. Largo máximo: 26. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=&%.,~:/?[+!@()>-`.    Los caracteres con signos no están soportados, como los acentos o signos no especificados. |
| capture\_amount      * Decimal * | Monto que se desea capturar. Largo máximo: 17. |
| authorization\_code      * String * | Código de autorización de la transacción que se requiere capturar Largo máximo: 6. |


**Respuesta Captura Diferida**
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
# Esta función aun no se encuentra disponible en el SDK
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
    "authorization_code": "152759",
    "authorization_date": "2020-04-03T01:49:50.181Z",
    "captured_amount": 50,
    "response_code": 0
}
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

1. Una vez que el comercio determine que ha finalizado su integración, se debe realizar un [proceso de validación](https://www.transbankdevelopers.cl/referencia/webpay#proceso-de-validacion).
2. Una vez que Transbank confirme que la información enviada por formulario es correcta (no aplica para plugins), se enviará al comercio la confirmación y se generará su **API Key Secret**, que en conjunto con el código de comercio, permiten operar en producción.
3. Cuando recibas el correo, será necesario [cambiar la configuración del e-commerce para funcionar en producción](#configuracion-para-produccion-utilizando-los-sdk)
4. Con la configuración del ambiente de producción ya lista, será necesario realizar una compra de $50 para validar el correcto funcionamiento.

### Configuración para producción utilizando los SDK <a id="configuracion-para-produccion-utilizando-los-sdk"></a>

Si estas utilizando algún SDK oficial de Transbank, entonces debes seguir los siguientes pasos.
1. Asignar el código de comercio productivo, entregado por Transbank al momento de contratar el producto.

```text
Oneclick.MallInscription mallInscription = Oneclick.MallInscription.buildForProduction("commerceCode", "APIKey");
Oneclick.MallTransaction mallTransaction = Oneclick.MallTransaction.buildForProduction("commerceCode", "APIKey");
```

```text
$mallInscription = MallInscription::buildForProduction($apiKey, $commerceCode);
$mallTransaction = MallTransaction::buildForProduction($apiKey, $commerceCode);
```

```text
MallInscription mallInscription = MallInscription.buildForProduction("commerceCode", "APIKey");
MallTransaction mallTransaction = MallTransaction.buildForProduction("commerceCode", "APIKey");
```

```text
@mall_inscription = Transbank::Webpay::Oneclick::MallInscription.build_for_production("commerceCode", "APIKey");
@mall_transaction = Transbank::Webpay::Oneclick::MallTransaction.build_for_production("commerceCode", "APIKey");
```

```text
inscription = MallInscription.build_for_production("commerceCode", "APIKey")
transaction = MallTransaction.build_for_production("commerceCode", "APIKey")
```

```text
const inscription = Oneclick.MallInscription.buildForProduction(
"commerceCode",
"APIKey"
);
const transaction = Oneclick.MallTransaction.buildForProduction(
"commerceCode",
"APIKey"
);
```

```text
OK
Content-Type: application/json
{
    "authorization_code": "152759",
    "authorization_date": "2020-04-03T01:49:50.181Z",
    "captured_amount": 50,
    "response_code": 0
}
```

```text
// Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
const Oneclick = require('transbank-sdk').Oneclick; // CommonJS
import { Oneclick } from 'transbank-sdk'; // ES6 Modules

Oneclick.commerceCode = 'TU_CODIGO_DE_COMERCIO';
```

2. Configuración del secreto compartido.

```text
// Para Oneclick
Oneclick.setApiKey('TU_API_KEY');
```

```text
// Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
const Oneclick = require('transbank-sdk').Oneclick; // CommonJS
import { Oneclick } from 'transbank-sdk'; // ES6 Modules

Oneclick.apiKey = 'TU_API_KEY';
```

3. Selección del ambiente productivo.

```text
// Para Oneclick
Oneclick.setIntegrationType(IntegrationType.LIVE);
```

```text
// Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
const Oneclick = require('transbank-sdk').Oneclick; // CommonJS
const Environment = require('transbank-sdk').Environment // CommonJS
import { Oneclick, Environment } from 'transbank-sdk'; // ES6 Modules

Oneclick.environment = Environment.Production;
```

Alternativamente algunos SDK ofrecen un método para configurar directamente a producción
```text
// Esta función aun no se encuentra disponible en el SDK
```

```text
// Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
# Esta función aun no se encuentra disponible en el SDK
```

```text
const Oneclick = require('transbank-sdk').Oneclick; // CommonJS
import { Oneclick } from 'transbank-sdk'; // ES6 Modules

Oneclick.configureForProduction('TU_CODIGO_DE_COMERCIO', 'TU_API_KEY');
```