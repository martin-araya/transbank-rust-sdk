---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/transaccion-completa-estandar-marca
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:29.434890Z'
content_hash: cca8af6320eaffedf2f68cf80f7175bd9c96c7072a34c97e0cf4b43215accf82
breadcrumbs: []
parent: null
order: 4
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:29.434890+00:00'
---

# Transacción Completa Estandar Marca <a id="transaccion-completa-estandar-marca"></a>

---


  Esta API permite integrar pagos en línea a través de tarjetas de crédito, débito y prepago, soportando
funcionalidades como autorización, captura, reversa y anulaciones. Permite también operar con las
validaciones que el protocolo 3D Secure establece para adquirentes.
Transacción Completa estándar marca es una API REST de la familia Webpay que está construida para
garantizar que solamente comercios autorizados por Transbank hagan uso de las operaciones
disponibles.
## Ambientes y Credenciales <a id="ambientes-y-credenciales"></a>

### Integración <a id="Integracion"></a>

Las URLs de endpoints de integración están alojados dentro de
[https://webpay3gint.transbank.cl/](https://webpay3gint.transbank.cl/).
### Producción <a id="Integracion-2"></a>

Las URLs de endpoints de producción están alojados dentro de
[https://webpay3g.transbank.cl/](https://webpay3g.transbank.cl/).
### Autenticación <a id="autenticacion"></a>

La seguridad del producto está implementada mediante los siguientes mecanismos:
- Canal seguro a través de `TLSv1.2` para la comunicación del cliente con Webpay.
- Autenticación y autorización mediante el intercambio de headers `Tbk-Api-Key-Id`(código de comercio)
     y `Tbk-Api-Key-Secret` (llave secreta).

### Credenciales del comercio <a id="credenciales-del-comercio"></a>

Todas las peticiones que hagas deben incluir el código de comercio y la llave secreta entregada por Transbank, 
  actuando ambas como las credenciales que autorizan distintas operaciones.
### Códigos de comercio <a id="codigos-de-comercio"></a>

En la documentación puedes revisar todos los [códigos de comercio](https://www.transbankdevelopers.cl/documentacion/como_empezar#codigos-de-comercio) del ambiente de integración.
### Tarjetas de prueba <a id="tarjetas-de-prueba"></a>

Consulta la documentació para conocer las [tarjetas de prueba](https://www.transbankdevelopers.cl/documentacion/como_empezar#tarjetas-de-prueba) que 
funcionan en el ambiente de integración.
## Endpoints disponibles <a id="endpoints-disponibles"></a>

### Crear transacción <a id="crear-transacciones"></a>

```text
POST /rswebpaytransaction/api/webpay/v1.4/transactions
Headers
Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
"buy_order": "294932057",
"session_id": "597026008018",
"card_number": "5486531100401153XXX",
"card_expiration_date": "28/04",
"cvv": 123,
"details": [
{
"amount": 4500,
"commerce_code": 597038367138,
"buy_order": "35998141",
"post_entry_mod": "010",
"eci": "02",
"authentication_value": "kAkBBEkGVAAAAAH0FSJWdQAAAAA=",
"message_version": "2.2.1",
"trans_status": "Y",
"ds_trans_id": "de8ad526-8835-47fc-b8b9-2e38ccdf022",
"authentication_type": "C",
"identify_initiated_trx": 1
}
]
}
```

```text
Respuesta Ok :
Http Code: 200
Body:
{
"token": "01abef737be706c9f224b8d8af3012c73d1d81793982f9e99b4a8a7dfbb84b10"
}
```

```text
Respuesta Error :

Http Code: 422
Body:
{
"error_message": "Invalid value for parameter: amount"
}
```

```text
Http Code: 422
Body:
{
"error_message": "post_entry_mod is required"
}
```

Esta operación te permite iniciar o crear una transacción, 
    Transbank procesa el requerimiento y entrega como resultado de la operación el token de la transacción.
**Endpoint:** `/rswebpaytransaction/api/webpay/v1.4/transactions`  

  **Método:** `POST`
**Parámetros de entrada**
```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["buy\_order *String*"]
  c_0_1["Orden de compra. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, mayúsculas y ..."]
  c_1_0["session\_id *String*"]
  c_1_1["Identificador de sesión, uso interno del comercio, este valor es devuelto al final de la transacción. Largo máximo: 61"]
  c_2_0["details\(\).amount *Decimal*"]
  c_2_1["Monto de la transacción. Máximo 2 decimales para USD. Largo máximo: 17"]
  c_3_0["cvv *Number*"]
  c_3_1["*Opcional* Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está presente fís..."]
  c_4_0["card\_number *String*"]
  c_4_1["Número de tarjeta. Largo máximo: 20"]
  c_5_0["card\_expiration\_date *String*"]
  c_5_1["Fecha de expiración de la tarjeta con la que se realiza la transacción. Formato MM/YY (mes / año). Largo máximo: 5"]
  c_6_0["details\(\).buy\_order *String*"]
  c_6_1["Orden de compra de la tienda. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, ..."]
  c_7_0["details\(\).post\_entry\_mod *String*"]
  c_7_1["Dato que describe el métod utilizado para el ingreso del número de la tarjeta para iniciar la transacción. Puedes rev..."]
  c_8_0["details\(\).pmnt\_ind *String*"]
  c_8_1["Dato que indica pago recurrente o normal. C = Transacciones COF. R = Transacciones recurrentes. null = Ventas únicas"]
  c_9_0["details\(\).recur\_pmnt *String*"]
  c_9_1["*Solo para pagos MIT* Dato para pago recurrente, indica si el monto es fijo o variable. F = Fijo. V = Variable. Largo..."]
  c_10_0["details\(\).tid *String*"]
  c_10_1["*Solo para transacción recurrente subsecuente* Identificador único asignado a una Transacción Largo máximo: 20"]
  c_11_0["details\(\).eci *String*"]
  c_11_1["*Solo para transacciones 3DS*. Valor específico del sistema de pago proporcionado por la ACS para indicar los resulta..."]
  c_12_0["details\(\).authentication\_value *String*"]
  c_12_1["*Solo para transacciones 3DS* Valor específico del sistema de pago proporcionado como parte del registro ACS para cad..."]
  c_13_0["details\(\).message\_version *String*"]
  c_13_1["*Solo para transacciones 3DS* Valor del protocolo 3DS utilizado. Usar *null* para transacciones no autenticadas. Larg..."]
  c_14_0["details\(\).trans\_status *String*"]
  c_14_1["*Solo para transacciones 3DS* Indica si una transacción califica como una transacción autenticada o verificación de c..."]
  c_15_0["details\(\).ds\_trans\_id *String*"]
  c_15_1["*Solo para transacciones 3DS* Identificador único asignado por el DS para identificar una transacción. Usar *null* pa..."]
  c_16_0["details\(\).authentication\_type *String*"]
  c_16_1["*Solo para transacciones 3DS* Indica si la autenticación por protocolo 3DS solicitó challenge. 'C' para challenge, *n..."]
  c_17_0["details\(\).identity\_initiated\_trx *Number*"]
  c_17_1["Indica quién y cómo inicia una transacción. Puedes revisar los valores posibles en esta tabla."]
```

| Tipo | Descripción |
|---|---|
| buy\_order     *String* | Orden de compra. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados.    Largo máximo: 26 |
| session\_id     *String* | Identificador de sesión, uso interno del comercio, este valor es devuelto al final de la transacción.    Largo máximo: 61 |
| details\[\].amount    *Decimal* | Monto de la transacción. Máximo 2 decimales para USD.    Largo máximo: 17 |
| cvv     *Number* | *Opcional*     Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está presente físicamente. No se debe enviar para comercios con la opción `` sin cvv `` habilitada.    Largo máximo: 4 |
| card\_number     *String* | Número de tarjeta.    Largo máximo: 20 |
| card\_expiration\_date     *String* | Fecha de expiración de la tarjeta con la que se realiza la transacción. Formato MM/YY (mes / año).    Largo máximo: 5 |
| details\[\].buy\_order     *String* | Orden de compra de la tienda. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados.    Largo máximo: 26 |
| details\[\].post\_entry\_mod     *String* | Dato que describe el métod utilizado para el ingreso del número de la tarjeta para iniciar la transacción. Puedes revisar los valores posibles en [esta tabla](#post_entry_mod).    Largo máximo: 3 |
| details\[\].pmnt\_ind     *String* | Dato que indica pago recurrente o normal.     C = Transacciones COF.     R = Transacciones recurrentes.     null = Ventas únicas |
| details\[\].recur\_pmnt     *String* | *Solo para pagos MIT*     Dato para pago recurrente, indica si el monto es fijo o variable.     F = Fijo.     V = Variable.    Largo máximo: 1 |
| details\[\].tid     *String* | *Solo para transacción recurrente subsecuente*     Identificador único asignado a una Transacción    Largo máximo: 20 |
| details\[\].eci     *String* | *Solo para transacciones 3DS*.     Valor específico del sistema de pago proporcionado por la ACS para indicar los resultados de intentar autenticar al Titular de la Tarjeta. Puedes revisar los valores posibles en [esta tabla](#eci).    Largo máximo: 2 |
| details\[\].authentication\_value     *String* | *Solo para transacciones 3DS*     Valor específico del sistema de pago proporcionado como parte del registro ACS para cada DS compatible. Usar *null* para transacciones no autenticadas.    Largo máximo: 28 |
| details\[\].message\_version     *String* | *Solo para transacciones 3DS*     Valor del protocolo 3DS utilizado. Usar *null* para transacciones no autenticadas.    Largo máximo: 8 |
| details\[\].trans\_status     *String* | *Solo para transacciones 3DS*     Indica si una transacción califica como una transacción autenticada o verificación de cuenta. Puedes revisar los valores posibles en [esta tabla](#trans_status).    Largo máximo: 1 |
| details\[\].ds\_trans\_id     *String* | *Solo para transacciones 3DS*     Identificador único asignado por el DS para identificar una transacción. Usar *null* para transacciones no autenticadas.    Largo máximo: 36 |
| details\[\].authentication\_type     *String* | *Solo para transacciones 3DS*     Indica si la autenticación por protocolo 3DS solicitó challenge.    "C" para challenge, *null* para otro caso.    Largo máximo: 1 |
| details\[\].identity\_initiated\_trx     *Number* | Indica quién y cómo inicia una transacción. Puedes revisar los valores posibles en [esta tabla](#identify_initiated_trx). |


**Respuesta**
```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token *String*"]
  c_0_1["Token de la transacción. Largo: 64"]
```

| Tipo | Descripción |
|---|---|
| token     *String* | Token de la transacción.    Largo: 64 |


### Consultar cuotas <a id="consultar-cuotas"></a>

```text
POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/installments
Header
Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
"buy_order": "35998141",
"commerce_code": 597038367138,
"installments_number": 10
}
```

```text
Respuesta Ok:

HTTP CODE: 200
Content-Type: application/json

{
"installments_amount": 3334,
"id_query_installments": 11,
"installment_type": "CC"
}
```

```text
Respuesta error:

HTTP CODE: 422

{
"error_message": "Invalid installments number (99)"
}
```

```text
HTTP CODE: 400
Http message: Bad Request

{
"error_message": "Query shares can not be used for prepaid transactions"
}
```

Operación que permite obtener el monto de la cuota a partir del número de cuotas. El ID de la consulta que selecciona el tarjetahabiente debe ser informado en la invocación de la confirmación.
**Endpoint:** `/rswebpaytransaction/api/webpay/v1.4/transactions/{token}/installments`  

**Método:** `POST`
#### Parámetros de entrada <a id="parametros-de-entrada-consultar-cuotas"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token *String*"]
  c_0_1["Token de la transacción. Debe enviarse en la URL, no en el body Largo: 64"]
  c_1_0["installments\_number *Number*"]
  c_1_1["Cantidad de cuotas. Largo máximo: 2"]
  c_2_0["commerce\_code *Number*"]
  c_2_1["Código de comercio hijo. Debe enviarse en la URL, no en el body Largo: 12"]
  c_3_0["buy\_order *String*"]
  c_3_1["Orden de compra de la tienda. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, ..."]
```

| Tipo | Descripción |
|---|---|
| token   *String* | Token de la transacción. Debe enviarse en la URL, no en el body    Largo: 64 |
| installments\_number   *Number* | Cantidad de cuotas.    Largo máximo: 2 |
| commerce\_code   *Number* | Código de comercio hijo. Debe enviarse en la URL, no en el body    Largo: 12 |
| buy\_order   *String* | Orden de compra de la tienda. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=C%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |


#### Respuesta <a id="respuesta-consultar-cuotas"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["installments\_amount *Decimal*"]
  c_0_1["Monto de cada cuota. Largo máximo: 17"]
  c_1_0["id\_query\_installments *Number*"]
  c_1_1["Identificador de las cuotas."]
  c_2_0["installment\_type *String*"]
  c_2_1["Identificador del tipo de cuota. CC = Cuota comercio CE = Cuota emisor. Largo: 2"]
```

| Tipo | Descripción |
|---|---|
| installments\_amount   *Decimal* | Monto de cada cuota.    Largo máximo: 17 |
| id\_query\_installments   *Number* | Identificador de las cuotas. |
| installment\_type   *String* | Identificador del tipo de cuota.     CC = Cuota comercio     CE = Cuota emisor.    Largo: 2 |


### Confirmar una transacción <a id="confirmar-una-transaccion"></a>

```text
PUT /rswebpaytransaction/api/webpay/v1.4/transactions/{token}
Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
"details": [
{
"commerce_code": 597055555552,
"buy_order": "ordenCompra1234",
"id_query_installments": 12
}
]
}
```

```text
Respuesta Ok:

HTTP CODE: 200
Content-Type: application/json

{
"buy_order": "123123123",
"card_detail": {
"card_number": "XX5486531100401153XX"
},
"accounting_date": "0124",
"transaction_date": "2025-01-24T13:12:05Z",
"details": [
{
"amount": 500.00,
"status": "AUTHORIZED",
"sli": "212",
"eci": "07",
"authentication_value": "xgQH1xtHAAAAAAAAAAAAAAAAAAAA",
"recurrence_id": "1480387228",
"buy_order": "123123123",
"session_id": "3213123123",
"authorization_code": "797953",
"payment_type_code": "VN",
"installment_type": "CC",
"glosa": "EMISOR INVALIDO- NO REINTENTE",
"response_code_reference": "15",
"installments_number": 0,
"authentication_mode": 0
}
]
}
```

```text
Respuesta con error:

HTTP CODE: 422

{
"error_message": "Invalid value for parameter: token"
}
```

Operación que permite confirmar una transacción. Retorna el estado de la transacción.
**Endpoint:** `/rswebpaytransaction/api/webpay/v1.4/transactions/{token}`  

**Método:** `PUT`
#### Parámetros de entrada <a id="parametros-de-entrada-confirmar"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["details\(\).commerce\_code *Number*"]
  c_0_1["Código de comercio de la tienda mall que realizó la transacción. Largo: 12"]
  c_1_0["details\(\).id\_query\_installments *Number*"]
  c_1_1["*Opcional* Identificador de cuota. Solo enviar si el pago es en cuotas. Largo máximo: 19"]
  c_2_0["details\(\).buy\_order *String*"]
  c_2_1["Orden de compra de la tienda. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, ..."]
```

| Tipo | Descripción |
|---|---|
| details\[\].commerce\_code   *Number* | Código de comercio de la tienda mall que realizó la transacción.   Largo: 12 |
| details\[\].id\_query\_installments   *Number* | *Opcional*   Identificador de cuota. Solo enviar si el pago es en cuotas.   Largo máximo: 19 |
| details\[\].buy\_order   *String* | Orden de compra de la tienda. Debe ser único para cada transacción. La orden de compra puede tener: Números, letras, mayúsculas y minúsculas, y los signos `\ | _=C%.,~:/?[+!@()>-`. Los caracteres con signos no están soportados, como los acentos o signos no especificados. |


#### Respuesta <a id="respuesta-confirmar"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["amount *Number*"]
  c_0_1["Monto de la transacción. Solo en caso de dolar acepta 2 decimales. Largo máximo: 17"]
  c_1_0["status *String*"]
  c_1_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Larg..."]
  c_2_0["buy\_order *String*"]
  c_2_1["Orden de compra. Largo máximo: 26"]
  c_3_0["details\(\).session\_id *String*"]
  c_3_1["ID de sesión de la compra. Largo máximo: 61"]
  c_4_0["card\_detail *cardDetail*"]
  c_4_1["Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente."]
  c_5_0["card\_detail.card\_number *String*"]
  c_5_1["Los últimos 4 dígitos de la tarjeta usada en la transacción. Largo máximo: 19"]
  c_6_0["accounting\_date *String*"]
  c_6_1["Fecha contable de la transacción en formato MMYY."]
  c_7_0["transaction\_date ISO8601"]
  c_7_1["Fecha de la transacción."]
  c_8_0["details\(\).buy\_order *String*"]
  c_8_1["Número de orden de compra. Largo máximo: 26"]
  c_9_0["details\(\).authorization\_code *String*"]
  c_9_1["Código de autorización de la transacción de pago. Largo máximo: 6"]
  c_10_0["details\(\).payment\_type\_code *String*"]
  c_10_1["Indica el tipo de tarjeta utilizada. VD = Venta débito VN = Venta normal VP = Venta prepago VC = Venta en cuotas SI =..."]
  c_11_0["details\(\).installment\_type *String*"]
  c_11_1["Identificador del tipo de cuota. CC = Cuota comercio CE = Cuota emisor Largo máximo: 2"]
  c_12_0["details\(\).response\_code\_reference *String*"]
  c_12_1["Código de respuesta de la autorización con valor de la marca. Detalles en el archivo Codigos de Respuesta y Glosa"]
  c_13_0["details\(\).glosa *String*"]
  c_13_1["Desglose de forma descriptiva del campo response\_code\_reference. Largo máximo: 256"]
  c_14_0["details\(\).installments\_number *Number*"]
  c_14_1["Número de cuotas de la transacción. Largo máximo: 2"]
  c_15_0["details\(\).prepaid\_balance *Decimal*"]
  c_15_1["Saldo de la tarjeta de prepago. Se envía solo si se informa saldo. Largo máximo: 17"]
  c_16_0["details\(\).sli **String**"]
  c_16_1["Dato para retornar solo para Mastercard, para el resto de las marcas el valor predeterminado es null. Este código es ..."]
  c_17_0["details\(\).tid *String*"]
  c_17_1["Identificador único asignado a una Transacción Largo máximo: 20"]
  c_18_0["details\(\).authentication\_mode *Number*"]
  c_18_1["Campo de uso futuro, por el momento se retornará 0. Entrega el resultado de la autenticación y Liability Shift: 1: Au..."]
```

| Tipo | Descripción |
|---|---|
| amount   *Number* | Monto de la transacción. Solo en caso de dolar acepta 2 decimales.   Largo máximo: 17 |
| status   *String* | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED).   Largo máximo: 64 |
| buy\_order   *String* | Orden de compra.   Largo máximo: 26 |
| details\[\].session\_id   *String* | ID de sesión de la compra.   Largo máximo: 61 |
| card\_detail   *cardDetail* | Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente. |
| card\_detail.card\_number   *String* | Los últimos 4 dígitos de la tarjeta usada en la transacción.   Largo máximo: 19 |
| accounting\_date   *String* | Fecha contable de la transacción en formato MMYY. |
| transaction\_date   ISO8601 | Fecha de la transacción. |
| details\[\].buy\_order   *String* | Número de orden de compra.   Largo máximo: 26 |
| details\[\].authorization\_code   *String* | Código de autorización de la transacción de pago.   Largo máximo: 6 |
| details\[\].payment\_type\_code   *String* | Indica el tipo de tarjeta utilizada.   VD = Venta débito   VN = Venta normal   VP = Venta prepago   VC = Venta en cuotas   SI = 3 cuotas sin interés   S2 = 2 cuotas sin interés   NC = N cuotas sin interés   Largo máximo: 2 |
| details\[\].installment\_type   *String* | Identificador del tipo de cuota.   CC = Cuota comercio   CE = Cuota emisor   Largo máximo: 2 |
| details\[\].response\_code\_reference   *String* | Código de respuesta de la autorización con valor de la marca. Detalles en el archivo Codigos de Respuesta y Glosa |
| details\[\].glosa   *String* | Desglose de forma descriptiva del campo response\_code\_reference.   Largo máximo: 256 |
| details\[\].installments\_number   *Number* | Número de cuotas de la transacción.   Largo máximo: 2 |
| details\[\].prepaid\_balance   *Decimal* | Saldo de la tarjeta de prepago. Se envía solo si se informa saldo.   Largo máximo: 17 |
| details\[\].sli   **String** | Dato para retornar solo para Mastercard, para el resto de las marcas el valor predeterminado es null. Este código es creado por el sistema del emisor de la tarjeta durante un proceso de seguridad llamado 3D Secure (3DS)   Su formato es 3 posiciones:   Posición 1: Protocolo de Seguridad = 2   Posición 2: Autenticación del Tarjetahabiente = 1 (comercio electrónico / Código de Seguridad)   Posición 3 = Indicador de Recolección UCAF (ECI).   Ejemplo de valores posibles: 210, 211, 212, 214, 216, 217 |
| details\[\].tid   *String* | Identificador único asignado a una Transacción   Largo máximo: 20 |
| details\[\].authentication\_mode   *Number* | Campo de uso futuro, por el momento se retornará 0.   Entrega el resultado de la autenticación y Liability Shift:   1: Autenticado 3DS y mantiene Liability Shift (Exitosa y el emisor es responsable).   2: Autenticado 3DS con pérdida de Liability Shift (Exitosa y la responsabilidad es del comercio).   0: No autenticó (Flujo actual de la transacción Completa).   Largo máximo: 20 |


### Consultar estado de una transacción <a id="consultar-estado-de-una-transaccion"></a>

```text
GET /rswebpaytransaction/api/webpay/v1.4/transactions/{token}
Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json
```

```text
Respuesta Ok:

HTTP CODE: 200
Content-Type: application/json

{
"buyorder": "123123123",
"card_detail": {
"card_number": "XX5486531100401153XX"
},
"accounting_date": "0124",
"transaction_date": "2025-01-24T13:12:05Z",
"details": [
{
"amount": 500.00,
"status": "AUTHORIZED",
"sli": "212",
"eci": "07",
"authentication_value": "xgQH1xtHAAAAAAAAAAAAAAAAAAAA",
"recurrence_id": "1480387228",
"buy_order": "123123123",
"session_id": "3213123123",
"authorization_code": "797953",
"payment_type_code": "VN",
"installment_type": "CC",
"glosa": "EMISOR INVALIDO- NO REINTENTE",
"response_code_reference": "15",
"installments_number": 0,
"authentication_mode": 0
}
]
}
```

```text
Respuesta con error:
HTTP CODE: 422

{
"error_message": "Invalid value for parameter: token"
}
```

Permite obtener el estado actual de una transacción a partir de su identificador único.
**Endpoint:** `/rswebpaytransaction/api/webpay/v1.4/transactions/{token}`  

**Método:** `GET`
#### Parámetros de entrada <a id="parametros-de-entrada-consultar-estado"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token *String*"]
  c_0_1["Token de la transacción. Debe enviarse en la URL, no en el body Largo: 64"]
```

| Tipo | Descripción |
|---|---|
| token   *String* | Token de la transacción. Debe enviarse en la URL, no en el body   Largo: 64 |


#### Respuesta <a id="respuesta-consultar-estado"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["amount *Number*"]
  c_0_1["Monto de la transacción. Solo en caso de dolar acepta 2 decimales. Largo máximo: 17"]
  c_1_0["status *String*"]
  c_1_1["Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED). Larg..."]
  c_2_0["buy\_order *String*"]
  c_2_1["Orden de compra. Largo máximo: 26"]
  c_3_0["details\(\).session\_id *String*"]
  c_3_1["ID de sesión de la compra. Largo máximo: 61"]
  c_4_0["card\_detail cardDetail"]
  c_4_1["Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente."]
  c_5_0["card\_detail.card\_number *String*"]
  c_5_1["Los últimos 4 dígitos de la tarjeta usada en la transacción. Largo máximo: 19"]
  c_6_0["accounting\_date *String*"]
  c_6_1["Fecha contable de la transacción en formato MMYY."]
  c_7_0["transaction\_date *ISO8601*"]
  c_7_1["Fecha de la transacción."]
  c_8_0["details\(\).buy\_order *String*"]
  c_8_1["Número de orden de compra. Largo máximo: 26"]
  c_9_0["details\(\).authorization\_code *String*"]
  c_9_1["Código de autorización de la transacción de pago. Largo máximo: 6"]
  c_10_0["details\(\).payment\_type\_code *String*"]
  c_10_1["Indica el tipo de tarjeta utilizada. VD = Venta débito VN = Venta normal VP = Venta prepago VC = Venta en cuotas SI =..."]
  c_11_0["details\(\).installment\_type *String*"]
  c_11_1["Identificador del tipo de cuota. CC = Cuota comercio CE = Cuota emisor Largo máximo: 2"]
  c_12_0["details\(\).response\_code\_reference *String*"]
  c_12_1["Código de respuesta de la autorización con valor de la marca. Detalles en el archivo Codigos de Respuesta y Glosa"]
  c_13_0["details\(\).glosa *String*"]
  c_13_1["Desglose de forma descriptiva del campo response\_code\_reference. Largo máximo: 256"]
  c_14_0["details\(\).installments\_number *Number*"]
  c_14_1["Número de cuotas de la transacción. Largo máximo: 2"]
  c_15_0["details\(\).prepaid\_balance *Decimal*"]
  c_15_1["Saldo de la tarjeta de prepago. Se envía solo si se informa saldo. Largo máximo: 17"]
  c_16_0["details\(\).sli *String*"]
  c_16_1["Dato para retornar solo para Mastercard, para el resto de las marcas el valor predeterminado es null. Este código es ..."]
  c_17_0["details\(\).tid *String*"]
  c_17_1["Identificador único asignado a una Transacción Largo máximo: 20"]
  c_18_0["details\(\).authentication\_mode *Number*"]
  c_18_1["Campo de uso futuro, por el momento se retornará 0. Entrega el resultado de la autenticación y Liability Shift: 1: Au..."]
```

| Tipo | Descripción |
|---|---|
| amount   *Number* | Monto de la transacción. Solo en caso de dolar acepta 2 decimales.   Largo máximo: 17 |
| status   *String* | Estado de la transacción (INITIALIZED, AUTHORIZED, REVERSED, FAILED, NULLIFIED, PARTIALLY\_NULLIFIED, CAPTURED).   Largo máximo: 64 |
| buy\_order   *String* | Orden de compra.   Largo máximo: 26 |
| details\[\].session\_id   *String* | ID de sesión de la compra.   Largo máximo: 61 |
| card\_detail   cardDetail | Objeto que contiene información de la tarjeta utilizado por el tarjetahabiente. |
| card\_detail.card\_number   *String* | Los últimos 4 dígitos de la tarjeta usada en la transacción.   Largo máximo: 19 |
| accounting\_date   *String* | Fecha contable de la transacción en formato MMYY. |
| transaction\_date   *ISO8601* | Fecha de la transacción. |
| details\[\].buy\_order   *String* | Número de orden de compra.   Largo máximo: 26 |
| details\[\].authorization\_code   *String* | Código de autorización de la transacción de pago.   Largo máximo: 6 |
| details\[\].payment\_type\_code   *String* | Indica el tipo de tarjeta utilizada.   VD = Venta débito   VN = Venta normal   VP = Venta prepago   VC = Venta en cuotas   SI = 3 cuotas sin interés   S2 = 2 cuotas sin interés   NC = N cuotas sin interés   Largo máximo: 2 |
| details\[\].installment\_type   *String* | Identificador del tipo de cuota.   CC = Cuota comercio   CE = Cuota emisor   Largo máximo: 2 |
| details\[\].response\_code\_reference   *String* | Código de respuesta de la autorización con valor de la marca. Detalles en el archivo Codigos de Respuesta y Glosa |
| details\[\].glosa   *String* | Desglose de forma descriptiva del campo response\_code\_reference.   Largo máximo: 256 |
| details\[\].installments\_number   *Number* | Número de cuotas de la transacción.   Largo máximo: 2 |
| details\[\].prepaid\_balance   *Decimal* | Saldo de la tarjeta de prepago. Se envía solo si se informa saldo.   Largo máximo: 17 |
| details\[\].sli   *String* | Dato para retornar solo para Mastercard, para el resto de las marcas el valor predeterminado es null. Este código es creado por el sistema del emisor de la tarjeta durante un proceso de seguridad llamado 3D Secure (3DS)   Su formato es 3 posiciones:   Posición 1: Protocolo de Seguridad = 2   Posición 2: Autenticación del Tarjetahabiente = 1 (comercio electrónico / Código de Seguridad)   Posición 3 = Indicador de Recolección UCAF (ECI).   Ejemplo de valores posibles: 210, 211, 212, 214, 216, 217 |
| details\[\].tid   *String* | Identificador único asignado a una Transacción   Largo máximo: 20 |
| details\[\].authentication\_mode   *Number* | Campo de uso futuro, por el momento se retornará 0.   Entrega el resultado de la autenticación y Liability Shift:   1: Autenticado 3DS y mantiene Liability Shift (Exitosa y el emisor es responsable).   2: Autenticado 3DS con pérdida de Liability Shift (Exitosa y la responsabilidad es del comercio).   0: No autenticó (Flujo actual de la transacción Completa).   Largo máximo: 20 |


### Reversar o anular una transacción <a id="reversar-o-anular-una-transaccion"></a>

```text
POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/refunds
Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
"commer_cecode": "597055555536",
"buyo_rder": "ordenCompra12345678",
"amount": 1000
}
```

```text
Respuesta Ok anulación:

HTTP CODE: 200
Content-Type: application/json

{
"type": "NULLIFIED",
"balance": 1000,
"glosa": "AUTORIZADO",
"authorization_code": "123456",
"authorization_date": "2019-03-20T20:18:20Z",
"nullified_amount": 1100,
"response_code_reference": "00"
}
```

```text
Respuesta Ok reversa:

HTTP CODE: 200
Content-Type: application/json

{
"type": "REVERSED"
}
```

```text
Respuesta con error:

HTTP CODE: 422

{
"error_message": "Amount to refund is bigger than authorized"
}
```

Permite generar el reembolso del total o parte del monto de una transacción completa. Dependiendo de la siguiente lógica de negocio la invocación a esta operación generará una reversa o una anulación:
- Si se especifica un valor menor al total en el campo "amount" se ejecutará siempre una anulación.
- Si se supera el tiempo máximo para ejecutar una reversa se ejecutará una anulación.
- Si no se ha dado ninguno de los casos anteriores se ejecutará una reversa.

**Endpoint:** `/rswebpaytransaction/api/webpay/v1.4/transactions/{token}/refunds`  

**Método:** `POST`
#### Parámetros de entrada <a id="parametros-de-entrada-reversar"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token *String*"]
  c_0_1["Token de la transacción. Debe enviarse en la URL, no en el body Largo: 64"]
  c_1_0["buy\_order *String*"]
  c_1_1["Orden de compra de la transacción que se requiere anular. Largo máximo: 26"]
  c_2_0["amount"]
  c_2_1["Monto que se desea anular o reversar de la transacción. Monto entero para transacciones en peso. Solo dólar acepta 2 ..."]
  c_3_0["commerce\_code *Number*"]
  c_3_1["Código de comercio de la tienda mall que realizó la transacción. Largo máximo: 12"]
```

| Tipo | Descripción |
|---|---|
| token   *String* | Token de la transacción. Debe enviarse en la URL, no en el body   Largo: 64 |
| buy\_order   *String* | Orden de compra de la transacción que se requiere anular.   Largo máximo: 26 |
| amount | Monto que se desea anular o reversar de la transacción. Monto entero para transacciones en peso. Solo dólar acepta 2 decimales.   Largo máximo: 17 |
| commerce\_code   *Number* | Código de comercio de la tienda mall que realizó la transacción.   Largo máximo: 12 |


#### Respuesta <a id="respuesta-reversar"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["type *String*"]
  c_0_1["Tipo de reembolso (REVERSE, NULLIFY). Largo máximo: 10"]
  c_1_0["balance *Decimal*"]
  c_1_1["Saldo actualizado de la transacción (considera la venta menos el monto anulado). Solo viene en caso de anulación. Lar..."]
  c_2_0["Glosa *String*"]
  c_2_1["Desglose de forma descriptiva del campo response\_code\_reference. Largo máximo: 256"]
  c_3_0["authorization\_code *String*"]
  c_3_1["Código de autorización de la anulación. Solo viene en caso de anulación. Largo máximo: 6"]
  c_4_0["authorization\_date *String*"]
  c_4_1["Fecha y hora de la anulación. Solo viene en caso de anulación."]
  c_5_0["nullified\_amount *Decimal*"]
  c_5_1["Monto anulado. Solo viene en caso de anulación. Largo máximo: 17"]
  c_6_0["response\_code\_reference *String*"]
  c_6_1["Código de resultado de la anulación. Si es exitoso es 00, de lo contrario la anulación no fue realizada. Solo viene e..."]
```

| Tipo | Descripción |
|---|---|
| type   *String* | Tipo de reembolso (REVERSE, NULLIFY).   Largo máximo: 10 |
| balance   *Decimal* | Saldo actualizado de la transacción (considera la venta menos el monto anulado).   Solo viene en caso de anulación.   Largo máximo: 17 |
| Glosa   *String* | Desglose de forma descriptiva del campo response\_code\_reference.   Largo máximo: 256 |
| authorization\_code   *String* | Código de autorización de la anulación.   Solo viene en caso de anulación.   Largo máximo: 6 |
| authorization\_date   *String* | Fecha y hora de la anulación.   Solo viene en caso de anulación. |
| nullified\_amount   *Decimal* | Monto anulado.   Solo viene en caso de anulación.   Largo máximo: 17 |
| response\_code\_reference   *String* | Código de resultado de la anulación. Si es exitoso es 00, de lo contrario la anulación no fue realizada.   Solo viene en caso de anulación.   Largo máximo: 2 |


### Verificación de cuenta <a id="verificacion-de-cuenta"></a>

```text
POST /rswebpaytransaction/api/webpay/v1.4/account-verify
Tbk-Api-Key-Id: 597055555530
Tbk-Api-Key-Secret: 579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C
Content-Type: application/json

{
"card_detail": {
"card_number": "4455963807664298X",
"card_expiration_date": "",
"cvv": ""
},
"eci": "05",
"authentication_value": "kAkBBEkGVAAAAAH0FSJWdQAAAAA=",
"trans_status": "Y",
"message_version": "2.2.0",
"ds_trans_id": "de8ad526-8835-47fc-b8b9-2e38ccdf022",
"commerce_code": 597038367138
}
```

```text
Respuesta Ok:

HTTP CODE: 200
Content-Type: application/json

{
"cardnumber": "XXXXXXXXXXXX0000",
"responsecode": "00",
"glosa": "Transaccion Aprobada",
"fechahoraconsulta": "14/04/2025 15:30:01"
}
```

```text
Respuesta con error:

HTTP CODE: 422
Content-Type: application/json

{
"mensaje": "commerce mall does not have the contracted product"
}
```

Permite realizar la validación de la tarjeta con la marca. Se verifica que la tarjeta está activa, sea legítima y tenga fondos disponibles. Esta transacción no tiene un recargo en la cuenta, y permite a comercios confirmar la validez de los datos de pago antes de procesar transacciones definitivas.
**Endpoint:** `/rswebpaytransaction/api/webpay/v1.4/account-verify`  

**Método:** `POST`
#### Parámetros de entrada <a id="parametros-de-entrada-verificacion"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["card\_detail.cvv *String*"]
  c_0_1["Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está físicamente presente La..."]
  c_1_0["card\_detail.card\_number *String*"]
  c_1_1["Número de tarjeta. Largo máximo: 20"]
  c_2_0["card\_detail.card\_expiration\_date *String*"]
  c_2_1["Fecha de expiración de la tarjeta con la que se realiza la transacción. Formato MM/YY. Largo máximo: 5"]
  c_3_0["eci *String*"]
  c_3_1["Valor específico del sistema de pago proporcionado por la ACS para indicar los resultados de intentar autenticar al T..."]
  c_4_0["authentication\_value *String*"]
  c_4_1["Valor específico del sistema de pago proporcionado como parte del registro ACS para cada DS compatible. Largo máximo: 28"]
  c_5_0["message\_version *String*"]
  c_5_1["Versión del protocolo 3DS utilizado. Largo máximo: 8"]
  c_6_0["trans\_status *String*"]
  c_6_1["Indica si una transacción califica como una transacción autenticada o verificación de cuenta. Puedes revisar los valo..."]
  c_7_0["ds\_trans\_id *String*"]
  c_7_1["Identificador único asignado por el DS para identificar una transacción. Largo máximo: 36"]
  c_8_0["commerce\_code *Number*"]
  c_8_1["Código de comercio de la tienda mall que realizó la transacción. Largo máximo: 12"]
```

| Tipo | Descripción |
|---|---|
| card\_detail.cvv   *String* | Código que se utiliza como método de seguridad en transacciones en las que la tarjeta no está físicamente presente   Largo máximo: 4 |
| card\_detail.card\_number   *String* | Número de tarjeta.   Largo máximo: 20 |
| card\_detail.card\_expiration\_date   *String* | Fecha de expiración de la tarjeta con la que se realiza la transacción. Formato MM/YY.   Largo máximo: 5 |
| eci   *String* | Valor específico del sistema de pago proporcionado por la ACS para indicar los resultados de intentar autenticar al Titular de la Tarjeta. Puedes revisar los valores posibles en [esta tabla](#eci).   Largo máximo: 2 |
| authentication\_value   *String* | Valor específico del sistema de pago proporcionado como parte del registro ACS para cada DS compatible.   Largo máximo: 28 |
| message\_version   *String* | Versión del protocolo 3DS utilizado.   Largo máximo: 8 |
| trans\_status   *String* | Indica si una transacción califica como una transacción autenticada o verificación de cuenta. Puedes revisar los valores posibles en [esta tabla](#trans_status).   Largo máximo: 1 |
| ds\_trans\_id   *String* | Identificador único asignado por el DS para identificar una transacción.   Largo máximo: 36 |
| commerce\_code   *Number* | Código de comercio de la tienda mall que realizó la transacción.   Largo máximo: 12 |


#### Respuesta <a id="respuesta-verificacion"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Tipo</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["card\_number *String*"]
  c_0_1["Número de la tarjeta. Largo máximo: 20"]
  c_1_0["response\_code *String*"]
  c_1_1["Código de respuesta asociado a la verificación de la cuenta."]
  c_2_0["glosa *String*"]
  c_2_1["Desglose de forma descriptiva del campo response\_code. Largo máximo: 256"]
  c_3_0["fecha\_hora\_consulta *ISO8601*"]
  c_3_1["Fecha de la transacción con el siguiente formato de ejemplo '2019-03-20T20:18:20Z'."]
```

| Tipo | Descripción |
|---|---|
| card\_number   *String* | Número de la tarjeta.   Largo máximo: 20 |
| response\_code   *String* | Código de respuesta asociado a la verificación de la cuenta. |
| glosa   *String* | Desglose de forma descriptiva del campo response\_code.   Largo máximo: 256 |
| fecha\_hora\_consulta   *ISO8601* | Fecha de la transacción con el siguiente formato de ejemplo "2019-03-20T20:18:20Z". |


## Tablas de definiciones <a id="tablas-de-definiciones"></a>

### post\_entry\_mod <a id="post_entry_mod"></a>

Las siguientes tablas describen los posibles valores para el campo **post\_entry\_mod** según la marca utilizada.
**Marca Visa**
```mermaid
block-beta
columns 2
  h_0["<b>Valor</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["010 o 810"]
  c_0_1["Ventas únicas y primeras transacciones tipo CIT"]
  c_1_0["010"]
  c_1_1["Primeras transacciones tipo MIT"]
  c_2_0["100"]
  c_2_1["Subsecuentes tipo CIT y MIT"]
```

| Valor | Descripción |
|---|---|
| 010 o 810 | Ventas únicas y primeras transacciones tipo CIT |
| 010 | Primeras transacciones tipo MIT |
| 100 | Subsecuentes tipo CIT y MIT |


**Marca Mastercard**
```mermaid
block-beta
columns 2
  h_0["<b>Valor</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["810"]
  c_0_1["Ventas únicas y primeras transacciones tipo CIT"]
  c_1_0["100"]
  c_1_1["Primeras transacciones tipo MIT"]
  c_2_0["100"]
  c_2_1["Subsecuentes tipo CIT y MIT"]
```

| Valor | Descripción |
|---|---|
| 810 | Ventas únicas y primeras transacciones tipo CIT |
| 100 | Primeras transacciones tipo MIT |
| 100 | Subsecuentes tipo CIT y MIT |


**Marca Amex**
```mermaid
block-beta
columns 2
  h_0["<b>Valor</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["010 o 810"]
  c_0_1["Ventas únicas"]
```

| Valor | Descripción |
|---|---|
| 010 o 810 | Ventas únicas |


### eci <a id="eci"></a>

La siguiente tabla describe los posibles valores para el campo **eci** según el tipo de autenticación.
```mermaid
block-beta
columns 4
  h_0["<b>Marca</b>"]
  h_1["<b>Autenticación exitosa</b>"]
  h_2["<b>Intento de autenticación</b>"]
  h_3["<b>Transacción no autenticada</b>"]
  c_0_0["VISA"]
  c_0_1["05"]
  c_0_2["06"]
  c_0_3["07"]
  c_1_0["MASTERCARD"]
  c_1_1["02"]
  c_1_2["01"]
  c_1_3["00"]
  c_2_0["AMEX"]
  c_2_1["05"]
  c_2_2["06"]
  c_2_3["07"]
```

| Marca | Autenticación exitosa | Intento de autenticación | Transacción no autenticada |
|---|---|---|---|
| VISA | 05 | 06 | 07 |
| MASTERCARD | 02 | 01 | 00 |
| AMEX | 05 | 06 | 07 |


### trans\_status <a id="trans_status"></a>

La siguiente tabla describe los posibles valores para el campo **trans\_status** según el tipo de autenticación.
**Marca Visa**
```mermaid
block-beta
columns 2
  h_0["<b>Valor</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["Y"]
  c_0_1["La transacción es elegible para autenticación / Transacción exitosa"]
  c_1_0["A"]
  c_1_1["Transacción con intento de autenticación"]
  c_2_0["N"]
  c_2_1["No autenticada"]
  c_3_0["C"]
  c_3_1["Desafío requerido para autenticar al titular de la tarjeta / Primera respuesta de autenticación exitosa"]
  c_4_0["R"]
  c_4_1["Autenticación rechazada"]
  c_5_0["D"]
  c_5_1["Se requiere desafío, autenticación desacoplada"]
  c_6_0["U"]
  c_6_1["No se pudo realizar la autenticación (generalmente indica error del sistema)"]
  c_7_0["I"]
  c_7_1["Solo informativo, indica transacción con algún tipo de exención"]
  c_8_0["null"]
  c_8_1["Para transacciones no autenticadas"]
```

| Valor | Descripción |
|---|---|
| Y | La transacción es elegible para autenticación / Transacción exitosa |
| A | Transacción con intento de autenticación |
| N | No autenticada |
| C | Desafío requerido para autenticar al titular de la tarjeta / Primera respuesta de autenticación exitosa |
| R | Autenticación rechazada |
| D | Se requiere desafío, autenticación desacoplada |
| U | No se pudo realizar la autenticación (generalmente indica error del sistema) |
| I | Solo informativo, indica transacción con algún tipo de exención |
| null | Para transacciones no autenticadas |


### identify\_initiated\_trx <a id="identify_initiated_trx"></a>

La siguiente tabla describe los posibles valores para el campo **identify\_initiated\_trx** según quien inicia la transacción.
```mermaid
block-beta
columns 2
  h_0["<b>Valor</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["0"]
  c_0_1["Venta única"]
  c_1_0["1"]
  c_1_1["Primera CIT"]
  c_2_0["2"]
  c_2_1["Primera CIT recurrencia MIT"]
  c_3_0["3"]
  c_3_1["Subsecuente CIT"]
  c_4_0["4"]
  c_4_1["Recurrente MIT"]
```

| Valor | Descripción |
|---|---|
| 0 | Venta única |
| 1 | Primera CIT |
| 2 | Primera CIT recurrencia MIT |
| 3 | Subsecuente CIT |
| 4 | Recurrente MIT |
