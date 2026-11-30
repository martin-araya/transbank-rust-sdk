---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/patpasscomercio
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:25.109567Z'
content_hash: 9610289b43b2ab898593e086d01953b775d34ff16068772ab9d1d32060892fb1
breadcrumbs: []
parent: null
order: 5
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:25.109567+00:00'
---

# Patpass Rest <a id="patpass-rest"></a>

## Patpass Comercio <a id="patpass-comercio"></a>

### Ambientes y credenciales <a id="ambientes-y-credenciales"></a>

La API REST de Patpass está protegida para garantizar que solamente comercios autorizados por
              Transbank hagan uso de las operaciones disponibles. La seguridad esta implementada mediante los siguientes
              mecanismos:
- Canal seguro a través de TLSv1.2 para la comunicación del cliente con Webpay.
- Autenticación y autorización mediante el intercambio de headers
                `Commercecode` y `Authorization`.

**Ambiente de Producción**
Las URLs de endpoints de producción están alojados dentro de
              [https://www.pagoautomaticocontarjetas.cl//](https://www.pagoautomaticocontarjetas.cl//).
```text
// Host: https://www.pagoautomaticocontarjetas.cl/
```

```text
// Host: https://www.pagoautomaticocontarjetas.cl/
```

```text
// Host: https://www.pagoautomaticocontarjetas.cl/
```

```text
# Host: https://www.pagoautomaticocontarjetas.cl/
```

```text
# Host: https://www.pagoautomaticocontarjetas.cl/
```

```text
Host: https://www.pagoautomaticocontarjetas.cl/
```

```text
// Host: https://pagoautomaticocontarjetas.cl/
```

**Ambiente de Integración**
Las URLs de endpoints de integración están alojados dentro de
              [https://pagoautomaticocontarjetasint.transbank.cl//](https://pagoautomaticocontarjetasint.transbank.cl//).
Consulta [la documentación para conocer las
                tarjetas de prueba que funcionan en
                el ambiente de integración](https://www.transbankdevelopers.cl/documentacion/como_empezar#ambientes).
```text
// Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

```text
// Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

```text
// Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

```text
# Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

```text
# Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

```text
// Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

```text
Host: https://pagoautomaticocontarjetasint.transbank.cl/
```

### Credenciales del Comercio <a id="credenciales-del-comercio"></a>

```text
// Commercecode: 28299257
// Authorization: cxxXQgGD9vrVe4M41FIt
```

```text
// Commercecode: 28299257
// Authorization: cxxXQgGD9vrVe4M41FIt
```

```text
// Commercecode: 28299257
// Authorization: cxxXQgGD9vrVe4M41FIt
```

```text
# Commercecode: 28299257
# Authorization: cxxXQgGD9vrVe4M41FIt
```

```text
# Commercecode: 28299257
# Authorization: cxxXQgGD9vrVe4M41FIt
```

```text
// Commercecode: 28299257
// Authorization: cxxXQgGD9vrVe4M41FIt
```

```text
Commercecode: 28299257
Authorization: cxxXQgGD9vrVe4M41FIt
Content-Type: application/json
```

### Iniciar Inscripción <a id="iniciar-inscripcion"></a>

Para iniciar una inscripción debes llamar al método `Inscription.start`
**Inscription.start()**
Permite gatillar el inicio del proceso de inscripción. Los datos ingresados serán precargados
              en el formulario al momento de mostrarse.
```text
// Versión 3.x del SDK
PatpassComercio.Inscription inscription = new PatpassComercio.Inscription(new PatpassOptions(IntegrationCommerceCodes.PATPASS_COMERCIO, IntegrationApiKeys.PATPASS_COMERCIO, IntegrationType.TEST));
final PatpassComercioInscriptionStartResponse response = inscription.start(url,
                    name,
                    firstLastName,
                    secondLastName,
                    rut,
                    serviceId,
                    finalUrl,
                    maxAmount,
                    phoneNumber,
                    mobileNumber,
                    patpassName,
                    personEmail,
                    commerceEmail,
                    address,
                    city);

// Versión 2.x del SDK
final PatpassComercioInscriptionStartResponse response = PatpassComercio.Inscription.start(
    'http://misitio.cl/finalizar_suscripcion',          // URL
    'Diego',                                            // Nombre
    'Sanchez',                                          // Primer apellido
    'Valdovinos',                                       // Segundo apellido
    '12345678-9',                                       // Rut
    '323123',                                           // Id de servicio
    'http://misitio.cl/voucher',                        // URL Final
    0,                                                  // Monto máximo
    '57508624',                                         // Teléfono fijo
    '57508624',                                         // Teléfono celular
    'Help - 8050014',                                   // Nombre PatPass
    'persona@test.cl',                                  // Email Persona
    'comercio@test.cl',                                 // Email Comercio
    'Merced 156, Santiago, Chile',                      // Dirección
    'Santiago'                                          // Ciudad
);
```

```text
$response = PatpassComercio\Inscription::start(
    'http://misitio.cl/finalizar_suscripcion',          // URL
    'Diego',                                            // Nombre
    'Sanchez',                                          // Primer apellido
    'Valdovinos',                                       // Segundo apellido
    '12345678-9',                                       // Rut
    '323123',                                           // Id de servicio
    'http://misitio.cl/voucher',                        // URL Final
    0,                                                  // Monto máximo
    '57508624',                                         // Teléfono fijo
    '57508624',                                         // Teléfono celular
    'Help - 8050014',                                   // Nombre PatPass
    'persona@test.cl',                                  // Email Persona
    'comercio@test.cl',                                 // Email Comercio
    'Merced 156, Santiago, Chile',                      // Dirección
    'Santiago'                                          // Ciudad
);
```

```text
// Versión 4.x del SDK
var inscription = new Inscription(new Options(IntegrationCommerceCodes.PATPASS_COMERCIO, IntegrationApiKeys.PATPASS_COMERCIO, PatpassComercioIntegrationType.Test));
var result = inscription.Start(
    url: 'http://misitio.cl/finalizar_suscripcion',
    name: 'Diego',
    fLastname: 'Sanchez',
    sLastname: 'Valdovinos',
    rut: '12345678-9',
    serviceId: '323123',
    finalUrl: 'http://misitio.cl/voucher',
    maxAmount: 0,
    phoneNumber: '57508624',
    mobileNumber: '57508624',
    patpassName: 'Help - 8050014',
    personEmail: 'persona@test.cl',
    commerceEmail: 'comercio@test.cl',
    address: 'Merced 156, Santiago, Chile',
    city: 'Santiago'
);

// Versión 3.x del SDK
var response = Inscription.Start(
    url: 'http://misitio.cl/finalizar_suscripcion',
    name: 'Diego',
    fLastname: 'Sanchez',
    sLastname: 'Valdovinos',
    rut: '12345678-9',
    serviceId: '323123',
    finalUrl: 'http://misitio.cl/voucher',
    maxAmount: 0,
    phoneNumber: '57508624',
    mobileNumber: '57508624',
    patpassName: 'Help - 8050014',
    personEmail: 'persona@test.cl',
    commerceEmail: 'comercio@test.cl',
    address: 'Merced 156, Santiago, Chile',
    city: 'Santiago'
);
```

```text
@url = "https://callback_url/resultado/de/la/transaccion"
@name = "Nombre"
@first_last_name = "Primer Apellido"
@second_last_name = "Segundo Apellido"
@rut = "11111111-1"
@service_id = "Identificador del servicio unico de suscripción"
@final_url = "https://callback/final/comprobante/transacción"
@max_amount = 10000; # monto máximo de la suscripció
@phone_number = "numero telefono fijo de suscrito"
@mobile_number = "numero de telefono móvil de suscrito"
@patpass_name = "Nombre asignado a la suscripción"
@person_email = "Correo de suscrito"
@commerce_email = "Correo de comercio"
@address = "Dirección de Suscrito"
@city = "Ciudad de suscrito"

## Versión 2.x del SDK
@inscription = Transbank::Patpass::PatpassComercio::Inscription.new()
@resp = @inscription.start(
      @url,
      @name,
      @first_last_name,
      @second_last_name,
      @rut,
      @service_id,
      @final_url,
      @max_amount,
      @phone_number,
      @mobile_number,
      @patpass_name,
      @person_email,
      @commerce_email,
      @address,
      @city
    )

## Versión 1.x del SDK
@resp  = Transbank::Patpass::PatpassComercio::Inscription::start(
    url: @url,
    name: @name,
    first_last_name: @first_last_name,
    second_last_name: @second_last_name,
    rut: @rut,
    service_id: @service_id,
    final_url: @final_url,
    max_amount: @max_amount,
    phone_number: @phone_number,
    mobile_number: @mobile_number,
    patpass_name: @patpass_name,
    person_email: @person_email,
    commerce_email: @commerce_email,
    address: @address,
    city: @city
)
```

```text
return_url = "https://callback_url/resultado/de/la/transaccion"
name = "Nombre"
first_last_name = "Primer Apellido"
second_last_name = "Segundo Apellido"
rut = "11111111-1"
service_id = "Identificador del servicio unico de suscripción"
final_url = "https://callback/final/comprobante/transacción"
max_amount = 10000; # monto máximo de la suscripció
phone_number = "numero telefono fijo de suscrito"
mobile_number = "numero de telefono móvil de suscrito"
patpass_name = "Nombre asignado a la suscripción"
person_email = "Correo de suscrito"
commerce_mail = "Correo de comercio"
address = "Dirección de Suscrito"
city = "Ciudad de suscrito"

## Versión 3.x del SDK
ins = Inscription(PatpassComercioOptions(IntegrationCommerceCodes.PATPASS_COMERCIO, IntegrationApiKeys.PATPASS_COMERCIO, IntegrationType.TEST))
resp = ins.start(return_url, name, first_last_name, second_last_name, rut, service_id, None,
                                       max_amount, phone_number, mobile_number, patpass_name,
                                       person_email, commerce_mail, address, city)
## Versión 2.x del SDK
resp = Inscription.start(return_url, name, first_last_name, second_last_name, rut, service_id, final_url,
                                       max_amount, phone_number, mobile_number, patpass_name,
                                       person_email, commerce_mail, address, city)
```

```text
var returnUrl = "https://callback_url/resultado/de/la/transaccion"
var name = "Nombre";
var firstLastName = "Primer Apellido";
var secondLastName = "Segundo Apellido";
var rut = 11111111-1;;
var serviceId = "Identificador del servicio único de suscripción";
var finalUrl = "https://callback/final/comprobante/transaccion";
var maxAmount = 10000; // Monto máximo de la suscripción
var phoneNumber = "Número teléfono fijo de suscrito";
var mobileNumber = "Número teléfono móvil de suscrito";
var patpassName = "Nombre asignado a la suscripción";
var personEmail = "Correo de suscrito";
var commerceEmail = "Correo de comercio";
var address = "Dirección de suscrito";
var city = "Ciudad de suscrito";

const response = await new PatpassComercio.Inscription().start(
  returnUrl,
  name,
  firstLastName,
  secondLastName,
  rut,
  serviceId,
  finalUrl,
  maxAmount,
  phoneNumber,
  mobileNumber,
  patpassName,
  personEmail,
  commerceEmail,
  address,
  city
);
```

```text
POST restpatpass/v1/services/patInscription
Commercecode: 28299257
Authorization: cxxXQgGD9vrVe4M41FIt
Content-Type: application/json
{
    "url": "http://misitio.cl/finalizar_suscripcion",
    "nombre": "Diego",
    "pApellido": "Sanchez",
    "sApellido": "Valdovinos",
    "rut": "12345678-9",
    "serviceId": "323123",
    "finalUrl": "http://misitio.cl/voucher",
    "commerceCode": "28299257",
    "montoMaximo": "",
    "telefonoFijo": "57508624",
    "telefonoCelular": "57508624",
    "nombrePatPass": "Help - 8050014",
    "correoPersona": "persona@test.cl",
    "correoComercio": "comercio@test.cl",
    "direccion": "Merced 156, Santiago, Chile",
    "ciudad": "Santiago"
}
```

**Parámetros Inscription.start**
```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["url * String *"]
  c_0_1["URL de retorno del comercio (no permite 'localhost' ni '127.0.0.1')"]
  c_1_0["firstName * String *"]
  c_1_1["Nombre del tarjetahabiente"]
  c_2_0["fLastname * String *"]
  c_2_1["Apellido paterno del tarjetahabiente"]
  c_3_0["sLastname * String *"]
  c_3_1["Apellido materno del tarjetahabiente"]
  c_4_0["rut * String *"]
  c_4_1["Rut del tarjetahabiente (solo rut válidos o '11111111-1' para pruebas)"]
  c_5_0["serviceId * String *"]
  c_5_1["ID del servicio del tarjetahabiente"]
  c_6_0["finalUrl * String *"]
  c_6_1["Url final de la inscripción (no permite 'localhost' ni '127.0.0.1')"]
  c_7_0["maxAmount * String *"]
  c_7_1["Monto máximo del PAT a inscribir"]
  c_8_0["phoneNumber * String *"]
  c_8_1["Teléfono fijo del tarjetahabiente"]
  c_9_0["mobileNumber * String *"]
  c_9_1["Teléfono celular del tarjetahabiente"]
  c_10_0["patPassName * String *"]
  c_10_1["Nombre del PAT"]
  c_11_0["userEmail * String *"]
  c_11_1["Correo al tarjetahabiente con la suscripción"]
  c_12_0["commerceEmail * String *"]
  c_12_1["Correo para el comercio con el comprobante de suscripción"]
  c_13_0["userAddress * String *"]
  c_13_1["Dirección del tarjetahabiente"]
  c_14_0["userCity * String *"]
  c_14_1["Ciudad del tarjetahabiente"]
```

| Nombre     * tipo * | Descripción |
|---|---|
| url     * String * | URL de retorno del comercio (no permite 'localhost' ni '127.0.0.1') |
| firstName     * String * | Nombre del tarjetahabiente |
| fLastname     * String * | Apellido paterno del tarjetahabiente |
| sLastname     * String * | Apellido materno del tarjetahabiente |
| rut     * String * | Rut del tarjetahabiente (solo rut válidos o '11111111-1' para pruebas) |
| serviceId     * String * | ID del servicio del tarjetahabiente |
| finalUrl     * String * | Url final de la inscripción (no permite 'localhost' ni '127.0.0.1') |
| maxAmount     * String * | Monto máximo del PAT a inscribir |
| phoneNumber     * String * | Teléfono fijo del tarjetahabiente |
| mobileNumber     * String * | Teléfono celular del tarjetahabiente |
| patPassName     * String * | Nombre del PAT |
| userEmail     * String * | Correo al tarjetahabiente con la suscripción |
| commerceEmail     * String * | Correo para el comercio con el comprobante de suscripción |
| userAddress     * String * | Dirección del tarjetahabiente |
| userCity     * String * | Ciudad del tarjetahabiente |


**Respuesta Inscription.start**
```text
response.getToken();
response.getUrl();
```

```text
$response->token;
$response->url;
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
response.token;
response.url;
```

```text
## Versión 3.x del SDK
response['token']
respone['url']

## Versión 2.x del SDK
response.token
respone.url
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["token * xs:string *"]
  c_0_1["Token de la transacción. Largo: 64."]
  c_1_0["url * xs:string *"]
  c_1_1["URL de formulario de pago Patpass Comercio. Largo máximo: 256."]
```

| Nombre     * tipo * | Descripción |
|---|---|
| token     * xs:string * | Token de la transacción. Largo: 64. |
| url     * xs:string * | URL de formulario de pago Patpass Comercio. Largo máximo: 256. |


**Mensajes de error**
```mermaid
block-beta
columns 2
  h_0["<b>Código</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["-1"]
  c_0_1["Error interno"]
  c_1_0["-101"]
  c_1_1["URL final incorrecta"]
  c_2_0["-102"]
  c_2_1["URL retorno incorrecta"]
  c_3_0["-103"]
  c_3_1["Nombre Incorrecto"]
  c_4_0["-104"]
  c_4_1["Apellido Paterno incorrecto"]
  c_5_0["-105"]
  c_5_1["Apellido Materno incorrecto"]
  c_6_0["-106"]
  c_6_1["Rut inválido"]
  c_7_0["-107"]
  c_7_1["Id de Servicio incorrecto"]
  c_8_0["-108"]
  c_8_1["Código de comercio inválido"]
  c_9_0["-109"]
  c_9_1["Monto tope inválido"]
  c_10_0["-110"]
  c_10_1["Headers de autentificación requeridos"]
  c_11_0["-111"]
  c_11_1["Headers de autentificación erróneos"]
```

| Código | Descripción |
|---|---|
| -1 | Error interno |
| -101 | URL final incorrecta |
| -102 | URL retorno incorrecta |
| -103 | Nombre Incorrecto |
| -104 | Apellido Paterno incorrecto |
| -105 | Apellido Materno incorrecto |
| -106 | Rut inválido |
| -107 | Id de Servicio incorrecto |
| -108 | Código de comercio inválido |
| -109 | Monto tope inválido |
| -110 | Headers de autentificación requeridos |
| -111 | Headers de autentificación erróneos |


La respuesta de este método se debe utilizar para crear un campo de nombre
              `tokenComercio` en un formulario, al cual se le asigna el valor de `token` y debe
              ser enviado a `url`.
```text
<form action="<Insertar URL aquí>" method="post" name="tokenForm">
    <input type="hidden" name="tokenComercio" value="<Insertar token aquí>">
    <input type="submit" class="btn btn-success" value="Inscribirse en Patpass Comercio">
</form>
```

```text
<form method="POST" action="$res['url']">
  <input type="hidden" name="tokenComercio" value="$res['token']"/>
  <input type="submit" value="Iniciar inscripcion"/>
</form>
```

```text
<form method="POST" action="@ViewBag.Url">
  <input type="hidden" name="tokenComercio" value="@ViewBag.Token"/>
  <input type="submit"value="Iniciar inscripcion"/>
</form>
```

```text
<form action="${model.url}" method="post" name="tokenForm">
  <input type="hidden" name="tokenComercio" value="${model.tbk_token}"/>
  <input type="submit" class="btn btn-success" value="Iniciar inscripcion"/>
</form>
```

```text
<form action="<%= @resp.url %>"method="post">
  <input type="hidden" name="tokenComercio" value="<%= @resp.token %>"/>
  <input type="submit"> value="Iniciar inscripcion"/>
</form>
```

```text
<form action="{ { response.url } }"method="POST">
  <input type="hidden" name="tokenComercio" value="{ { response.token } }"/>
  <input type="submit"> value="Iniciar inscripcion"/>
</form>
```

```text
<form action="${response.url}"method="POST">
  <input type="hidden" name="tokenComercio" value="${response.token}"/>
  <input type="submit"> value="Iniciar inscripcion"/>
</form>
```

### Estado de una Inscripción <a id="estado-de-una-inscripcion"></a>

Para finalizar el proceso de inscripción se debe llamar a `Inscription.status`
**Inscription.status**
Este método permite finalizar el proceso de inscripción del PAT asociado al
              token que se generó en la inscripción
La respuesta del método contiene el estado y la URL para desplegar el voucher.
```text
// Versión 3.x del SDK

PatpassComercio.Inscription inscription = new PatpassComercio.Inscription(new PatpassOptions(IntegrationCommerceCodes.PATPASS_COMERCIO, IntegrationApiKeys.PATPASS_COMERCIO, IntegrationType.TEST));
final PatpassComercioTransactionStatusResponse response = inscription.status(token);

// Versión 2.x del SDK
final PatpassComercioTransactionStatusResponse response =
    PatpassComercio.Transaction.status(token);
```

```text
$response = PatpassComercio\Inscription::getStatus($token);
```

```text
// Versión 4.x del SDK
var inscription = new Inscription(new Options(IntegrationCommerceCodes.PATPASS_COMERCIO, IntegrationApiKeys.PATPASS_COMERCIO, PatpassComercioIntegrationType.Test));
var response = inscription.Status(token);

// Versión 3.x del SDK
var response = Inscription.Status(token);
```

```text
## Versión 2.x del SDK
@inscription = Transbank::Patpass::PatpassComercio::Inscription.new()
@resp = @inscription.status(token: @token)

## Versión 1.x del SDK
@response = Transbank::Patpass::PatpassComercio::Inscription::status(token)
```

```text
## Versión 3.x del SDK
ins = Inscription(PatpassComercioOptions(IntegrationCommerceCodes.PATPASS_COMERCIO, IntegrationApiKeys.PATPASS_COMERCIO, IntegrationType.TEST))
resp = ins.status(token)

## Versión 2.x del SDK
resp = Inscription.status(token)
```

```text
const j_token = request.body.j_token;

const response = await new PatpassComercio.Inscription().status(j_token);
```

```text
POST restpatpass/v1/services/status
Commercecode: 28299257
Authorization: cxxXQgGD9vrVe4M41FIt
Content-Type: application/json
{
    "token": "21383fe8ba4c4cdd9e18518daf4e9bcbaffd9e8e3ad4ec36f66ae2b4e80cc4b5"
}
```

**Parámetros Inscription.status**
Nombre   
 * tipo * | Descripción
              token   
 * String * | Token entregado al iniciar inscripción
**Respuesta Inscription.status**
```text
response.getVoucherUrl();
response.isAuthorized();
```

```text
$response->$status;
$response->$urlVoucher;
```

```text
response.Status;
response.UrlVoucher;
```

```text
response.status
response.voucher_url
```

```text
response.authorized;
response.voucherUrl;
```

```text
## Versión 3.x del SDK
response['status']
respone['voucher_url']

## Versión 2.x del SDK
response.status
response.voucher_url
```

```mermaid
block-beta
columns 2
  h_0["<b>Nombre * tipo *</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["authorized * string *"]
  c_0_1["Boolean representa estado de la transacción."]
  c_1_0["voucherUrl * string *"]
  c_1_1["URL para mostrar el voucher. Largo máximo: 256."]
```

| Nombre     * tipo * | Descripción |
|---|---|
| authorized     * string * | Boolean representa estado de la transacción. |
| voucherUrl     * string * | URL para mostrar el voucher. Largo máximo: 256. |


La respuesta de este método se debe utilizar para crear un campo de nombre
              `tokenComercio` en un formulario, al cual se le asigna el valor de `token` y debe
              ser enviado a `voucherUrl`.
```text
<form action="<Insertar URL aquí>" method="post" name="tokenForm">
    <input type="hidden" name="tokenComercio" value="<Insertar token aquí>">
    <input type="submit" class="btn btn-success" value="Inscribirse en Patpass Comercio">
</form>
```

```text
<form method="POST" action="$res['voucherUrl']">
  <input type="hidden" name="tokenComercio" value="$res['token']"/>
  <input type="submit" value="Ver voucher"/>
</form>
```

```text
<form method="POST" action="@ViewBag.voucherUrl">
  <input type="hidden" name="tokenComercio" value="@ViewBag.Token"/>
  <input type="submit"value="Ver voucher"/>
</form>
```

```text
<form action="${model.voucherUrl}" method="post" name="tokenForm">
  <input type="hidden" name="tokenComercio" value="${model.tbk_token}"/>
  <input type="submit" class="btn btn-success" value="Ver voucher"/>
</form>
```

```text
<form action="<%= @resp.voucherUrl %>"method="post">
  <input type="hidden" name="tokenComercio" value="<%= @resp.token %>"/>
  <input type="submit"> value="Ver voucher"/>
</form>
```

```text
<form action="{ { response.voucherUrl } }"method="POST">
  <input type="hidden" name="tokenComercio" value="{ { response.token } }"/>
  <input type="submit"> value="Ver voucher"/>
</form>
```

```text
<form action="${response.voucherUrl}"method="POST">
  <input type="hidden" name="tokenComercio" value="${response.token}"/>
  <input type="submit"> value="Ver voucher"/>
</form>
```