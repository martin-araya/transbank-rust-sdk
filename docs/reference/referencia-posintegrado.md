---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/posintegrado
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:32.570459Z'
content_hash: 9a41d127c4a022e569d90d35d36e19e4b90738df43db5b118d9a32a4bf377959
breadcrumbs: []
parent: null
order: 6
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:32.570459+00:00'
---

# POS Integrado <a id="pos-integrado"></a>

## Protocolo de Comunicación Caja - POS <a id="protocolo-de-comunicacion-caja---pos"></a>

La comunicación se realiza a través de un puerto serial `RS232`, a velocidades que van entre los 1200bps hasta 115200bps `8N1`
es decir `8` bits de datos, `N`ingún bit de paridad y `1` bit de parada.
![Diagrama de Comunicación Caja - POS](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posintegrado/diagrama-comunicacion-caja-pos.png)
```mermaid
block-beta
columns 2
  h_0["<b>Termino</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["``"]
  c_0_1["Indica el inicio de un mensaje (texto) *Hex*: `0x02`"]
  c_1_0["DATOS"]
  c_1_1["Corresponde al commando a enviar al POS o la respuesta de este"]
  c_2_0["``"]
  c_2_1["Indica el fin de un mensaje (texto) *Hex*: `0x03`"]
  c_3_0["`LRC`"]
  c_3_1["Es un byte que se concatena al final del mensaje `` y se calcula realizando la operación `XOR` byte a byte de `` + ``"]
  c_4_0["``"]
  c_4_1["Representa la recepción correcta del mensaje enviado *Hex*: `0x06`"]
  c_5_0["``"]
  c_5_1["Representa la incorrecta recepción del mensaje enviado, o que el `LRC` del mensaje recibido no corresponde con el env..."]
  c_6_0["Timeout1"]
  c_6_1["Es el tiempo de espera de la caja para recibir ``/`` por parte del POS Integrado antes de reintentar el envío del men..."]
  c_7_0["Timeout2"]
  c_7_1["Es el tiempo de espera de el POS para recibir ``/`` por parte de la Caja antes de reintentar el envío del mensaje de ..."]
```

| Termino | Descripción |
|---|---|
| `<STX>` | Indica el inicio de un mensaje (texto)    *Hex*: `0x02` |
| DATOS | Corresponde al commando a enviar al POS o la respuesta de este |
| `<ETX>` | Indica el fin de un mensaje (texto)    *Hex*: `0x03` |
| `LRC` | Es un byte que se concatena al final del mensaje `<ETX>` y se calcula realizando la operación `XOR` byte a byte de `<DATOS>` + `<ETX>` |
| `<ACK>` | Representa la recepción correcta del mensaje enviado    *Hex*: `0x06` |
| `<NAK>` | Representa la incorrecta recepción del mensaje enviado, o que el `LRC` del mensaje recibido no corresponde con el enviado.    *Hex*: `0x15` |
| Timeout1 | Es el tiempo de espera de la caja para recibir `<ACK>`/`<NAK>` por parte del POS Integrado antes de reintentar el envío del mensaje. |
| Timeout2 | Es el tiempo de espera de el POS para recibir `<ACK>`/`<NAK>` por parte de la Caja antes de reintentar el envío del mensaje de respuesta. |


### Ejemplo de cálculo del LRC <a id="ejemplo-de-calculo-lrc"></a>

Para este protocolo, el LRC se calcula sobre el contenido y el fin de texto, **excluyendo el inicio de texto (\<STX\>).**
**Comando de ejemplo: **.`<STX>0200|123|<ETX>`
**Desglose Hexadecimal:**
- `` <STX>: 0x02 `` (Se omite del cálculo)
- `` Datos (0200|123|): 0x30 0x32 0x30 0x30 0x7C 0x31 0x32 0x33 0x7C ``
- `` <ETX> : 0x03 ``


  ** Operación (XOR): ** Se realiza la operación XOR ( ^ ) byte a byte desde el primer dato hasta el :
`` (0x30 ^ 0x32 ^ 0x30 ^ 0x30 ^ 0x7C ^ 0x31 ^ 0x32 ^ 0x33 ^ 0x7C ^ 0x03) = 0x31 ``
**Resultado: ** El LRC calculado es **0x31** (hexadecimal) o **1** (ASCII).
   Por lo tanto, el mensaje completo para enviar al POS Integrado es:
`` <STX>                    DATOS                      <ETX>   LRC 0x02  0x30 0x32 0x30 0x30 0x7C 0x31 0x32 0x33 0x7C   0x03   0x31 ``
## Primeros pasos <a id="primeros-pasos"></a>

Para usar el SDK es necesario incluir las siguientes referencias.
```text
using Transbank.POSIntegrado;
using Transbank.Exceptions.CommonExceptions;
using Transbank.Exceptions.IntegradoExceptions;
using Transbank.Responses.CommonResponses;
using Transbank.Responses.IntegradoResponses;
```

```text
#include "transbank.h"
#include "transbank_serial_utils.h"
```

```text
import cl.transbank.pos.POSIntegrado;
import cl.transbank.pos.exceptions.common.*;
import cl.transbank.pos.exceptions.integrado.*;
import cl.transbank.pos.responses.common.*;
import cl.transbank.pos.responses.integrado.*;
```

```text
import POS from "transbank-pos-sdk-web";
```

### Listar puertos disponibles <a id="listar-puertos-disponibles"></a>

Si los respectivos drivers están instalados, entonces puedes usar la función `ListPorts()` del paquete
`Transbank.POS.Utils` en .NET, y el metodo `listPorts()` de la clase POS en Java, para identificar los puertos que se encuentren disponibles y seleccionar el que
corresponda con el puerto donde conectaste el POS Integrado.
```text
using Transbank.POSIntegrado;
//...
List<string> ports = POSIntegrado.Instance.ListPorts();
```

```text
#include "transbank_serial_utils.h"
//...
char *ports = list_ports();
```

```text
import cl.transbank.pos.POSIntegrado;
//...

POSIntegrado pos = new POSIntegrado();
List<String> ports = pos.listPorts();
```

```text
import POS from "transbank-pos-sdk-web";

POS.getPorts().then((ports) => {
    console.log('ports');
}).catch(() => {
    alert("No se pudo obtener puertos. ¿Está corriendo el servicio Transbank POS?");
})
```

### Abrir un puerto Serial <a id="abrir-un-puerto-serial"></a>

Para abrir un puerto serial y comunicarte con el POS Integrado, necesitarás el nombre del puerto (El cual puedes identificar usando [la función mencionada en el apartado anterior](https://www.transbankdevelopers.cl/referencia/posintegrado#listar-puertos-disponibles)). También necesitarás el baudrate al cual esta configurado el puerto serial del POS Integrado (Por defecto es 115200), y puedes obtener los distintos valores desde la clase `TbkBaudrates` del paquete `Transbank.POS.Utils` en .NET, y `cl.transbank.pos.utils.TbkBaudRate` en Java.
Si el puerto no puede ser abierto, se lanzará una exception `TransbankException` en .NET y Java.
```text
using Transbank.POSIntegrado;
//...
string portName = "COM3";
POSIntegrado.Instance.OpenPort(portName, 115200);
```

```text
#include "transbank.h"
#include "transbank_serial_utils.h"
//...
char *portName = "COM4";
int retval = open_port(portName, 115200);
if ( retval == TBK_OK ){
    //...
}
```

```text
import cl.transbank.pos.POSIntegrado;
//...

POSIntegrado pos = new POSIntegrado();
String port = "COM4";
pos.openPort(port);
```

```text
import POS from "transbank-pos-sdk-web";
POS.openPort("COM4").then((result) => {
    if (result === true) {
    alert("Conectado satisfactoriamente")
    } else {
    alert("No se pudo conectar conectado")
    }
}).catch(error => console.log(error))
```

### Cerrar un puerto Serial <a id="cerrar-un-puerto-serial"></a>

Al finalizar el uso del POS, o si se desea desconectar de la Caja se debe liberar el puerto serial abierto anteriormente.
```text
using Transbank.POSIntegrado;
//...
POSIntegrado.Instance.ClosePort();
```

```text
#include "transbank.h"
#include "transbank_serial_utils.h"
//...
retval = close_port();
if(retval == SP_OK){
    //...
}
```

```text
import cl.transbank.pos.POSIntegrado;
//...

POSIntegrado pos = new POSIntegrado();
pos.closePort();
```

```text
import POS from "transbank-pos-sdk-web";
POS.closePort();
```

## Mensajes <a id="mensajes"></a>

### Mensaje de Venta <a id="mensaje-de-venta"></a>

Este comando es enviado por la caja para solicitar la ejecución de una venta. Los siguientes parámetros deben ser enviados desde la caja:
- `Monto`: Monto en pesos informados al POS. Este parámetro es remitido a Transbank para realizar la autorización. 
- `` Número Ticket/Boleta ``: Este número es impreso por el POS en el voucher que se genera luego de la venta.
- `` Imprimir Voucher ``: Indica si el POS debe devolver el contenido del voucher en la respuesta de la transacción.

  - `1`: El POS incluye el voucher en la respuesta
  - `0`: El POS no incluye el voucher en la respuesta, por lo que será impreso por la máquina.
- `` Enviar Mensaje ``:Este parámetro indica al POS si debe enviar mensajes intermedios a la caja mientras se realiza el proceso de venta.

- Los mensajes intermedios que envía el POS y que deben ser mostrados por la Caja, deben corresponder según los siguientes códigos:

  - `78`: Lectura de Tarjeta.
  - `79`: Confirmación de Monto.
  - `80`: Selección de Cuotas.
  - `81`: Ingreso de Pinpass.
  - `82`: Envío de transacción a Transbank.

```text
using Transbank.POSIntegrado;
using Transbank.Responses.IntegradoResponse;
//...
Task<SaleResponse> response = POSIntegrado.Instance.Sale(amount, ticket);
```

```text
#include "transbank.h"
#include "transbank_serial_utils.h"
//...
char* response = sale(amount, ticket, false);
```

```text
import cl.transbank.pos.POSIntegrado;
import cl.transbank.pos.responses.integrado.*;
//...

POSIntegrado pos = new POSIntegrado();
SaleResponse response = pos.sale(amount, ticket, true);
```

```text
import POS from "transbank-pos-sdk-web";

POS.doSale(this.total, "ticket1").then((saleDetails) => {
    console.log(saleDetails);
    //Acá llega la respuesta de la venta. Si saleDetails.responseCode es 0, entonces la compra fue aprobada
    if (saleDetails.responseCode===0) {
    alert("Transacción aprobada", "", "success");
    } else {
    alert("Transacción rechazada o fallida")
    }
});
```

El resultado de la venta se entrega en la forma de un objeto `SaleResponse` en .NET y Java, o un `char*` en el caso de la librería C.
   Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo `TransbankSaleException` en .NET y en Java.
- Si se envió el parámetro `` Imprimir Voucher `` con valor `1`, el objeto respuesta contendrá la información del voucher.

```text
{
    "Function": 210,
    "Response": "Aprobado",
    "Commerce Code": 550062700310,
    "Terminal Id": "ABC1234C",
    "Ticket": "AB123",
    "Authorization Code": "XZ123456",
    "Amount": 15000,
    "Shares Number": 3,
    "Shares Amount": 5000,
    "Last 4 Digits": 6677,
    "Operation Number": 60,
    "Card Type": "CR",
    "Accounting Date": "28/10/2019 22:35:12",
    "Account Number": "30000000",
    "Card Brand": "AX",
    "Real Date": "28/10/2019 22:35:12",
    "Employee Id": 1,
    "Tip": 1500
}
```

![Diagrama de Secuencia Venta](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posintegrado/diagrama-venta.png)
1. La caja envía el requerimiento y espera como respuesta `<ACK>`/`<NAK>`, en caso de que llegue un `<NAK>`, debe reintentar el envío del requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta de la transacción.
2. El POS solicita los datos al usuario, y envía el requerimiento al Autorizador, en caso de ser aprobada, se guarda en Batch y se envía respuesta a la caja. En caso de ser rechazada se envía respuesta a la caja indicando el error. ([Ver Tabla de Respuestas](https://www.transbankdevelopers.cl/referencia/posintegrado#tabla-de-respuestas))
3. La caja al recibir la respuesta envía un `<ACK>` si el mensaje está correcto, o un `<NAK>` para el caso en que el `LRC` no corresponde.
4. El POS al recibir el `<ACK>` vuelve al inicio a esperar un nuevo comando, para el caso que recibe un `<NAK>` vuelve a enviar la respuesta 2 veces más.

**Solicitud de Venta**
```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>Comentario</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica el inicio de texto o comando *valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*valor ASCII*: `0200` *valor hexadecimal*: `` 0x30 0x32 0x30 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`Monto`"]
  c_3_1["9"]
  c_3_2["Valor Numérico que debe ser convertido a hexadecimal."]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`Ticket`"]
  c_5_1["6"]
  c_5_2["Valor ASCII, Número de boleta o ticket, que debe ser convertido a hexadecimal"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`Separador`"]
  c_7_1["1"]
  c_7_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_8_0["`` Imprimir Voucher ``"]
  c_8_1["1"]
  c_8_2["Indica si se devuelve el voucher en la respuesta. `1`: El POS incluye el voucher en la respuesta `0`: El POS no inclu..."]
  c_9_0["`Separador`"]
  c_9_1["1"]
  c_9_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_10_0["`Status`"]
  c_10_1["1"]
  c_10_2["Indica al POS si debe enviar mensajes intermedios o de estado de la transacción *1*: Envía Mensajes *0*: No envía men..."]
  c_11_0["``"]
  c_11_1["1"]
  c_11_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_12_0["`LRC`"]
  c_12_1["1"]
  c_12_2["Resultado del calculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando    *valor hexadecimal*: `0x02` |
| `Comando` | 4 | *valor ASCII*: `0200`    *valor hexadecimal*: `` 0x30 0x32 0x30 0x30 `` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico que debe ser convertido a hexadecimal. |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Ticket` | 6 | Valor ASCII, Número de boleta o ticket, que debe ser convertido a hexadecimal |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Imprimir Voucher `` | 1 | Indica si se devuelve el voucher en la respuesta.    `1`: El POS incluye el voucher en la respuesta   `0`: El POS no incluye el voucher en la respuesta, por lo que será impreso por la máquina. |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Status` | 1 | Indica al POS si debe enviar mensajes intermedios o de estado de la transacción    *1*: Envía Mensajes   *0*: No envía mensajes |
| `<ETX>` | 1 | Indica el fin de texto o comando    *valor hexadecimal*: `0x03` |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje |


*Mensaje* en *ASCII*: `<STX>0200|{amount}|{ticket}||{imprimir_voucher}|{Convert.ToInt32(sendStatus)}|<ETX><LRC>`
**Respuesta de Venta**
```text
int functionCodeResponse = response.getFunctionCode();
int responseCodeResponse = response.getResponseCode();
String responseMessageResponse = response.getResponseMessage();
Boolean successResponse = response.getSuccess();
long commerceCodeResponse = response.getCommerceCode();
String terminalIdResponse = response.getTerminalId();
String ticketResponse = response.getTicket();
String authorizationCodeResponse = response.getAuthorizationCode();
int amountResponse = response.getAmount();
int sharesNumberResponse = response.getSharesNumber();
int sharesAmountResponse = response.getSharesAmount();
int last4DigitsResponse = response.getLast4Digits();
int operationNumberResponse = response.getOperationNumber();
String cardTypeResponse = response.getCardType();
Date accountingDateResponse = response.getAccountingDate();
String accountNumberResponse = response.getAccountNumber();
String cardBrandResponse = response.getCardBrand();
Date realDateResponse = response.getRealDate();
int employeeIdResponse = response.getEmployeeId();
int tipResponse = response.getTip();
String fillerResponse = response.getFiller();
int changeResponse = response.getChange();
long commerceProviderCodeResponse = response.getCommerceProviderCode();

List printingFieldResponse = response.getPrintingField();
printingFieldResponse.forEach(printingLineResponse -> {
    String printingLine = printingLineResponse;
});
```

```text
string responseValue = response.Response;
string rawResponse = response.RawResponse;
string functionCode = response.FunctionCode;
int? responseCode = response.ResponseCode;
bool hasValidParse = response.HasValidParse;
IReadOnlyList parseErrors = response.ParseErrors;
bool success = response.Success;
string responseMessage = response.ResponseMessage;
long? commerceCodeResponse = response.CommerceCode;
string terminalId = response.TerminalId;
string ticketResponse = response.Ticket;
string authorizationCode = response.AuthorizationCode;
int? amountResponse = response.Amount;
int? installmentsNumber = response.InstallmentsNumber;
int? installmentsAmount = response.InstallmentsAmount;
int? last4Digits = response.Last4Digits;
int? operationNumber = response.OperationNumber;
string cardType = response.CardType;
DateTime? accountingDate = response.AccountingDate;
string accountNumber = response.AccountNumber;
string cardBrand = response.CardBrand;
DateTime? realDate = response.RealDate;
int? employeeId = response.EmployeeId;
int? tip = response.Tip;
string rawVoucher = response.RawVoucher;

response.PrintingField.ForEach(line =>
{
    string voucherLine = line;
});
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const commerceCode = response.commerceCode;
const terminalId = response.terminalId;
const responseMessage = response.responseMessage;
const successful = response.successful;
const ticketResponse = response.ticket;
const authorizationCode = response.authorizationCode;
const amountResponse = response.amount;
const sharesNumber = response.sharesNumber;
const sharesAmount = response.sharesAmount;
const last4Digits = response.last4Digits;
const operationNumber = response.operationNumber;
const cardType = response.cardType;
const accountingDate = response.accountingDate;
const accountNumber = response.accountNumber;
const cardBrand = response.cardBrand;
const realDate = response.realDate;
const realTime = response.realTime;
const employeeId = response.employeeId;
const tip = response.tip;
```

```text
function_code = response["function_code"]
response_code = response["response_code"]
response_message = response["response_message"]
success = response["success"]
commerce_code_response = response["commerce_code"]
terminal_id = response["terminal_id"]
ticket_response = response["ticket"]
authorization_code = response["authorization_code"]
amount_response = response["amount"]
shares_number = response["shares_number"]
shares_amount = response["shares_amount"]
last_4_digits = response["last_4_digits"]
operation_number = response["operation_number"]
card_type = response["card_type"]
accounting_date = response["accounting_date"]
account_number = response["account_number"]
card_brand = response["card_brand"]
real_date = response["real_date"]
real_time = response["real_time"]
employee_id = response["employee_id"]
tip = response["tip"]
```

```text
const functionCodeResponse = response.functionCode;
const responseCodeResponse = response.responseCode;
const commerceCodeResponse = response.commerceCode;
const terminalIdResponse = response.terminalId;
const responseMessageResponse = response.responseMessage;
const successfulResponse = response.successful;
const ticketResponse = response.ticket;
const authorizationCodeResponse = response.authorizationCode;
const amountResponse = response.amount;
const sharesNumberResponse = response.sharesNumber;
const sharesAmountResponse = response.sharesAmount;
const last4DigitsResponse = response.last4Digits;
const operationNumberResponse = response.operationNumber;
const cardTypeResponse = response.cardType;
const accountingDateResponse = response.accountingDate;
const accountNumberResponse = response.accountNumber;
const cardBrandResponse = response.cardBrand;
const realDateResponse = response.realDate;
const realTimeResponse = response.realTime;
const employeeIdResponse = response.employeeId;
const tipResponse = response.tip;
```

```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de texto o comando *valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0210` *valor hexadecimal*: `` 0x30 0x32 0x31 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`Ticket`"]
  c_9_1["6"]
  c_9_2["Valor ASCII, Número de boleta o ticket"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_11_0["`` Codigo de Autorizacion ``"]
  c_11_1["6"]
  c_11_2["Valor ASCII"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 1"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_15_0["`` Número Cuotas ``"]
  c_15_1["2"]
  c_15_2["Valor Numérico *Largo máximo*: 2 *Largo mínimo*: 1"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_17_0["`` Monto Cuota ``"]
  c_17_1["9"]
  c_17_2["Valor Numérico **(Opcional)** *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_19_0["`` Últimos 4 Digitos ``"]
  c_19_1["4"]
  c_19_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_21_0["`` Número Operación ``"]
  c_21_1["6"]
  c_21_2["Valor Numérico, Correlativo de Transacción del POS **(Opcional)** *Largo máximo*: 6 *Largo mínimo*: 0"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_23_0["`` Tipo de Tarjeta ``"]
  c_23_1["2"]
  c_23_2["Valor ASCII *CR*: Crédito *DB*: Débito"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_25_0["`` Fecha Contable ``"]
  c_25_1["6"]
  c_25_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_27_0["`` Número de Cuenta ``"]
  c_27_1["19"]
  c_27_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** *Largo máximo*: 19 *Largo mínimo*: 0"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_29_0["`` Abreviación Tarjeta ``"]
  c_29_1["2"]
  c_29_2["Valor ASCII **(Opcional)** Ver Tabla de abreviación de Tarjetas"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_31_0["`` Fecha de Transacción ``"]
  c_31_1["2"]
  c_31_2["Valor ASCII **(Opcional)** *Formato*: `DDMMAAAA`"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_33_0["`` Hora de Transacción ``"]
  c_33_1["6"]
  c_33_2["Valor ASCII **(Opcional)** * Formato*: `HHMMSS`"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_35_0["`Empleado`"]
  c_35_1["4"]
  c_35_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_37_0["`Propina`"]
  c_37_1["9"]
  c_37_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_39_0["`` Campo impresión ``"]
  c_39_1["Campo impresión"]
  c_39_2["Campo depende si la caja requiere voucher formateado"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_41_0["``"]
  c_41_1["1"]
  c_41_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_42_0["`LRC`"]
  c_42_1["1"]
  c_42_2["Resultado del calculo del `LRC` del mensaje"]
```

```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de texto o comando *valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0210` *valor hexadecimal*: `` 0x30 0x32 0x31 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\"]
  c_9_0["`Ticket`"]
  c_9_1["6"]
  c_9_2["Valor ASCII, Número de boleta o ticket"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\"]
  c_11_0["`` Codigo de Autorizacion ``"]
  c_11_1["6"]
  c_11_2["Valor ASCII"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 1"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\"]
  c_15_0["`` Número Cuotas ``"]
  c_15_1["2"]
  c_15_2["Valor Numérico *Largo máximo*: 2 *Largo mínimo*: 1"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\"]
  c_17_0["`` Monto Cuota ``"]
  c_17_1["9"]
  c_17_2["Valor Numérico **(Opcional)** *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\"]
  c_19_0["`` Últimos 4 Digitos ``"]
  c_19_1["4"]
  c_19_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\"]
  c_21_0["`` Número Operación ``"]
  c_21_1["6"]
  c_21_2["Valor Numérico, Correlativo de Transacción del POS **(Opcional)** *Largo máximo*: 6 *Largo mínimo*: 0"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\"]
  c_23_0["`` Tipo de Tarjeta ``"]
  c_23_1["2"]
  c_23_2["Valor ASCII *CR*: Crédito *DB*: Débito"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\"]
  c_25_0["`` Fecha Contable ``"]
  c_25_1["6"]
  c_25_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\"]
  c_27_0["`` Número de Cuenta ``"]
  c_27_1["19"]
  c_27_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** *Largo máximo*: 19 *Largo mínimo*: 0"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\"]
  c_29_0["`` Abreviación Tarjeta ``"]
  c_29_1["2"]
  c_29_2["Valor ASCII **(Opcional)** Ver Tabla de abreviación de Tarjetas"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*valor ASCII*: `\"]
  c_31_0["`` Fecha de Transacción ``"]
  c_31_1["2"]
  c_31_2["Valor ASCII **(Opcional)** *Formato*: `DDMMAAAA`"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*valor ASCII*: `\"]
  c_33_0["`` Hora de Transacción ``"]
  c_33_1["6"]
  c_33_2["Valor ASCII **(Opcional)** * Formato*: `HHMMSS`"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*valor ASCII*: `\"]
  c_35_0["`Empleado`"]
  c_35_1["4"]
  c_35_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*valor ASCII*: `\"]
  c_37_0["`Propina`"]
  c_37_1["9"]
  c_37_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*valor ASCII*: `\"]
  c_39_0["`` Campo impresión ``"]
  c_39_1["Campo impresión"]
  c_39_2["Campo depende si la caja requiere voucher formateado"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*valor ASCII*: `\"]
  c_41_0["``"]
  c_41_1["1"]
  c_41_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_42_0["`LRC`"]
  c_42_1["1"]
  c_42_2["Resultado del calculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando    *valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*:  `0210`    *valor hexadecimal*: `` 0x30 0x32 0x31 0x30 `` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Ticket` | 6 | Valor ASCII, Número de boleta o ticket |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Codigo de Autorizacion `` | 6 | Valor ASCII |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico    *Largo máximo*: 9    *Largo mínimo*: 1 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Número Cuotas `` | 2 | Valor Numérico    *Largo máximo*: 2    *Largo mínimo*: 1 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Monto Cuota `` | 9 | Valor Numérico **(Opcional)**    *Largo máximo*: 9    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Últimos 4 Digitos `` | 4 | Valor Numérico **(Opcional)**    *Largo máximo*: 4    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Número Operación `` | 6 | Valor Numérico, Correlativo de Transacción del POS **(Opcional)**    *Largo máximo*: 6    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Tipo de Tarjeta `` | 2 | Valor ASCII    *CR*: Crédito    *DB*: Débito |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Fecha Contable `` | 6 | Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Número de Cuenta `` | 19 | Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**    *Largo máximo*: 19    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Abreviación Tarjeta `` | 2 | Valor ASCII **(Opcional)**    [Ver Tabla de abreviación de Tarjetas](https://www.transbankdevelopers.cl/referencia/posintegrado#tabla-de-abreviacion-de-tarjetas) |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Fecha de Transacción `` | 2 | Valor ASCII **(Opcional)**    *Formato*: `DDMMAAAA` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Hora de Transacción `` | 6 | Valor ASCII **(Opcional)**    * Formato*: `HHMMSS` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Empleado` | 4 | Valor Numérico **(Opcional)**    *Largo máximo*: 4    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Propina` | 9 | Valor Numérico    *Largo máximo*: 9     *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | Campo impresión | Campo depende si la caja requiere voucher formateado |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `<ETX>` | 1 | Indica el fin de texto o comando    *valor hexadecimal*: `0x03` |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje |


### Mensaje de Venta Multicódigo <a id="mensaje-de-venta-multicodigo"></a>

Este comando es enviado por la caja para solicitar la ejecución de una venta para los distintos códigos de comercio asociados en el POS.
   Solo los códigos de comercios virtuales o hijos pueden realizar ventas, el código de comercio del POS es distinto y no puede realizar ventas.
   Los siguientes parámetros deben ser enviados desde la caja
- `Monto`: Monto en pesos informados al POS. Este parámetro es remitido a Transbank para realizar la autorización.
- `` Número Ticket/Boleta ``: Este número es impreso por el POS en el voucher que se genera luego de la venta.
- `` Imprimir Voucher ``: Indica si el POS debe devolver el contenido del voucher en la respuesta de la transacción.

  - `1`: El POS incluye el voucher en la respuesta
  - `0`: El POS no incluye el voucher en la respuesta, por lo que será impreso por la máquina.
- `` Enviar Mensaje ``: Este parámetro indica al POS si debe enviar mensajes intermedios a la caja mientras se realiza el proceso de venta.
- `` Comercio prestador ``: Es el código de comercio que ejecutara la venta.
- Los mensajes intermedios que envía el POS y que deben ser mostrados por la caja, deben corresponder según los siguientes códigos:

  - `78`: Lectura de Tarjeta.
  - `79`: Confirmación de Monto.
  - `80`: Selección de Cuotas.
  - `81`: Ingreso de Pinpass.
  - `82`: Envío de transacción a Transbank.

```text
using Transbank.POSIntegrado;
using Transbank.Responses.IntegradoResponse;
//...
Task<MultiCodeSaleResponse> response = POSIntegrado.Instance.MultiCodeSale(amount, ticket, commerceCode, true);
```

```text
// No Disponible
```

```text
import cl.transbank.pos.POSIntegrado;
import cl.transbank.pos.responses.integrado.*;
//...

POSIntegrado pos = new POSIntegrado();
MultiCodeSaleResponse response = pos.multiCodeSale(amount, ticket, commerceCode, true);
```

```text
import POS from "transbank-pos-sdk-web";

POS.doMulticodeSale(this.total, "ticket12", "597029414301", (data) => {
                    console.log('Mensaje intermedio', data)
                }).then((saleResponse) => {
                    console.log(saleResponse)
                    //Acá llega la respuesta de la venta. Si saleResponse.responseCode es 0, entonces la comproa fue aprobada
                    if (saleResponse.responseCode === 0) {
                        // Mostramos mensaje de éxito y limpiamos el total de la venta si response code es 0
                        swal("Transacción aprobada", "", "success")
                        this.clearTotal()
                    } else {
                        // Mostramos mensaje de error si response code es distinto de 0
                        swal("Transacción fallida", "La transacción no ha sido aprobada. Puede reintentar pago", "error")
                    }
                    this.saleResponse = saleResponse
                });
```

El resultado de la venta se entrega en la forma de un objeto `MulticodeSaleResponse` en .NET y Java.
                   Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo `TransbankSaleException` en .NET y en Java.
- Si se envió el parámetro `` Imprimir Voucher `` con valor `1`, el objeto respuesta contendrá la información del voucher.

```text
{
    "Function": 210,
    "Response": "Aprobado",
    "Commerce Code": 550062700310,
    "Terminal Id": "ABC1234C",
    "Ticket": "AB123",
    "Authorization Code": "XZ123456",
    "Amount": 15000,
    "Shares Number": 3,
    "Shares Amount": 5000,
    "Last 4 Digits": 6677,
    "Operation Number": 60,
    "Card Type": "CR",
    "Accounting Date": "28/10/2019 22:35:12",
    "Account Number": "30000000",
    "Card Brand": "AX",
    "Real Date": "28/10/2019 22:35:12",
    "Employee Id": 1,
    "Tip": 1500,
    "Change": 20000,
    "CommerceProviderCode": 550062712310
}
```

![Diagrama de Secuencia Venta](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posintegrado/diagrama-venta.png)
1. La caja envía el requerimiento y espera como respuesta `<ACK>`/`<NAK>`, en caso de que llegue un `<NAK>`, debe reintentar el envío del requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta de la transacción.
2. El POS solicita los datos al usuario, y envía el requerimiento al Autorizador, en caso de ser aprobada, se guarda en Batch y se envía respuesta a la caja. En caso de ser rechazada se envía respuesta a la caja indicando el error. ([Ver Tabla de Respuestas](https://www.transbankdevelopers.cl/referencia/posintegrado#tabla-de-respuestas))
3. La caja al recibir la respuesta envía un `<ACK>` si el mensaje está correcto, o un `<NAK>` para el caso en que el `LRC` no corresponde.
4. El POS al recibir el `<ACK>` vuelve al inicio a esperar un nuevo comando, para el caso que recibe un `<NAK>` vuelve a enviar la respuesta 2 veces más.

**Solicitud de Venta Multicodigo**
```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>Comentario</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica el inicio de texto o comando *valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*valor ASCII*: `0270` *valor hexadecimal*: `` 0x30 0x32 0x30 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`Monto`"]
  c_3_1["9"]
  c_3_2["Valor Numérico que debe ser convertido a hexadecimal."]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`Ticket`"]
  c_5_1["6"]
  c_5_2["Valor ASCII, Número de boleta o ticket, que debe ser convertido a hexadecimal"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`Separador`"]
  c_7_1["1"]
  c_7_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_8_0["`` Imprimir Voucher ``"]
  c_8_1["1"]
  c_8_2["Indica si se devuelve el voucher en la respuesta. `1`: El POS incluye el voucher en la respuesta `0`: El POS no inclu..."]
  c_9_0["`Separador`"]
  c_9_1["1"]
  c_9_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_10_0["`Status`"]
  c_10_1["1"]
  c_10_2["Indica al POS si debe enviar mensajes intermedios o de estado de la transacción *1*: Envía Mensajes *0*: No envía men..."]
  c_11_0["`Separador`"]
  c_11_1["1"]
  c_11_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_12_0["`` Comercio Prestador ``"]
  c_12_1["12"]
  c_12_2["Si la modalidad multicódigo esta activada, se debe enviar el código de comercio prestador. Si la transacción no es mu..."]
  c_13_0["``"]
  c_13_1["1"]
  c_13_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`."]
  c_14_0["`LRC`"]
  c_14_1["1"]
  c_14_2["Resultado del calculo del `LRC` del mensaje."]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando    *valor hexadecimal*: `0x02` |
| `Comando` | 4 | *valor ASCII*: `0270`    *valor hexadecimal*: `` 0x30 0x32 0x30 0x30 `` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico que debe ser convertido a hexadecimal. |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Ticket` | 6 | Valor ASCII, Número de boleta o ticket, que debe ser convertido a hexadecimal |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Imprimir Voucher `` | 1 | Indica si se devuelve el voucher en la respuesta. `1`: El POS incluye el voucher en la respuesta   `0`: El POS no incluye el voucher en la respuesta, por lo que será impreso por la máquina. |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Status` | 1 | Indica al POS si debe enviar mensajes intermedios o de estado de la transacción    *1*: Envía Mensajes   *0*: No envía mensajes |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Comercio Prestador `` | 12 | Si la modalidad multicódigo esta activada, se debe enviar el código de comercio prestador.   Si la transacción no es multicódigo este campo puede ir sin valor. (`0` en el SDK). |
| `<ETX>` | 1 | Indica el fin de texto o comando    *valor hexadecimal*: `0x03`. |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje. |


*Mensaje* en *ASCII*: `` <STX>0270|{amount}|{ticket}|| {imprimir_voucher} |{status}|{commerce code}|<ETX><LRC> ``
**Respuesta de Venta Multicódigo**
```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de texto o comando *valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0271` *valor hexadecimal*: `` 0x30 0x35 0x31 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`Ticket`"]
  c_9_1["6"]
  c_9_2["Valor ASCII, Número de boleta o ticket"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor ASCII"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 1"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_15_0["`` Número Cuotas ``"]
  c_15_1["2"]
  c_15_2["Valor Numérico *Largo máximo*: 2 *Largo mínimo*: 1"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_17_0["`` Monto Cuota ``"]
  c_17_1["9"]
  c_17_2["Valor Numérico **(Opcional)** *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_19_0["`` Últimos 4 Dígitos ``"]
  c_19_1["4"]
  c_19_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_21_0["`` Número Operación ``"]
  c_21_1["6"]
  c_21_2["Valor Numérico, Correlativo de Transacción del POS **(Opcional)** *Largo máximo*: 6 *Largo mínimo*: 0"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_23_0["`` Tipo de Tarjeta ``"]
  c_23_1["2"]
  c_23_2["Valor ASCII *CR*: Crédito *DB*: Débito"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_25_0["`` Fecha Contable ``"]
  c_25_1["6"]
  c_25_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_27_0["`` Número de Cuenta ``"]
  c_27_1["19"]
  c_27_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** *Largo máximo*: 19 *Largo mínimo*: 0"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_29_0["`` Abreviación Tarjeta ``"]
  c_29_1["2"]
  c_29_2["Valor ASCII **(Opcional)** Ver Tabla de abreviación de Tarjetas"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_31_0["`` Fecha de Transacción ``"]
  c_31_1["2"]
  c_31_2["Valor ASCII **(Opcional)** *Formato*: `DDMMAAAA`"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_33_0["`` Hora de Transacción ``"]
  c_33_1["6"]
  c_33_2["Valor ASCII **(Opcional)** * Formato*: `HHMMSS`"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_35_0["`Empleado`"]
  c_35_1["4"]
  c_35_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_37_0["`Propina`"]
  c_37_1["9"]
  c_37_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_39_0["`` Campo impresión ``"]
  c_39_1["Variable (opcional)"]
  c_39_2["Campo depende si la caja requiere voucher formateado"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_41_0["`Vuelto`"]
  c_41_1["5 (máximo)"]
  c_41_2["Valor numérico que indica el monto del vuelto seleccionado en el POS. Si la transacción corresponde a una transacción..."]
  c_42_0["`Separador`"]
  c_42_1["1"]
  c_42_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_43_0["`` Comercio Prestador ``"]
  c_43_1["12"]
  c_43_2["Valor que indica el código de comercio del prestador. Si la transacción no es Multicódigo el campo va sin valor."]
  c_44_0["`Separador`"]
  c_44_1["1"]
  c_44_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_45_0["``"]
  c_45_1["1"]
  c_45_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_46_0["`LRC`"]
  c_46_1["1"]
  c_46_2["Resultado del calculo del `LRC` del mensaje"]
```

```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de texto o comando *valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0271` *valor hexadecimal*: `` 0x30 0x35 0x31 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\"]
  c_9_0["`Ticket`"]
  c_9_1["6"]
  c_9_2["Valor ASCII, Número de boleta o ticket"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor ASCII"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 1"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\"]
  c_15_0["`` Número Cuotas ``"]
  c_15_1["2"]
  c_15_2["Valor Numérico *Largo máximo*: 2 *Largo mínimo*: 1"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\"]
  c_17_0["`` Monto Cuota ``"]
  c_17_1["9"]
  c_17_2["Valor Numérico **(Opcional)** *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\"]
  c_19_0["`` Últimos 4 Dígitos ``"]
  c_19_1["4"]
  c_19_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\"]
  c_21_0["`` Número Operación ``"]
  c_21_1["6"]
  c_21_2["Valor Numérico, Correlativo de Transacción del POS **(Opcional)** *Largo máximo*: 6 *Largo mínimo*: 0"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\"]
  c_23_0["`` Tipo de Tarjeta ``"]
  c_23_1["2"]
  c_23_2["Valor ASCII *CR*: Crédito *DB*: Débito"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\"]
  c_25_0["`` Fecha Contable ``"]
  c_25_1["6"]
  c_25_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\"]
  c_27_0["`` Número de Cuenta ``"]
  c_27_1["19"]
  c_27_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** *Largo máximo*: 19 *Largo mínimo*: 0"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\"]
  c_29_0["`` Abreviación Tarjeta ``"]
  c_29_1["2"]
  c_29_2["Valor ASCII **(Opcional)** Ver Tabla de abreviación de Tarjetas"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*valor ASCII*: `\"]
  c_31_0["`` Fecha de Transacción ``"]
  c_31_1["2"]
  c_31_2["Valor ASCII **(Opcional)** *Formato*: `DDMMAAAA`"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*valor ASCII*: `\"]
  c_33_0["`` Hora de Transacción ``"]
  c_33_1["6"]
  c_33_2["Valor ASCII **(Opcional)** * Formato*: `HHMMSS`"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*valor ASCII*: `\"]
  c_35_0["`Empleado`"]
  c_35_1["4"]
  c_35_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*valor ASCII*: `\"]
  c_37_0["`Propina`"]
  c_37_1["9"]
  c_37_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*valor ASCII*: `\"]
  c_39_0["`` Campo impresión ``"]
  c_39_1["Variable (opcional)"]
  c_39_2["Campo depende si la caja requiere voucher formateado"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*valor ASCII*: `\"]
  c_41_0["`Vuelto`"]
  c_41_1["5 (máximo)"]
  c_41_2["Valor numérico que indica el monto del vuelto seleccionado en el POS. Si la transacción corresponde a una transacción..."]
  c_42_0["`Separador`"]
  c_42_1["1"]
  c_42_2["*valor ASCII*: `\"]
  c_43_0["`` Comercio Prestador ``"]
  c_43_1["12"]
  c_43_2["Valor que indica el código de comercio del prestador. Si la transacción no es Multicódigo el campo va sin valor."]
  c_44_0["`Separador`"]
  c_44_1["1"]
  c_44_2["*valor ASCII*: `\"]
  c_45_0["``"]
  c_45_1["1"]
  c_45_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_46_0["`LRC`"]
  c_46_1["1"]
  c_46_2["Resultado del calculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando    *valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*:  `0271`    *valor hexadecimal*: `` 0x30 0x35 0x31 0x30 `` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Ticket` | 6 | Valor ASCII, Número de boleta o ticket |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Código de Autorización `` | 6 | Valor ASCII |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico    *Largo máximo*: 9    *Largo mínimo*: 1 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Número Cuotas `` | 2 | Valor Numérico    *Largo máximo*: 2    *Largo mínimo*: 1 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Monto Cuota `` | 9 | Valor Numérico **(Opcional)**    *Largo máximo*: 9    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Últimos 4 Dígitos `` | 4 | Valor Numérico **(Opcional)**    *Largo máximo*: 4    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Número Operación `` | 6 | Valor Numérico, Correlativo de Transacción del POS **(Opcional)**    *Largo máximo*: 6    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Tipo de Tarjeta `` | 2 | Valor ASCII    *CR*: Crédito    *DB*: Débito |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Fecha Contable `` | 6 | Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Número de Cuenta `` | 19 | Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**    *Largo máximo*: 19    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Abreviación Tarjeta `` | 2 | Valor ASCII **(Opcional)**    [Ver Tabla de abreviación de Tarjetas](https://www.transbankdevelopers.cl/referencia/posintegrado#tabla-de-abreviacion-de-tarjetas) |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Fecha de Transacción `` | 2 | Valor ASCII **(Opcional)**    *Formato*: `DDMMAAAA` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Hora de Transacción `` | 6 | Valor ASCII **(Opcional)**    * Formato*: `HHMMSS` |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Empleado` | 4 | Valor Numérico **(Opcional)**    *Largo máximo*: 4    *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Propina` | 9 | Valor Numérico    *Largo máximo*: 9     *Largo mínimo*: 0 |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | Variable (opcional) | Campo depende si la caja requiere voucher formateado |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `Vuelto` | 5 (máximo) | Valor numérico que indica el monto del vuelto seleccionado en el POS. Si la transacción corresponde a una transacción sin vuelto o no tienen vuelto habilitado en el campo debe ir un 0. |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `` Comercio Prestador `` | 12 | Valor que indica el código de comercio del prestador. Si la transacción no es Multicódigo el campo va sin valor. |
| `Separador` | 1 | *valor ASCII*: `\ | `    *valor hexadecimal*: `0x7c` |
| `<ETX>` | 1 | Indica el fin de texto o comando    *valor hexadecimal*: `0x03` |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje |


### Mensaje de Última Venta <a id="mensaje-de-ultima-venta"></a>

Este comando es enviado por la caja para solicitar la re-impresión de la última venta.
```text
using Transbank.POSIntegrado;
using Transbank.Responses.CommonResponses;
using Transbank.Responses.IntegradoResponse;
//...
Task<LastSaleResponse> response = POSIntegrado.Instance.LastSale();
```

```text
#include "transbank.h"
#include "transbank_serial_utils.h"
//...
char* response = last_sale();
```

```text
import cl.transbank.pos.POSIntegrado;
import cl.transbank.pos.responses.integrado.*;
//...

POSIntegrado pos = new POSIntegrado();
LastSaleResponse lastSaleResponse = pos.lastSale();
```

```text
import POS from "transbank-pos-sdk-web";

POS.getLastSale().then((response) => {
    console.log(response)
}).catch(() => {
    alert('Error al obtener última venta');
})
```

El resultado de la transacción última venta devuelve los mismos datos que una venta normal y se entrega en forma de un objeto `LastSaleResponse` en .NET y en Java, o un `char*` en el caso de la librería C. Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo `TransbankLastSaleException`.
```text
{
    "Function": 260,
    "Response": "Aprobado",
    "Commerce Code": 550062700310,
    "Terminal Id": "ABC1234C",
    "Ticket": "AB123",
    "Authorization Code": "XZ123456",
    "Amount": 15000,
    "Shares Number": 3,
    "Shares Amount": 5000,
    "Last 4 Digits": 6677,
    "Operation Number": 60,
    "Card Type": "CR",
    "Accounting Date": "28/10/2019 22:35:12",
    "Account Number": "300000000",
    "Card Brand": "AX",
    "Real Date": "28/10/2019 22:35:12",
    "Employee Id": 1,
    "Tip": 1500
}
```

![Diagrama de Secuencia Última Venta](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posintegrado/diagrama-ultima-venta.png)
1. La caja envía el requerimiento y espera como respuesta `<ACK>`/`<NAK>`, en caso de que llegue un `<NAK>`, debe reintentar el envío del requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta de la transacción.
2. Una vez recibida la respuesta, la caja calcula el `<LRC>` del mensaje y lo compara con el recibido, en el caso de coincidir la caja envía un `<ACK>` al **POS
** dando por finalizado el comando; en caso contrario envía `<NAK>` y vuelve a esperar la respuesta del **POS**.

**Solicitud de Última Venta**
```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>Comentario</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica el inicio de texto o comando *Valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0250` *Valor hexadecimal*: `` 0x30 0x32 0x35 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["``"]
  c_3_1["1"]
  c_3_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_4_0["``"]
  c_4_1["1"]
  c_4_2["Resultado del cálculo (byte) `XOR` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando    *Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0250`    *Valor hexadecimal*: `` 0x30 0x32 0x35 0x30 `` |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `<ETX>` | 1 | Indica el fin de texto o comando    *Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo (byte) `XOR` del mensaje |


*Mensaje* en *ASCII*: `<STX>0250|<ETX>x`
*Mensaje* en *Hexadecimal*: `` {0x02, 0x30, 0x32, 0x35, 0x30, 0x7c, 0x03, 0x78} ``
**Respuesta de Última Venta**
```text
int functionCodeResponse = response.getFunctionCode();
int responseCodeResponse = response.getResponseCode();
String responseMessageResponse = response.getResponseMessage();
Boolean successResponse = response.getSuccess();
long commerceCodeResponse = response.getCommerceCode();
String terminalIdResponse = response.getTerminalId();
String ticketResponse = response.getTicket();
String authorizationCodeResponse = response.getAuthorizationCode();
int amountResponse = response.getAmount();
int sharesNumberResponse = response.getSharesNumber();
int sharesAmountResponse = response.getSharesAmount();
int last4DigitsResponse = response.getLast4Digits();
int operationNumberResponse = response.getOperationNumber();
String cardTypeResponse = response.getCardType();
Date accountingDateResponse = response.getAccountingDate();
String accountNumberResponse = response.getAccountNumber();
String cardBrandResponse = response.getCardBrand();
Date realDateResponse = response.getRealDate();
int employeeIdResponse = response.getEmployeeId();
int tipResponse = response.getTip();
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const commerceCode = response.commerceCode;
const terminalId = response.terminalId;
const responseMessage = response.responseMessage;
const successful = response.successful;
const ticket = response.ticket;
const authorizationCode = response.authorizationCode;
const amount = response.amount;
const sharesNumber = response.sharesNumber;
const sharesAmount = response.sharesAmount;
const last4Digits = response.last4Digits;
const operationNumber = response.operationNumber;
const cardType = response.cardType;
const accountingDate = response.accountingDate;
const accountNumber = response.accountNumber;
const cardBrand = response.cardBrand;
const realDate = response.realDate;
const realTime = response.realTime;
const employeeId = response.employeeId;
const tip = response.tip;
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const commerceCode = response.commerceCode;
const terminalId = response.terminalId;
const responseMessage = response.responseMessage;
const successful = response.successful;
const ticketResponse = response.ticket;
const authorizationCode = response.authorizationCode;
const amountResponse = response.amount;
const sharesNumber = response.sharesNumber;
const sharesAmount = response.sharesAmount;
const last4Digits = response.last4Digits;
const operationNumber = response.operationNumber;
const cardType = response.cardType;
const accountingDate = response.accountingDate;
const accountNumber = response.accountNumber;
const cardBrand = response.cardBrand;
const realDate = response.realDate;
const realTime = response.realTime;
const employeeId = response.employeeId;
const tip = response.tip;
```

```text
function_code = response["function_code"]
response_code = response["response_code"]
response_message = response["response_message"]
success = response["success"]
commerce_code_response = response["commerce_code"]
terminal_id = response["terminal_id"]
ticket_response = response["ticket"]
authorization_code = response["authorization_code"]
amount_response = response["amount"]
shares_number = response["shares_number"]
shares_amount = response["shares_amount"]
last_4_digits = response["last_4_digits"]
operation_number = response["operation_number"]
card_type = response["card_type"]
accounting_date = response["accounting_date"]
account_number = response["account_number"]
card_brand = response["card_brand"]
real_date = response["real_date"]
real_time = response["real_time"]
employee_id = response["employee_id"]
tip = response["tip"]
```

```text
const functionCodeResponse = response.functionCode;
const responseCodeResponse = response.responseCode;
const commerceCodeResponse = response.commerceCode;
const terminalIdResponse = response.terminalId;
const responseMessageResponse = response.responseMessage;
const successfulResponse = response.successful;
const ticketResponse = response.ticket;
const authorizationCodeResponse = response.authorizationCode;
const amountResponse = response.amount;
const sharesNumberResponse = response.sharesNumber;
const sharesAmountResponse = response.sharesAmount;
const last4DigitsResponse = response.last4Digits;
const operationNumberResponse = response.operationNumber;
const cardTypeResponse = response.cardType;
const accountingDateResponse = response.accountingDate;
const accountNumberResponse = response.accountNumber;
const cardBrandResponse = response.cardBrand;
const realDateResponse = response.realDate;
const realTimeResponse = response.realTime;
const employeeIdResponse = response.employeeId;
const tipResponse = response.tip;
```

```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de texto o comando *Valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0260` *Valor hexadecimal*: `` 0x30 0x32 0x36 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_9_0["`Ticket`"]
  c_9_1["6"]
  c_9_2["Valor ASCII, Número de boleta o ticket"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor ASCII"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 1"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_15_0["`` Número Cuotas ``"]
  c_15_1["2"]
  c_15_2["Valor Numérico *Largo máximo*: 2 *Largo mínimo*: 1"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_17_0["`` Monto Cuota ``"]
  c_17_1["9"]
  c_17_2["Valor Numérico **(Opcional)** *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_19_0["`` Últimos 4 Dígitos ``"]
  c_19_1["4"]
  c_19_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_21_0["`` Número Operación ``"]
  c_21_1["6"]
  c_21_2["Valor Numérico, Correlativo de Transacción del POS **(Opcional)** *Largo máximo*: 6 *Largo mínimo*: 0"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_23_0["`` Tipo de Tarjeta ``"]
  c_23_1["2"]
  c_23_2["Valor ASCII *CR*: Crédito *DB*: Débito"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_25_0["`` Fecha Contable ``"]
  c_25_1["6"]
  c_25_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_27_0["`` Número de Cuenta ``"]
  c_27_1["19"]
  c_27_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** *Largo máximo*: 19 *Largo mínimo*: 0"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_29_0["`` Abreviación Tarjeta ``"]
  c_29_1["2"]
  c_29_2["Valor ASCII **(Opcional)** Ver Tabla de abreviación de Tarjetas"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_31_0["`` Fecha de Transacción ``"]
  c_31_1["2"]
  c_31_2["Valor ASCII **(Opcional)** *Formato*: `DDMMAAAA`"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_33_0["`` Hora de Transacción ``"]
  c_33_1["6"]
  c_33_2["Valor ASCII **(Opcional)** * Formato*: `HHMMSS`"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_35_0["`Empleado`"]
  c_35_1["4"]
  c_35_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_37_0["`Propina`"]
  c_37_1["9"]
  c_37_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_39_0["``"]
  c_39_1["1"]
  c_39_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_40_0["``"]
  c_40_1["1"]
  c_40_2["Resultado del cálculo (byte) `XOR` del mensaje"]
```

```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de texto o comando *Valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0260` *Valor hexadecimal*: `` 0x30 0x32 0x36 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\"]
  c_9_0["`Ticket`"]
  c_9_1["6"]
  c_9_2["Valor ASCII, Número de boleta o ticket"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor ASCII"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 1"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\"]
  c_15_0["`` Número Cuotas ``"]
  c_15_1["2"]
  c_15_2["Valor Numérico *Largo máximo*: 2 *Largo mínimo*: 1"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*Valor ASCII*: `\"]
  c_17_0["`` Monto Cuota ``"]
  c_17_1["9"]
  c_17_2["Valor Numérico **(Opcional)** *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*Valor ASCII*: `\"]
  c_19_0["`` Últimos 4 Dígitos ``"]
  c_19_1["4"]
  c_19_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*Valor ASCII*: `\"]
  c_21_0["`` Número Operación ``"]
  c_21_1["6"]
  c_21_2["Valor Numérico, Correlativo de Transacción del POS **(Opcional)** *Largo máximo*: 6 *Largo mínimo*: 0"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*Valor ASCII*: `\"]
  c_23_0["`` Tipo de Tarjeta ``"]
  c_23_1["2"]
  c_23_2["Valor ASCII *CR*: Crédito *DB*: Débito"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*Valor ASCII*: `\"]
  c_25_0["`` Fecha Contable ``"]
  c_25_1["6"]
  c_25_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*Valor ASCII*: `\"]
  c_27_0["`` Número de Cuenta ``"]
  c_27_1["19"]
  c_27_2["Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** *Largo máximo*: 19 *Largo mínimo*: 0"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*Valor ASCII*: `\"]
  c_29_0["`` Abreviación Tarjeta ``"]
  c_29_1["2"]
  c_29_2["Valor ASCII **(Opcional)** Ver Tabla de abreviación de Tarjetas"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*Valor ASCII*: `\"]
  c_31_0["`` Fecha de Transacción ``"]
  c_31_1["2"]
  c_31_2["Valor ASCII **(Opcional)** *Formato*: `DDMMAAAA`"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*Valor ASCII*: `\"]
  c_33_0["`` Hora de Transacción ``"]
  c_33_1["6"]
  c_33_2["Valor ASCII **(Opcional)** * Formato*: `HHMMSS`"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*Valor ASCII*: `\"]
  c_35_0["`Empleado`"]
  c_35_1["4"]
  c_35_2["Valor Numérico **(Opcional)** *Largo máximo*: 4 *Largo mínimo*: 0"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*Valor ASCII*: `\"]
  c_37_0["`Propina`"]
  c_37_1["9"]
  c_37_2["Valor Numérico *Largo máximo*: 9 *Largo mínimo*: 0"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*Valor ASCII*: `\"]
  c_39_0["``"]
  c_39_1["1"]
  c_39_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_40_0["``"]
  c_40_1["1"]
  c_40_2["Resultado del cálculo (byte) `XOR` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando    *Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*:  `0260`    *Valor hexadecimal*: `` 0x30 0x32 0x36 0x30 `` |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `Ticket` | 6 | Valor ASCII, Número de boleta o ticket |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Código de Autorización `` | 6 | Valor ASCII |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico    *Largo máximo*: 9    *Largo mínimo*: 1 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Número Cuotas `` | 2 | Valor Numérico    *Largo máximo*: 2    *Largo mínimo*: 1 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Monto Cuota `` | 9 | Valor Numérico **(Opcional)**    *Largo máximo*: 9    *Largo mínimo*: 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Últimos 4 Dígitos `` | 4 | Valor Numérico **(Opcional)**    *Largo máximo*: 4    *Largo mínimo*: 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Número Operación `` | 6 | Valor Numérico, Correlativo de Transacción del POS **(Opcional)**    *Largo máximo*: 6    *Largo mínimo*: 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Tipo de Tarjeta `` | 2 | Valor ASCII    *CR*: Crédito    *DB*: Débito |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Fecha Contable `` | 6 | Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)** |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Número de Cuenta `` | 19 | Valor ASCII. Se utiliza solo con ventas Débito **(Opcional)**    *Largo máximo*: 19    *Largo mínimo*: 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Abreviación Tarjeta `` | 2 | Valor ASCII **(Opcional)**    [Ver Tabla de abreviación de Tarjetas](https://www.transbankdevelopers.cl/referencia/posintegrado#tabla-de-abreviacion-de-tarjetas) |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Fecha de Transacción `` | 2 | Valor ASCII **(Opcional)**    *Formato*: `DDMMAAAA` |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `` Hora de Transacción `` | 6 | Valor ASCII **(Opcional)**    * Formato*: `HHMMSS` |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `Empleado` | 4 | Valor Numérico **(Opcional)**    *Largo máximo*: 4    *Largo mínimo*: 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `Propina` | 9 | Valor Numérico    *Largo máximo*: 9     *Largo mínimo*: 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `<ETX>` | 1 | Indica el fin de texto o comando    *Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo (byte) `XOR` del mensaje |


### Mensaje de Última Venta Multicódigo <a id="mensaje-de-ultima-venta-multicodigo"></a>

Este comando es enviado por la caja para solicitar la re-impresión de la última venta. A diferencia de la petición de ultima venta normal, esta permite obtener el voucher completo en string desde el POS.
```text
using Transbank.POSIntegrado;
using Transbank.Responses.IntegradoResponse;
//...
bool getVoucherInfo = true
Task<MultiCodeLastSaleResponse> response = POSIntegrado.Instance.MultiCodeLastSale(getVoucherInfo);
```

```text
// No disponible
```

```text
import cl.transbank.pos.POSIntegrado;
import cl.transbank.pos.responses.integrado.*;
//...

POSIntegrado pos = new POSIntegrado();
MultiCodeLastSaleResponse response = pos.multiCodeLastSale(true);
//bool indica si pos envía o no el voucher como parte de la respuesta
```

```text
// No disponible
```

El resultado de la transacción última venta devuelve los mismos datos que una venta normal y se entrega en forma de un objeto `MultiCodeLastSaleResponse`. Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo `TransbankMultiCodeLastSaleException`.
```text
{
    "Function": 260,
    "Response": "Aprobado",
    "Commerce Code": 550062700310,
    "Terminal Id": "ABC1234C",
    "Ticket": "AB123",
    "Authorization Code": "XZ123456",
    "Amount": 15000,
    "Shares Number": 3,
    "Shares Amount": 5000,
    "Last 4 Digits": 6677,
    "Operation Number": 60,
    "Card Type": "CR",
    "Accounting Date": "28/10/2019 22:35:12",
    "Account Number": "300000000",
    "Card Brand": "AX",
    "Real Date": "28/10/2019 22:35:12",
    "Employee Id": 1,
    "Tip": 1500,
    "Voucher": "VOUCHER COMPLETO DE VENTA",
    "Change": 20000,
    "CommerceProviderCode": 550062712310
}
```

![Diagrama de Secuencia Última Venta](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posintegrado/diagrama-ultima-venta.png)
1. La caja envía el requerimiento y espera como respuesta `<ACK>`/`<NAK>`, en caso de que llegue un `<NAK>`, debe reintentar el envío del requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta de la transacción.
2. Una vez recibida la respuesta, la caja calcula el `<LRC>` del mensaje y lo compara con el recibido, en el caso de coincidir la caja envía un `<ACK>` al **POS
** dando por finalizado el comando; en caso contrario envía `<NAK>` y vuelve a esperar la respuesta del **POS**.

**Solicitud de Última Venta Multicodigo**
```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>Comentario</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica el inicio de texto o comando *Valor hexadecimal*: `0x02`"]
  c_1_0["`Comando`"]
  c_1_1["4"]
  c_1_2["*Valor ASCII*: `0250` *Valor hexadecimal*: `` 0x30 0x32 0x35 0x30 ``"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["`Voucher`"]
  c_3_1["1"]
  c_3_2["Indica si se retorna el voucher formateado a la caja *0*: No entrega voucher *1*: Entrega voucher en el mensaje"]
  c_4_0["``"]
  c_4_1["1"]
  c_4_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_5_0["``"]
  c_5_1["1"]
  c_5_2["Resultado del cálculo (byte) `XOR` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando    *Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0250`    *Valor hexadecimal*: `` 0x30 0x32 0x35 0x30 `` |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |
| `Voucher` | 1 | Indica si se retorna el voucher formateado a la caja   *0*: No entrega voucher   *1*: Entrega voucher en el mensaje |
| `<ETX>` | 1 | Indica el fin de texto o comando    *Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo (byte) `XOR` del mensaje |


*Mensaje* en *ASCII*: `<STX>0280|1<ETX>u`
*Mensaje* en *Hexadecimal*: `` {0x02, 0x30, 0x32, 0x38, 0x30, 0x7c, 0x31, 0x03, 0x75} ``
**Respuesta de Última Venta Multicódigo**
```text
int functionCodeResponse = response.getFunctionCode();
int responseCodeResponse = response.getResponseCode();
String responseMessageResponse = response.getResponseMessage();
Boolean successResponse = response.getSuccess();
long commerceCodeResponse = response.getCommerceCode();
String terminalIdResponse = response.getTerminalId();
String ticketResponse = response.getTicket();
String authorizationCodeResponse = response.getAuthorizationCode();
int amountResponse = response.getAmount();
int sharesNumberResponse = response.getSharesNumber();
int sharesAmountResponse = response.getSharesAmount();
int last4DigitsResponse = response.getLast4Digits();
int operationNumberResponse = response.getOperationNumber();
String cardTypeResponse = response.getCardType();
Date accountingDateResponse = response.getAccountingDate();
String accountNumberResponse = response.getAccountNumber();
String cardBrandResponse = response.getCardBrand();
Date realDateResponse = response.getRealDate();
int employeeIdResponse = response.getEmployeeId();
int tipResponse = response.getTip();
int changeResponse = response.getChange();
long commerceProviderCodeResponse = response.getCommerceProviderCode();

List voucherResponse = response.getVoucher();
voucherResponse.forEach(voucherLineResponse -> {
    String voucherLine = voucherLineResponse;
});
```

```text
string responseValue = response.Response;
string rawResponse = response.RawResponse;
string functionCode = response.FunctionCode;
int? responseCode = response.ResponseCode;
bool hasValidParse = response.HasValidParse;
IReadOnlyList parseErrors = response.ParseErrors;
bool success = response.Success;
string responseMessage = response.ResponseMessage;
long? commerceCodeResponse = response.CommerceCode;
string terminalId = response.TerminalId;
string ticketResponse = response.Ticket;
string authorizationCode = response.AuthorizationCode;
int? amountResponse = response.Amount;
int? installmentsNumber = response.InstallmentsNumber;
int? installmentsAmount = response.InstallmentsAmount;
int? last4Digits = response.Last4Digits;
int? operationNumber = response.OperationNumber;
string cardType = response.CardType;
DateTime? accountingDate = response.AccountingDate;
string accountNumber = response.AccountNumber;
string cardBrand = response.CardBrand;
DateTime? realDate = response.RealDate;
int? employeeId = response.EmployeeId;
int? tip = response.Tip;
string rawVoucher = response.RawVoucher;
string voucher = response.Voucher;
int? change = response.Change;
long? commerceProviderCode = response.CommerceProviderCode;

response.PrintingField.ForEach(line =>
{
    string voucherLine = line;
});
```

```text

```

```text
function_code = response["function_code"]
response_code = response["response_code"]
response_message = response["response_message"]
success = response["success"]
commerce_code_response = response["commerce_code"]
terminal_id = response["terminal_id"]
ticket_response = response["ticket"]
authorization_code = response["authorization_code"]
amount_response = response["amount"]
shares_number = response["shares_number"]
shares_amount = response["shares_amount"]
last_4_digits = response["last_4_digits"]
operation_number = response["operation_number"]
card_type = response["card_type"]
accounting_date = response["accounting_date"]
account_number = response["account_number"]
card_brand = response["card_brand"]
real_date = response["real_date"]
real_time = response["real_time"]
employee_id = response["employee_id"]
tip = response["tip"]
voucher = response["voucher"]
change = response["change"]
child_commerce_code = response["child_commerce_code"]

for voucher_line in response["voucher"]:
    line = voucher_line
```

```text

```
`` DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando Valor hexadecimal: 0x02   Comando 4 Valor ASCII:  0260 Valor hexadecimal: 0x30 0x32 0x36 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código Respuesta 2 Valor Numérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código de comercio 12 Valor Numérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Terminal ID 8 Valor Alfanumérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Ticket 6 Valor ASCII, Número de boleta o ticket   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código de Autorización 6 Valor ASCII   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Monto 9 Valor Numérico Largo máximo: 9 Largo mínimo: 1   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Número Cuotas 2 Valor Numérico Largo máximo: 2 Largo mínimo: 1   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Monto Cuota 9 Valor Numérico (Opcional) Largo máximo: 9 Largo mínimo: 0   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Últimos 4 Digitos 4 Valor Numérico (Opcional) Largo máximo: 4 Largo mínimo: 0   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Número Operación 6 Valor Numérico, Correlativo de Transacción del POS (Opcional) Largo máximo: 6 Largo mínimo: 0   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Tipo de Tarjeta 2 Valor ASCII CR: Crédito DB: Débito   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Fecha Contable 6 Valor ASCII. Se utiliza solo con ventas Débito (Opcional)   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Número de Cuenta 19 Valor ASCII. Se utiliza solo con ventas Débito (Opcional) Largo máximo: 19 Largo mínimo: 0   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Abreviación Tarjeta 2 Valor ASCII (Opcional) Ver Tabla de abreviación de Tarjetas   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Fecha de Transacción 2 Valor ASCII (Opcional) Formato: DDMMAAAA   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Hora de Transacción 6 Valor ASCII (Opcional)  Formato: HHMMSS   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Empleado 4 Valor Numérico (Opcional) Largo máximo: 4 Largo mínimo: 0   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Propina 9 Valor Numérico Largo máximo: 9  Largo mínimo: 0   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Voucher variable Se envía el voucher si el campo Voucher del comando se encuentra en 1   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Vuelto 5 (max) Valor numérico que indica el monto del vuelto seleccionado en el POS.   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Comercio Prestador 12 Valor que indica el código de comercio del prestador. Si la transacción no es multicódigo no presenta valor.   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) XOR del mensaje    Mensaje de Anulación Esta transacción siempre será responsabilidad de la caja y es quien decide cuando realizar una anulación.   El comando de anulación soporta los siguientes parámetros que pueden ser enviados desde la caja.     using Transbank.POSIntegrado; using Transbank.Responses.CommonResponses; //... Task<RefundResponse> response = POSIntegrado.Instance.Refund(21);#include "transbank.h" #include "transbank_serial_utils.h" //... RefundResponse response = refund(21);import cl.transbank.pos.POSIntegrado; import cl.transbank.pos.responses.common.*; //...  POSIntegrado pos = new POSIntegrado(); RefundResponse response = pos.refund(21);import POS from "transbank-pos-sdk-web";  POS.refund(21).then(response => console.log(response));Como respuesta el POS enviará un código de aprobación, acompañado de un código de autorización. En caso de rechazo el código de error está definido en la tabla de respuestas. Ver tabla de respuestas "FunctionCode": 1210 "ResponseCode": 0 "CommerceCode": 597029414300 "TerminalId": "ABCD1234" "AuthorizationCode": "ABCD1234" "OperationID": 123456 "ResponseMessage": "Aprobado" "Success": true  La caja envía el requerimiento y espera como respuesta <ACK>/<NAK>, en caso de que llegue un <NAK>, debe reintentar el envío del requerimiento 2 veces más. Si recibe un <ACK> debe esperar la respuesta de la transacción. El POS envía el requerimiento al autorizador, en caso de ser aprobada se guarda en batch y se envía la respuesta a la caja. En el caso de ser rechazada se envía la respuesta a la caja indicando el error. La caja al recibir la respuesta envía un <ACK> si el mensaje está correcto, o un <NAK> para el caso en que el <LRC> no corresponda. El POS al recibir el <ACK> vuelve al inicio a la espera de un nuevo comando, para el caso que reciba un <NAK> o no reciba ninguna validación dentro de los próximos 10 segundos; vuelve a enviar la respuesta. Esto lo repetirá 2 veces más.  Solicitud de Anulación    DATO LARGO Comentario     <STX> 1 Indica el inicio de texto o comando Valor hexadecimal: 0x02   Comando 4 Valor ASCII: 1200 Valor hexadecimal: 0x31 0x32 0x30 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Número de Operación 6 Valor Numérico, Correlativo de Transacción del POSLargo máximo: 6   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) XOR del mensaje    Mensaje en ASCII: <STX>1200|10|<ETX><LRC> Mensaje en Hexadecimal: {0x02, 0x31, 0x32, 0x30, 0x30, 0x7c, 0x31, 0x30, 0x7c, 0x03, 0x01} Respuesta de Anulación    int functionCodeResponse = response.getFunctionCode(); int responseCodeResponse = response.getResponseCode(); String responseMessageResponse = response.getResponseMessage(); Boolean successResponse = response.getSuccess(); long commerceCodeResponse = response.getCommerceCode(); String terminalIdResponse = response.getTerminalId(); String authorizationCodeResponse = response.getAuthorizationCode(); int operationIdResponse = response.getOperationID();       string responseValue = response.Response; string rawResponse = response.RawResponse; string functionCode = response.FunctionCode; int? responseCode = response.ResponseCode; bool hasValidParse = response.HasValidParse; IReadOnlyList parseErrors = response.ParseErrors; bool success = response.Success; string responseMessage = response.ResponseMessage; long? commerceCodeResponse = response.CommerceCode; string terminalId = response.TerminalId; string authorizationCode = response.AuthorizationCode; int? operationID = response.OperationID;       const functionCode = response.functionCode; const responseCode = response.responseCode; const commerceCode = response.commerceCode; const terminalId = response.terminalId; const authorizationCode = response.authorizationCode; const operationIdResponse = response.operationId; const responseMessage = response.responseMessage; const successful = response.successful;       function_code = response["function_code"] response_code = response["response_code"] response_message = response["response_message"] success = response["success"] commerce_code_response = response["commerce_code"] terminal_id = response["terminal_id"] authorization_code = response["authorization_code"] operation_number = response["operation_number"]       const functionCodeResponse = response.functionCode; const responseCodeResponse = response.responseCode; const commerceCodeResponse = response.commerceCode; const terminalIdResponse = response.terminalId; const authorizationCodeResponse = response.authorizationCode; const operationIdResponse = response.operationId; const responseMessageResponse = response.responseMessage; const successfulResponse = response.successful;          DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando valor hexadecimal: 0x02   Comando 4 Valor ASCII: 1210Valor hexadecimal: 0x31 0x32 0x31 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código de Respuesta 2 Valor Numérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código de comercio 12 Valor Numérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Terminal ID 8 Valor Alfanumérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código de Autorización 6 Valor AlfanuméricoLargo máximo: 6   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Número de Operación 6 Valor Numérico, Correlativo de Transacción del POSLargo máximo: 6   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) XOR del mensaje    Mensaje de Cierre Este comando es gatillado por la caja y no recibe parámetros. El POS ejecuta la transacción de cierre contra el Autorizador (no se contempla Batch Upload). Como respuesta el POS Integrado enviará un aprobado o rechazado. (Puedes ver la tabla de respuestas en este link)     using Transbank.POSIntegrado; using Transbank.Responses.IntegradoResponse; //... Task<CloseResponse> response = POSIntegrado.Instance.Close();#include "transbank.h" #include "transbank_serial_utils.h" //... BaseResponse response = register_close(); }import cl.transbank.pos.POSIntegrado; import cl.transbank.pos.responses.integrado.*; //...  POSIntegrado pos = new POSIntegrado(); CloseResponse response = pos.close()import POS from "transbank-pos-sdk-web";  POS.closeDay()El resultado del cierre de caja se entrega en la forma de un objeto CloseResponse en .NET o Java, o una estructura BaseResponse en el caso de la librería C. Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo TransbankCloseException. {     "FunctionCode": 510,     "ResponseMessage": "Aprobado",     "Success": true,     "CommerceCode": 550062700310,     "TerminalId": "ABC1234C" }  La caja envía el requerimiento y espera como respuesta <ACK>/<NAK>, en caso de que llegue un <NAK>, debe reintentar el envío del requerimiento 2 veces. Si recibe un <ACK> debe esperar la respuesta de la transacción. El POS envía requerimiento al Autorizador, en caso de ser aprobada, se borra Batch y se envía respuesta a la caja. En caso de ser rechazada se envía respuesta a la caja indicando el error. La caja al recibir la respuesta envía un <ACK> si el mensaje está correcto, o un <NAK> para el caso en que el LRC no corresponde. El POS al recibir el <ACK> vuelve al inicio a esperar un nuevo comando, para el caso que recibe un <NAK> vuelve a enviar la respuesta 2 veces más.    Solicitud de Cierre    DATO LARGO Comentario     <STX> 1 Indica el inicio de texto o comando valor hexadecimal: 0x02   Comando 4 valor ASCII: 0500 valor hexadecimal: 0x30 0x35 0x30 0x30   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje en ASCII: <STX>0500||<ETX>6 Mensaje en Hexadecimal: {0x02, 0x30, 0x35, 0x30, 0x30, 0x7c, 0x7c, 0x03, 0x06} Respuesta de Cierre    int functionCodeResponse = response.getFunctionCode(); int responseCodeResponse = response.getResponseCode(); String responseMessageResponse = response.getResponseMessage(); Boolean successResponse = response.getSuccess(); int txCountResponse = response.getTxCount(); int txTotalResponse = response.getTxTotal();         string responseValue = response.Response; string rawResponse = response.RawResponse; string functionCode = response.FunctionCode; int? responseCode = response.ResponseCode; bool hasValidParse = response.HasValidParse; IReadOnlyList parseErrors = response.ParseErrors; bool success = response.Success; string responseMessage = response.ResponseMessage; int? txCount = response.TxCount; int? txTotal = response.TxTotal;       const functionCode = response.functionCode; const responseCode = response.responseCode; const txCount = response.txCount; const txTotal = response.txTotal; const responseMessage = response.responseMessage; const successful = response.successful;         function_code = response["function_code"] response_code = response["response_code"] response_message = response["response_message"] tx_count = response["tx_count"] tx_total = response["tx_total"]         const functionCodeResponse = response.functionCode; const responseCodeResponse = response.responseCode; const txCountResponse = response.txCount; const txTotalResponse = response.txTotal; const responseMessageResponse = response.responseMessage; const successfulResponse = response.successful;      DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando valor hexadecimal: 0x02   Comando 4 Valor ASCII:  0510 valor hexadecimal: 0x30 0x35 0x31 0x30   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código Respuesta 2 Valor Numérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código de comercio 12 Valor Numérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Terminal ID 8 Valor Alfanumérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje de Totales Esta operación le permitirá a la caja obtener desde el POS un resumen con el monto total y la cantidad de transacciones que se han realizado hasta el minuto y que aún permanecen en la memoria del POS. Además la caja podrá determinar si existen transacciones que no fueron informadas desde el POS, haciendo una comparación de los totales entre la caja y el POS. La impresión del Voucher con el resumen será realizada por el POS.   using Transbank.POSIntegrado; using Transbank.Responses.CommonResponses; using Transbank.Responses.IntegradoResponse; //... Task<TotalsResponse> response = POSIntegrado.Instance.Totals();#include "transbank.h" #include "transbank_serial_utils.h" //... TotalsCResponse response = get_totals(); }import cl.transbank.pos.POSIntegrado; import cl.transbank.pos.responses.integrado.*; //...  POSIntegrado pos = new POSIntegrado(); TotalsResponse response = pos.totals();import POS from "transbank-pos-sdk-web";  POS.getTotals().then(response => console.log(response));El resultado de la transacción entrega en la forma de un objeto TotalsResponse en .NET o Java, o una estructura TotalsCResponse en el caso de la librería C. Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo TransbankTotalsException en .NET y en Java. {     "Function": 710,     "Response": "Aprobado",     "TX Count": 3,     // Cantidad de transacciones     "TX Total": 15000 // Suma total de los montos de cada transacción } Solicitud de Totales    DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando Valor hexadecimal: 0x02   Comando 4 Valor ASCII: 0700 Valor hexadecimal: 0x30 0x37 0x30 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) del XOR del mensaje    Mensaje en ASCII: <STX>0700||<ETX><EOT> Mensaje en Hexadecimal: {0x02, 0x30, 0x37, 0x30, 0x30, 0x7c, 0x7c, 0x03, 0x04} Respuesta de Totales    DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando Valor hexadecimal: 0x02   Comando 4 Valor ASCII: 0710 Valor hexadecimal: 0x30 0x37 0x31 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Código Respuesta 2 Valor Numérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Cantidad de transacciones 3 Valor Numérico   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Totales 9 Valor Numérico   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) del XOR del mensaje    Mensaje en ASCII: <STX>0710|00|1|2000<ETX>J Mensaje en Hexadecimal: {0x02, 0x30, 0x37, 0x31, 0x30, 0x7c, 0x30, 0x30, 0x7c, 0x31, 0x7c, 0x32, 0x30, 0x30, 0x30, 0x03, 0x04} Mensaje Detalle de Ventas Esta operación solicita al POS todas las transacciones que se han realizado y permanecen en la memoria del POS. El parámetro que recibe esta función es de tipo booleano e indica si se realiza la impresión del detalle en el POS. En el caso de que no se solicite la impresión, el POS envía todas las transacciones a la caja, una por una.   using Transbank.POSIntegrado; using Transbank.Responses.IntegradoResponse; //... bool printOnPOS = false; Task<List<DetailResponse>> response = POSIntegrado.Instance.Details(printOnPOS);#include "transbank.h" #include "transbank_serial_utils.h" //... bool print_on_pos = false; char *response = sales_detail(print_on_pos); }import cl.transbank.pos.POS; //... List<DetailResponse> ldr = POS.getInstance().details(false);import cl.transbank.pos.POSIntegrado; import cl.transbank.pos.responses.integrado.*; //...  POSIntegrado pos = new POSIntegrado(); boolean printOnPOS = false; List<DetailResponse> response = pos.details(printOnPOS);El resultado de la transacción entrega una lista de objetos  DetailResponse en .NET y Java, o un char * en el caso de la librería C. Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo TransbankSalesDetailException en .NET y Java. [   {     "Function": 261,     "Response": "Aprobado",     "Commerce Code": 550062700310,     "Terminal Id": "ABC1234C",     "Ticket": "AB123",     "Authorization Code": "XZ123456",     "Amount": 15000,     "Last 4 Digits": 6677,     "Operation Number": 60,     "Card Type": "CR",     "Accounting Date": "28/10/2019 22:35:12",     "Account Number": "30000000",     "Card Brand": "AX",     "Real Date": "28/10/2019 22:35:12",     "Employee Id": ,     "Tip": 1500,     "Shares Amount": 5000,     "Shares Number": 3,   },   {     "Function": 261,     "Response": "Aprobado",     "Commerce Code": 550062700310,     "Terminal Id": "ABC1234C",     "Ticket": "AB123",     "Authorization Code": "XZ123456",     "Amount": 15000,     "Last 4 Digits": 6677,     "Operation Number": 60,     "Card Type": "CR",     "Accounting Date": "28/10/2019 22:35:12",     "Account Number": "30000000",     "Card Brand": "AX",     "Real Date": "28/10/2019 22:35:12",     "Employee Id": ,     "Tip": 1500,     "Shares Amount": 5000,     "Shares Number": 3,   } ] Solicitud de Detalle de Ventas    DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando Valor hexadecimal: 0x02   Comando 4 Valor ASCII: 0260 Valor hexadecimal: 0x30 0x32 0x36 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Imprimir en Caja 1 Valor Numérico: Imprimir en POS:: 0Enviar a Caja:1   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) del XOR del mensaje    Mensaje en ASCII: <STX>0260|1|<ETX><LRC> Mensaje en Hexadecimal: {0x02, 0x30, 0x32, 0x36, 0x30, 0x7c, 0x7c, 0x03, 0x07} Respuesta de Detalle de Ventas             response.forEach(detailResponse -> {       int functionCodeResponse = detailResponse.getFunctionCode();       int responseCodeResponse = detailResponse.getResponseCode();       String responseMessageResponse = detailResponse.getResponseMessage();       Boolean successResponse = detailResponse.getSuccess();       long commerceCodeResponse = detailResponse.getCommerceCode();       String terminalIdResponse = detailResponse.getTerminalId();       String ticketResponse = detailResponse.getTicket();       String authorizationCodeResponse = detailResponse.getAuthorizationCode();       int amountResponse = detailResponse.getAmount();       int last4DigitsResponse = detailResponse.getLast4Digits();       int operationNumberResponse = detailResponse.getOperationNumber();       String cardTypeResponse = detailResponse.getCardType();       Date accountingDateResponse = detailResponse.getAccountingDate();       String accountNumberResponse = detailResponse.getAccountNumber();       String cardBrandResponse = detailResponse.getCardBrand();       Date realDateResponse = detailResponse.getRealDate();       int employeeIdResponse = detailResponse.getEmployeeId();       int tipResponse = detailResponse.getTip();       int sharesAmountResponse = detailResponse.getSharesAmount();       int sharesNumberResponse = detailResponse.getSharesNumber();          List printingFieldResponse = detailResponse.getPrintingField();       printingFieldResponse.forEach(printingLineResponse -> {           String printingLine = printingLineResponse;       });   });                   responses.ForEach(response => {   string responseValue = response.Response;   string rawResponse = response.RawResponse;   string functionCode = response.FunctionCode;   int? responseCode = response.ResponseCode;   bool hasValidParse = response.HasValidParse;   IReadOnlyList parseErrors = response.ParseErrors;   bool success = response.Success;   string responseMessage = response.ResponseMessage;   long? commerceCodeResponse = response.CommerceCode;   string terminalId = response.TerminalId;   string ticketResponse = response.Ticket;   string authorizationCode = response.AuthorizationCode;   int? amountResponse = response.Amount;   int? last4Digits = response.Last4Digits;   int? operationNumber = response.OperationNumber;   string cardType = response.CardType;   DateTime? accountingDate = response.AccountingDate;   string accountNumber = response.AccountNumber;   string cardBrand = response.CardBrand;   DateTime? realDate = response.RealDate;   int? employeeId = response.EmployeeId;   int? tip = response.Tip;   int? installmentsAmount = response.InstallmentsAmount;   int? installmentsNumber = response.InstallmentsNumber;   string rawVoucher = response.RawVoucher; });                 sales.forEach((sale) => {   const functionCode = sale.functionCode;   const responseCode = sale.responseCode;   const commerceCode = sale.commerceCode;   const terminalId = sale.terminalId;   const responseMessage = sale.responseMessage;   const successful = sale.successful;   const ticket = sale.ticket;   const authorizationCode = sale.authorizationCode;   const amount = sale.amount;   const last4Digits = sale.last4Digits;   const operationNumber = sale.operationNumber;   const cardType = sale.cardType;   const accountingDate = sale.accountingDate;   const accountNumber = sale.accountNumber;   const cardBrand = sale.cardBrand;   const realDate = sale.realDate;   const realTime = sale.realTime;   const employeeId = sale.employeeId;   const tip = sale.tip;   const feeAmount = sale.feeAmount;   const feeNumber = sale.feeNumber; });                   for detail_response in response:   function_code = detail_response["function_code"]   response_code = detail_response["response_code"]   response_message = detail_response["response_message"]   success = detail_response["success"]   commerce_code_response = detail_response["commerce_code"]   terminal_id = detail_response["terminal_id"]   ticket_response = detail_response["ticket"]   authorization_code = detail_response["authorization_code"]   amount_response = detail_response["amount"]   last_4_digits = detail_response["last_4_digits"]   operation_number = detail_response["operation_number"]   card_type = detail_response["card_type"]   accounting_date = detail_response["accounting_date"]   account_number = detail_response["account_number"]   card_brand = detail_response["card_brand"]   real_date = detail_response["real_date"]   real_time = detail_response["real_time"]   employee_id = detail_response["employee_id"]   tip = detail_response["tip"]   shares_amount = detail_response["shares_amount"]   shares_number = detail_response["shares_number"]                     const functionCodeResponse = response.functionCode;   const responseCodeResponse = response.responseCode;   const commerceCodeResponse = response.commerceCode;   const terminalIdResponse = response.terminalId;   const responseMessageResponse = response.responseMessage;   const successfulResponse = response.successful;   const ticketResponse = response.ticket;   const authorizationCodeResponse = response.authorizationCode;   const amountResponse = response.amount;   const last4DigitsResponse = response.last4Digits;   const operationNumberResponse = response.operationNumber;   const cardTypeResponse = response.cardType;   const accountingDateResponse = response.accountingDate;   const accountNumberResponse = response.accountNumber;   const cardBrandResponse = response.cardBrand;   const realDateResponse = response.realDate;   const realTimeResponse = response.realTime;   const employeeIdResponse = response.employeeId;   const tipResponse = response.tip;   const feeAmountResponse = response.feeAmount;   const feeNumberResponse = response.feeNumber;            DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando valor hexadecimal: 0x02   Comando 4 Valor ASCII:  0261 valor hexadecimal: 0x30 0x35 0x31 0x30   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código Respuesta 2 Valor Numérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código de comercio 12 Valor Numérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Terminal ID 8 Valor Alfanumérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Ticket 6 Valor ASCII, Número de boleta o ticket   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código de Autorización 6 Valor ASCII   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Monto 9 Valor Numérico Largo máximo: 9 Largo mínimo: 1   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Últimos 4 Dígitos 4 Valor Numérico (Opcional) Largo máximo: 4 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Número Operación 6 Valor Numérico, Correlativo de Transacción del POS (Opcional) Largo máximo: 6 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Tipo de Tarjeta 2 Valor ASCII CR: Crédito DB: Débito   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Fecha Contable 6 Valor ASCII. Se utiliza solo con ventas Débito (Opcional)   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Número de Cuenta 19 Valor ASCII. Se utiliza solo con ventas Débito (Opcional) Largo máximo: 19 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Abreviación Tarjeta 2 Valor ASCII (Opcional) Ver Tabla de abreviación de Tarjetas   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Fecha de Transacción 2 Valor ASCII (Opcional) Formato: DDMMAAAA   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Hora de Transacción 6 Valor ASCII (Opcional)  Formato: HHMMSS   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Empleado 4 Valor Numérico (Opcional) Largo máximo: 4 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Propina 9 Valor Numérico Largo máximo: 9  Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Monto Cuota 9 Valor Numérico (Opcional) Largo máximo: 9 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Número Cuotas 2 Valor Numérico Largo máximo: 2 Largo mínimo: 1   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje Detalle de Ventas Multicódigo Esta operación solicita al POS todas las transacciones que se han realizado y permanecen en la memoria del POS. El parámetro que recibe esta función es de tipo booleano e indica si se realiza la impresión del detalle en el POS. En el caso de que no se solicite la impresión, el POS envía todas las transacciones a la caja, una por una.   using Transbank.POSIntegrado; using Transbank.Responses.IntegradoResponse; //... bool printOnPOS = false; Task<List<MultiCodeDetailResponse>> response = POSIntegrado.Instance.MultiCodeDetails(printOnPOS);// No disponible }import cl.transbank.pos.POSIntegrado; import cl.transbank.pos.responses.integrado.*; //...  POSIntegrado pos = new POSIntegrado(); boolean printOnPOS = false; List<MultiCodeDetailResponse> response = pos.multiCodeDetails(printOnPOS);// No disponibleEl resultado de la transacción entrega una lista de objetos  MultiCodeDetailResponse. Si ocurre algún error al ejecutar la acción en el POS se lanzará una excepción del tipo TransbankMultiCodeDetailException. [   {     "Function": 261,     "Response": "Aprobado",     "Commerce Code": 550062700310,     "Terminal Id": "ABC1234C",     "Ticket": "AB123",     "Authorization Code": "XZ123456",     "Amount": 15000,     "Shares Number": 3,     "Shares Amount": 5000,     "Last 4 Digits": 6677,     "Operation Number": 60,     "Card Type": "CR",     "Accounting Date": "28/10/2019 22:35:12",     "Account Number": "30000000",     "Card Brand": "AX",     "Real Date": "28/10/2019 22:35:12",     "Employee Id": ,     "Tip": 1500,     "Change": 20000,     "CommerceProviderCode": 550062712310   },   {     "Function": 261,     "Response": "Aprobado",     "Commerce Code": 550062700310,     "Terminal Id": "ABC1234C",     "Ticket": "AB123",     "Authorization Code": "XZ123456",     "Amount": 15000,     "Shares Number": 3,     "Shares Amount": 5000,     "Last 4 Digits": 6677,     "Operation Number": 60,     "Card Type": "CR",     "Accounting Date": "28/10/2019 22:35:12",     "Account Number": "30000000",     "Card Brand": "AX",     "Real Date": "28/10/2019 22:35:12",     "Employee Id": ,     "Tip": 1500,     "Change": 20000,     "CommerceProviderCode": 550062712310   } ] Solicitud de Detalle de Ventas Multicódigo    DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando Valor hexadecimal: 0x02   Comando 4 Valor ASCII: 0290 Valor hexadecimal: 0x30 0x32 0x36 0x30   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   Imprimir en Caja 1 Valor Numérico: Imprimir en POS:: 0Enviar a Caja:1   Separador 1 Valor ASCII: | Valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando Valor hexadecimal: 0x03   <LRC> 1 Resultado del cálculo (byte) del XOR del mensaje    Mensaje en ASCII: <STX>0290|1|<ETX><LRC> Mensaje en Hexadecimal: {0x02, 0x30, 0x32, 0x36, 0x30, 0x7c, 0x7c, 0x03, 0x07} Respuesta de Detalle de Ventas Multicódigo         response.forEach(detailResponse -> {   int functionCodeResponse = detailResponse.getFunctionCode();   int responseCodeResponse = detailResponse.getResponseCode();   String responseMessageResponse = detailResponse.getResponseMessage();   Boolean successResponse = detailResponse.getSuccess();   long commerceCodeResponse = detailResponse.getCommerceCode();   String terminalIdResponse = detailResponse.getTerminalId();   String ticketResponse = detailResponse.getTicket();   String authorizationCodeResponse = detailResponse.getAuthorizationCode();   int amountResponse = detailResponse.getAmount();   int sharesNumberResponse = detailResponse.getSharesNumber();   int sharesAmountResponse = detailResponse.getSharesAmount();   int last4DigitsResponse = detailResponse.getLast4Digits();   int operationNumberResponse = detailResponse.getOperationNumber();   String cardTypeResponse = detailResponse.getCardType();   Date accountingDateResponse = detailResponse.getAccountingDate();   String accountNumberResponse = detailResponse.getAccountNumber();   String cardBrandResponse = detailResponse.getCardBrand();   Date realDateResponse = detailResponse.getRealDate();   int employeeIdResponse = detailResponse.getEmployeeId();   int tipResponse = detailResponse.getTip();   int changeResponse = detailResponse.getChange();   long commerceProviderCodeResponse = detailResponse.getCommerceProviderCode();    List printingFieldResponse = detailResponse.getPrintingField();   printingFieldResponse.forEach(printingLineResponse -> {       String printingLine = printingLineResponse;   }); });                   responses.ForEach(response => {   string responseValue = response.Response;   string rawResponse = response.RawResponse;   string functionCode = response.FunctionCode;   int? responseCode = response.ResponseCode;   bool hasValidParse = response.HasValidParse;   IReadOnlyList parseErrors = response.ParseErrors;   bool success = response.Success;   string responseMessage = response.ResponseMessage;   long? commerceCodeResponse = response.CommerceCode;   string terminalId = response.TerminalId;   string ticketResponse = response.Ticket;   string authorizationCode = response.AuthorizationCode;   int? amountResponse = response.Amount;   int? installmentsNumber = response.InstallmentsNumber;   int? installmentsAmount = response.InstallmentsAmount;   int? last4Digits = response.Last4Digits;   int? operationNumber = response.OperationNumber;   string cardType = response.CardType;   DateTime? accountingDate = response.AccountingDate;   string accountNumber = response.AccountNumber;   string cardBrand = response.CardBrand;   DateTime? realDate = response.RealDate;   int? employeeId = response.EmployeeId;   int? tip = response.Tip;   string rawVoucher = response.RawVoucher;   int? change = response.Change;   long? commerceProviderCode = response.CommerceProviderCode; });                                      for detail_response in response:   function_code = detail_response["function_code"]   response_code = detail_response["response_code"]   response_message = detail_response["response_message"]   success = detail_response["success"]   commerce_code_response = detail_response["commerce_code"]   terminal_id = detail_response["terminal_id"]   ticket_response = detail_response["ticket"]   authorization_code = detail_response["authorization_code"]   amount_response = detail_response["amount"]   last_4_digits = detail_response["last_4_digits"]   operation_number = detail_response["operation_number"]   card_type = detail_response["card_type"]   accounting_date = detail_response["accounting_date"]   account_number = detail_response["account_number"]   card_brand = detail_response["card_brand"]   real_date = detail_response["real_date"]   real_time = detail_response["real_time"]   employee_id = detail_response["employee_id"]   tip = detail_response["tip"]   shares_amount = detail_response["shares_amount"]   shares_number = detail_response["shares_number"]   change = detail_response["change"]   child_commerce_code = detail_response["child_commerce_code"]                                   DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando valor hexadecimal: 0x02   Comando 4 Valor ASCII:  0291 valor hexadecimal: 0x30 0x35 0x31 0x30   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código Respuesta 2 Valor Numérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código de comercio 12 Valor Numérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Terminal ID 8 Valor Alfanumérico   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Ticket 6 Valor ASCII, Número de boleta o ticket   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Código de Autorización 6 Valor ASCII   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Monto 9 Valor Numérico Largo máximo: 9 Largo mínimo: 1   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Últimos 4 Digitos 4 Valor Numérico (Opcional) Largo máximo: 4 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Número Operación 6 Valor Numérico, Correlativo de Transacción del POS (Opcional) Largo máximo: 6 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Tipo de Tarjeta 2 Valor ASCII CR: Crédito DB: Débito   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Fecha Contable 6 Valor ASCII. Se utiliza solo con ventas Débito (Opcional)   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Número de Cuenta 19 Valor ASCII. Se utiliza solo con ventas Débito (Opcional) Largo máximo: 19 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Abreviación Tarjeta 2 Valor ASCII (Opcional) Ver Tabla de abreviación de Tarjetas   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Fecha de Transacción 2 Valor ASCII (Opcional) Formato: DDMMAAAA   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Hora de Transacción 6 Valor ASCII (Opcional)  Formato: HHMMSS   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Empleado 4 Valor Numérico (Opcional) Largo máximo: 4 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Propina 9 Valor Numérico Largo máximo: 9  Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Monto Cuota 9 Valor Numérico (Opcional) Largo máximo: 9 Largo mínimo: 0   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Número Cuotas 2 Valor Numérico Largo máximo: 2 Largo mínimo: 1   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Vuelto 5 (max) Valor numérico que indica el monto del vuelto seleccionado en el POS.   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   Comercio Prestador 12 Valor que indica el código de comercio del prestador. Si la transacción no es multicódigo no indica valor   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje de Carga de Llaves Esta transacción permite al POS Integrado del comercio requerir cargar nuevas Working Keys desde Transbank. Como respuesta el POS Integrado enviará un aprobado o rechazado. (Puedes ver la tabla de respuestas en este link)     using Transbank.POSIntegrado; using Transbank.Responses.CommonResponses; //... Task<LoadKeysResponse> response = POSIntegrado.Instance.LoadKeys();#include "transbank.h" #include "transbank_serial_utils.h" //... BaseResponse response = load_keys(); }import cl.transbank.pos.POSIntegrado; import cl.transbank.pos.responses.common.*; //...  POSIntegrado pos = new POSIntegrado(); LoadKeysResponse response = pos.loadKeys();import POS from "transbank-pos-sdk-web";  let printOnPOS = false; POS.loadKeys();El resultado de la carga de llaves se entrega en la forma de un objeto LoadKeysResponse en .NET y en Java, o una estructura BaseResponse en el caso de la librería C. Si ocurre algún error al momento de ejecutar la acción en el POS, se lanzará una excepción del tipo TransbankLoadKeysException. {     "FunctionCode": 810,     "ResponseMessage": "Aprobado",     "Success": true,     "CommerceCode": 550062700310,     "TerminalId": "ABC1234C" }  La caja envía el requerimiento y espera como respuesta <ACK>/<NAK>, en caso de que la respuesta sea negativa, se debe reintentar el envío del requerimiento 2 veces. Si recibe un <ACK> se debe esperar la respuesta de la transacción. El POS envía el requerimiento al Autorizador, en caso de ser aprobado, se guarda la nueva llave y se envía la respuesta a la caja. En caso de ser rechazada se indica el error a la Caja. Al recibir la respuesta por parte del POS, se debe enviar un <ACK> si el LRC del mensaje es correcto, en caso contrario se debe enviar un <NAK>. Si el POS recibe un <ACK> vuelve al inicio y espera un nuevo comando, si recibe un <NAK> reintentará el envío de la respuesta 2 veces.    Solicitud de Carga de Llaves    DATO LARGO Comentario     <STX> 1 Indica el inicio de texto o comando valor hexadecimal: 0x02   Comando 4 valor ASCII: 0800 valor hexadecimal: 0x30 0x38 0x30 0x30   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje en ASCII: <STX>0800<ETX><VT> Mensaje en Hexadecimal: {0x02, 0x30, 0x38, 0x30, 0x30, 0x03, 0x0B} Respuesta de Carga de Llaves    int functionCodeResponse = response.getFunctionCode(); int responseCodeResponse = response.getResponseCode(); String responseMessageResponse = response.getResponseMessage(); Boolean successResponse = response.getSuccess(); long commerceCodeResponse = response.getCommerceCode(); String terminalIdResponse = response.getTerminalId();         string responseValue = response.Response; string rawResponse = response.RawResponse; string functionCode = response.FunctionCode; int? responseCode = response.ResponseCode; bool hasValidParse = response.HasValidParse; IReadOnlyList parseErrors = response.ParseErrors; bool success = response.Success; string responseMessage = response.ResponseMessage; long? commerceCodeResponse = response.CommerceCode; string terminalId = response.TerminalId;         const functionCode = response.functionCode; const responseCode = response.responseCode; const commerceCode = response.commerceCode; const terminalId = response.terminalId; const responseMessage = response.responseMessage; const successful = response.successful;           function_code = response["function_code"] response_code = response["response_code"] response_message = response["response_message"] success = response["success"] commerce_code_response = response["commerce_code"] terminal_id = response["terminal_id"]"]           const functionCodeResponse = response.functionCode; const responseCodeResponse = response.responseCode; const commerceCodeResponse = response.commerceCode; const terminalIdResponse = response.terminalId; const responseMessageResponse = response.responseMessage; const successfulResponse = response.successful;        DATO LARGO COMENTARIO     <STX> 1 Indica inicio de texto o comando valor hexadecimal: 0x02   Comando 4 Valor Alfanumérico:  0810 valor hexadecimal: 0x30 0x38 0x31 0x30   Separador 1 valor Alfanumérico: | valor hexadecimal: 0x7c   Código Respuesta 2 Valor Numérico   Separador 1 valor Alfanumérico: | valor hexadecimal: 0x7c   Código de comercio 12 Valor Numérico   Separador 1 valor Alfanumérico: | valor hexadecimal: 0x7c   Terminal ID 8 Valor Alfanumérico   Separador 1 valor Alfanumérico (Opcional): | valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje de Poll Esta mensaje es enviado por la caja para saber si el POS está conectado. En el SDK el resultado de esta operación es un Booleano o un 0 representado en la constante TBK_OK en el caso de la librería en C. Si ocurre algún error al momento de ejecutar la acción en el POS, se lanzará una excepción del tipo TransbankException.   using Transbank.POSIntegrado; //... Task<bool> connected = POSIntegrado.Instance.Poll();#include "transbank.h" #include "transbank_serial_utils.h" //... int retval = poll(); if (retval == TBK_OK){     //... }import cl.transbank.pos.POSIntegrado; //...  POSIntegrado pos = new POSIntegrado(); boolean pollResult = pos.poll();import POS from "transbank-pos-sdk-web";  let printOnPOS = false; POS.poll().then(result => console.log(result));  La caja envía el requerimiento y espera como respuesta <ACK>, en caso de recibir <ACK>, esto indica que el POS se encuentra operativo y listo para recibir comandos. si no se recibe respuesta o es <NAK> se debe reintentar el envío del comando 2 veces.  Solicitud Poll    DATO LARGO Comentario     <STX> 1 Indica el inicio de texto o comando valor hexadecimal: 0x02   Comando 4 valor Alfanumérico: 0100 valor hexadecimal: 0x30 0x31 0x30 0x30   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje en ASCII: <STX>0100<ETX><STX> Mensaje en Hexadecimal: {0x02, 0x30, 0x31, 0x30, 0x30, 0x03, 0x02} Respuesta Poll    DATO LARGO COMENTARIO     <ACK> 1 Indica correcta recepción del comando valor hexadecimal: 0x06    Mensaje de Cambio a POS Normal Este comando le permitirá a la caja realizar el cambio de modalidad a través de un comando. El POS debe estar en modo integrado y al recibir el comando quedara en modo normal.  El resultado de esta operación es un Booleano en el caso del SDK o un 0 representado en la constante TBK_OK en el caso de la librería en C. Si ocurre algún error al momento de ejecutar la acción en el POS, se lanzará una excepción del tipo TransbankException.   using Transbank.POSIntegrado; //... Task<bool> isInNormalMode = POSIntegrado.Instance.SetNormalMode();#include "transbank.h" #include "transbank_serial_utils.h" //... int retval = set_normal_mode(); if (retval == TBK_OK){     //... }import cl.transbank.pos.POSIntegrado; //...  POSIntegrado pos = new POSIntegrado(); boolean isInNormalMode = pos.setNormalMode();import POS from "transbank-pos-sdk-web";  let printOnPOS = false; POS.setNormalMode().then(result => console.log(result));  La caja envía el requerimiento y espera como respuesta <ACK>, en caso de recibir <ACK>, esto indica que el POS cambio se realizó correctamente, si no se recibe respuesta o es <NAK> se debe reintentar el envío del comando 2 veces.  Solicitud Cambio a POS Normal    DATO LARGO Comentario     <STX> 1 Indica el inicio de texto o comando valor hexadecimal: 0x02   Comando 4 valor ASCII: 0300 valor hexadecimal: 0x30 0x33 0x30 0x30   Separador 1 valor ASCII: | valor hexadecimal: 0x7c   <ETX> 1 Indica el fin de texto o comando valor hexadecimal: 0x03   LRC 1 Resultado del calculo del LRC del mensaje    Mensaje en ASCII: <STX>0300<ETX><NUL> Mensaje en Hexadecimal: {0x02, 0x30, 0x33, 0x30, 0x30, 0x03, 0x00} Respuesta Cambio a POS Normal    DATO LARGO COMENTARIO     <ACK> 1 Indica correcta recepción del comando valor hexadecimal: 0x06      Tabla de respuestas    Respuesta Código     Aprobado 00   Rechazado 01   Host no Responde 02   Conexión Fallo 03   Transacción ya Fue Anulada 04   No existe Transacción para Anular 05   Tarjeta no Soportada 06   Transacción Cancelada desde el POS 07   No puede Anular Transacción Débito 08   Error Lectura Tarjeta 09   Monto menor al mínimo permitido 10   No existe venta 11   Transacción No Soportada 12   Debe ejecutar cierre 13   No hay Tono 14   Archivo BITMAP.DAT no encontrado. Favor cargue 15   Error Formato Respuesta del HOST 16   Error en los 4 últimos dígitos. 17   Menú invalido 18   ERROR_TARJ_DIST 19   Tarjeta Invalida 20   Anulación. No Permitida 21   TIMEOUT 22   Impresora Sin Papel 24   Fecha Invalida 25   Debe Cargar Llaves 26   Debe Actualizar 27   Error en Número de Cuotas 60   Error en Armado de Solicitud 61   Problema con el Pinpad interno 62   Error al Procesar la Respuesta del Host 65   Superó Número Máximo de Ventas, Debe Ejecutar Cierre 67   Error Genérico, Falla al Ingresar Montos 68   Error de formato Campo de Boleta MAX 6 70   Error de Largo Campo de Impresión 71   Error de Monto Venta, Debe ser Mayor que 0 72   Terminal ID no configurado 73   Debe Ejecutar CIERRE 74   Comercio no tiene Tarjetas Configuradas 75   Supero Número Máximo de Ventas, Debe Ejecutar CIERRE 76   Debe Ejecutar Cierre 77   Esperando Leer Tarjeta 78   Solicitando Confirmar Monto 79   Solicitando Ingreso de Clave 81   Enviando transacción al Host 82   Error Cantidad Cuotas 88   Declinada 93   Error al Procesar Respuesta 94   Error al Imprimir TASA 95      Tabla de Abreviación de Tarjetas    Tarjeta Abreviación     VISA VI   MASTERCARD MC   CABAL CA   CREDENCIAL CR   AMEX AX   CERRADA CE   DINNERS DC   PRESTO TP   MAGNA MG   MAS (CENCOSUD) TM   RIPLEY RP   EXTRA EX   CMR TC   REDCOMPRA DB ``