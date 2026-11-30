---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/posautoservicio
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:37.720250Z'
content_hash: 1c2b0effefec40f9eafdb185919bdf4f05404a564eef1834ee442880498266cc
breadcrumbs: []
parent: null
order: 7
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:37.720250+00:00'
---

# POS Autoservicio <a id="pos-autoservicio"></a>

## Protocolo de Comunicación <a id="protocolo-de-comunicacion"></a>


							La comunicación a través de una puerta serial `RS232` tiene velocidades
							que van
							desde los 1200 Bps hasta 115200 Bps (`8N1`). La velocidad inicial del POS es de
							19200 Bps `8N1`.
							La comunicación a través del puerto USB, esta con velocidad de 115200 Bps
							(`8N1`).
							Si cambia el tipo de comunicación de serial a USB, quedará seteada
							automáticamente a la velocidad anteriormente descrita.

							![Diagrama de Comunicación](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/diagrama-comunicacion-caja-pos.png)
### Flujo de comunicación <a id="flujo-de-comunicacion"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Termino</b>"]
  h_1["<b>Descripción</b>"]
  c_0_0["`ACK`"]
  c_0_1["Lo envía el POS o la caja como aviso de recepción OK. *Hex*: `0x06`"]
  c_1_0["`NAK`"]
  c_1_1["Lo envía el POS o la caja cuando el `LRC` calculado no corresponde al enviado. *Hex*: `0x15`"]
  c_2_0["Timeout1"]
  c_2_1["Es el tiempo de espera del `ACK` o `NAK` para reintentar el envío del requerimiento por la caja y la respuesta desde ..."]
  c_3_0["`LRC`"]
  c_3_1["Es un byte que se concatena luego del `` `` y que se calcula realizando un `XOR` byte a byte del mensaje, el cual con..."]
  c_4_0["Timeout2"]
  c_4_1["Es el tiempo de espera de la respuesta por la caja luego de recibir el `ACK` del requerimiento."]
  c_5_0["`STX`"]
  c_5_1["Indica el INICIO del mensaje *Hex*: `0x02`"]
  c_6_0["`ETX`"]
  c_6_1["Indica el FIN del mensaje *Hex*: `0x03`"]
```

| Termino | Descripción |
|---|---|
| `ACK` | Lo envía el POS o la caja como aviso de recepción OK.    										*Hex*: `0x06` |
| `NAK` | Lo envía el POS o la caja cuando el `LRC` calculado no 										corresponde al enviado.    										*Hex*: `0x15` |
| Timeout1 | Es el tiempo de espera del `ACK` o `NAK` para reintentar 										el envío del requerimiento por la caja y la respuesta desde el POS. |
| `LRC` | Es un byte que se concatena luego del `` <FIN COMANDO> `` y que se 										calcula realizando un `XOR` byte a byte del mensaje, el cual consta 										de: 										`<DATA>` + `` <FIN COMANDO> ``. |
| Timeout2 | Es el tiempo de espera de la respuesta por la caja luego de recibir 										el `ACK` del requerimiento. |
| `STX` | Indica el INICIO del mensaje    										*Hex*: `0x02` |
| `ETX` | Indica el FIN del mensaje    										*Hex*: `0x03` |


**Ejemplo de calculo LRC**
Para este protocolo, el LRC se calcula sobre el contenido y el fin de texto, **excluyendo el inicio de texto (\<STX\>).**
**Comando de ejemplo:**
`<STX>0200|123|<ETX>`
Desglose Hexadecimal:
- `` <STX>: 0x02 `` (Se omite del cálculo)
- `` Datos (0200|123|): 0x30 0x32 0x30 0x30 0x7C 0x31 0x32 0x33 0x7C ``
- `` <ETX> : 0x03 ``

**Operación (XOR):**  Se realiza la operación XOR ( ^ ) byte a byte desde el primer dato hasta el :
`` (0x30 ^ 0x32 ^ 0x30 ^ 0x30 ^ 0x7C ^ 0x31 ^ 0x32 ^ 0x33 ^ 0x7C ^ 0x03) = 0x31 ``
**Resultado: ** El LRC calculado es **0x31** (hexadecimal) o **1** (ASCII).
Por lo tanto, el mensaje completo para enviar al POS Integrado es:
`` <STX>                    DATOS                      <ETX>   LRC 0x02  0x30 0x32 0x30 0x30 0x7C 0x31 0x32 0x33 0x7C   0x03   0x31 ``
**Ojo: En la respuesta que entrega el POS Autoservicio**, el LRC calculado** considera el inicio de texto (\<STX\>).** 
	Por lo tanto, la operación cambia a la siguiente forma
**Operación (XOR):**`` (0x02 ^ 0x30 ^ 0x32 ^ 0x30 ^ 0x30 ^ 0x7C ^ 0x31 ^ 0x32 ^ 0x33 ^ 0x7C ^ 0x03) = 0x33 ``
**Resultado: ** El LRC calculado es **0x33** (hexadecimal) o **3** (ASCII).
	Por lo tanto, el mensaje completo para enviar al POS Integrado es:
`` <STX>                    DATOS                      <ETX>   LRC 0x02  0x30 0x32 0x30 0x30 0x7C 0x31 0x32 0x33 0x7C   0x03   0x33 ``
## Primeros pasos <a id="primeros-pasos"></a>

### Listar puertos disponibles <a id="listar-puertos-disponibles"></a>

```text
import cl.transbank.pos.POSAutoservicio;
//...
POSAutoservicio pos = new POSAutoservicio();
List<String> ports = pos.listPorts();
```

```text
using Transbank.POSAutoservicio;
//...
List<string> ports = POSIntegrado.Instance.ListPorts();
```

```text
pos.listPorts().then( (ports) => {
    console.log(ports);
}).catch( (err) => {
    console.log('Ocurrió un error inesperado', err);
});
```


							Puedes utilizar la función específica de cada uno de los SDK, para identificar los
							puertos y seleccionar el que se haya conectado al POS.
### Abrir un puerto serial <a id="abrir-un-puerto-serial"></a>

```text
import cl.transbank.pos.POSAutoservicio;
//...
POSAutoservicio pos = new POSAutoservicio();
String port = "COM4";
int baudRate = 19200;
pos.openPort(port, baudRate);
```

```text
using Transbank.POSAutoservicio;
//...
string portName = "COM3";
POSAutoservicio.Instance.OpenPort(portName);
```

```text
let portName = "/dev/tty.usbserial-1410"; // Ejemplo en MAC
let portName = "COM4"; // Ejemplo en caso de Windows
pos.connect(portName).then( (response) => {
    console.log('Conectado correctamente');
}).catch( (err) => {
    console.log('Ocurrió un error inesperado', err);
});
```


							Para abrir un puerto serial y comunicarte con el POS Autoservicio, necesitarás el
							nombre del puerto.
							También necesitarás el baudrate al cual está configurado el puerto serial del
							POS Autoservicio (por defecto es 19200).

							Si el puerto no puede ser abierto, se lanzará una excepción
							`TransbankException` en .NET y Java.
### Cerrar un puerto serial <a id="cerrar-un-puerto-serial"></a>

```text
import cl.transbank.pos.POSAutoservicio;
//...
POSAutoservicio pos = new POSAutoservicio();
pos.closePort();
```

```text
using Transbank.POSAutoservicio;
//...
POSAutoservicio.Instance.ClosePort();
```

```text
pos.disconnect().then( (response) => {
    console.log('Puerto desconectado correctamente');
}).catch( (err) => {
    console.log('Ocurrió un error inesperado', err);
});
```


							Al finalizar el uso del POS, o si se desea desconectar de la Caja se debe liberar el puerto
							serial abierto anteriormente.
## Mensajes <a id="mensajes"></a>

### Mensaje de Venta <a id="mensaje-de-venta"></a>

Este comando es enviado por la caja para solicitar la ejecución de una venta. Los
							siguientes parámetros deben ser enviados desde la caja:
- `Monto`: Monto en pesos informados al POS. Este parámetro es remitido a
								Transbank para realizar la autorización.
- `` Número Ticket/Boleta ``: Número de la operación de venta.
- `` Campo impresión ``: Indica si el POS debe devolver un voucher formateado.
							
- `` Enviar Mensaje ``: Indica al POS si debe enviar a la caja de mensajes de
								estatus
								de la transacción mientras se realiza la venta.

```text
import cl.transbank.pos.POSAutoservicio;
import cl.transbank.pos.responses.autoservicio.*;
//...
POSAutoservicio pos = new POSAutoservicio();
SaleResponse response = pos.sale(amount, ticket, true);
```

```text
using Transbank.POSAutoservicio;
using Transbank.Responses.CommonResponses;
using Transbank.Responses.AutoservicioResponse;
//...
Task<SaleResponse> response = POSAutoservicio.Instance.Sale(amount, ticket, true);
```

```text
pos.sale(1500, '12423').then( (response) => {
	console.log('Sale finalizado. Respuesta', response);
}).catch( (err) => {
	console.log('Ocurrió un error inesperado', err);
});
```

```text
{
	"Function": 210,
	"ResponseCode": 0,
	"ResponseMessage": "Aprobado",
	"Commerce Code": 550062700310,
	"Terminal Id": "ABC1234C",
	"Ticket": "ABC123",
	"Authorization Code": "XZ123456",
	"Amount": 15000,
	"Last 4 Digits": 6677,
	"Operation Number": 60,
	"Card Type": "CR",
	"Accounting Date": "28/10/2019 22:35:12",
	"Account Number": "30000000000",
	"Card Brand": "AX",
	"Real Date": "28/10/2019 22:35:12",
	"Printing Field:": List<string>,
	"Shares Type": 3,
	"Shares Number": 3,
	"Shares Amount": 5000,
	"Shares Type Gloss": " "
}
```


							![Diagrama de Secuencia Venta](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/diagrama-venta.png)
1. 
								La caja envía el requerimiento y espera como respuesta
								`<ACK>`/`<NAK>`, en caso de que llegue un
								`<NAK>`, debe reintentar el envío del
								requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta
								de la transacción.
							
2. 
								El POS solicita los datos al usuario, y envía el requerimiento al Autorizador, en
								caso de ser aprobada, se guarda en Batch y se envía respuesta a la caja. En caso
								de ser rechazada se
								envía respuesta a la caja indicando el error.
							
3. La caja al recibir la respuesta envía un `<ACK>` si el mensaje
								está correcto, o un `<NAK>` para el caso en que el
								`LRC` no corresponde.
							
4. El POS al recibir el `<ACK>` vuelve al inicio a esperar un nuevo
								comando, para el caso que recibe un `<NAK>` vuelve a enviar la
								respuesta 2 veces más.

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
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`Monto`"]
  c_3_1["9"]
  c_3_2["Valor Numérico que debe ser convertido a hexadecimal."]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Número de ticket / boleta ``"]
  c_5_1["20"]
  c_5_2["Valor ASCII, Número de boleta o ticket, que debe ser convertido a hexadecimal"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Campo impresión ``"]
  c_7_1["1"]
  c_7_2["Indica si entrega voucher formateado 1 = Sí, 0 = No"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`` Enviar mensajes ``"]
  c_9_1["1"]
  c_9_2["Indica al POS si debe enviar mensajes intermedios o de estado de la transacción *1*: Envía Mensajes *0*: No envía men..."]
  c_10_0["``"]
  c_10_1["1"]
  c_10_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_11_0["``"]
  c_11_1["1"]
  c_11_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*valor hexadecimal*: `0x02` |
| `Comando` | 4 | *valor ASCII*: `0200`     										*valor hexadecimal*: `` 0x30 0x32 0x30 0x30 `` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico que debe ser convertido a hexadecimal. |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de ticket / boleta `` | 20 | Valor ASCII, Número de boleta o ticket, que debe ser convertido a 										hexadecimal |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | 1 | Indica si entrega voucher formateado 1 = Sí, 0 = No |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Enviar mensajes `` | 1 | Indica al POS si debe enviar mensajes intermedios o de estado de la 										transacción     										*1*: Envía Mensajes    										*0*: No envía mensajes |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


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
int last4DigitsResponse = response.getLast4Digits();
int operationNumberResponse = response.getOperationNumber();
String cardTypeResponse = response.getCardType();
Date accountingDateResponse = response.getAccountingDate();
String accountNumberResponse = response.getAccountNumber();
String cardBrandResponse = response.getCardBrand();
Date realDateResponse = response.getRealDate();
int sharesTypeResponse = response.getSharesType();
int sharesNumberResponse = response.getSharesNumber();
int sharesAmountResponse = response.getSharesAmount();
String sharesTypeCommentResponse = response.getSharesTypeComment();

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
int? last4Digits = response.Last4Digits;
int? operationNumber = response.OperationNumber;
string cardType = response.CardType;
DateTime? accountingDate = response.AccountingDate;
string accountNumber = response.AccountNumber;
string cardBrand = response.CardBrand;
DateTime? realDate = response.RealDate;
string rawVoucher = response.RawVoucher;
int? installmentsType = response.InstallmentsType;
int? installmentsNumber = response.InstallmentsNumber;
int? installmentsAmount = response.InstallmentsAmount;
string installmentsTypeDescription = response.InstallmentsTypeDescription;

response.PrintingField.ForEach(line =>
{
	string voucherLine = line;
});
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const responseMessage = response.responseMessage;
const commerceCode = response.commerceCode;
const terminalId = response.terminalId;
const successful = response.successful;
const ticketResponse = response.ticket;
const authorizationCode = response.authorizationCode;
const amountResponse = response.amount;
const last4Digits = response.last4Digits;
const operationNumber = response.operationNumber;
const cardType = response.cardType;
const accountingDate = response.accountingDate;
const accountNumber = response.accountNumber;
const cardBrand = response.cardBrand;
const realDate = response.realDate;
const realTime = response.realTime;
const voucher = response.voucher;
const shareType = response.shareType;
const sharesNumber = response.sharesNumber;
const sharesAmount = response.sharesAmount;
const sharesTypeComment = response.sharesTypeComment;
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
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`` Número de ticket / boleta ``"]
  c_9_1["20"]
  c_9_2["Valor Alfanumérico"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor Alfanumérico (opcional)"]
  c_12_0["`` Separador de campo ``"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico"]
  c_14_0["`` Separador de campo ``"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_15_0["`` Últimos 4 dígitos tarjeta ``"]
  c_15_1["4"]
  c_15_2["Valor Numérico"]
  c_16_0["`` Separador de campo ``"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_17_0["`` Número de operación ``"]
  c_17_1["6"]
  c_17_2["Correl"]
  c_18_0["`` Separador de campo ``"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_19_0["`` Tipo de Tarjeta ``"]
  c_19_1["2"]
  c_19_2["*CR*: Crédito *DB*: Débito"]
  c_20_0["`` Separador de campo ``"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_21_0["`` Fecha Contable ``"]
  c_21_1["6"]
  c_21_2["Valor ASCII. Se utiliza si es tarjeta de Débito"]
  c_22_0["`` Separador de campo ``"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_23_0["`` Número de Cuenta ``"]
  c_23_1["19"]
  c_23_2["Valor ASCII. Se utiliza si es tarjeta de Débito"]
  c_24_0["`` Separador de campo ``"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_25_0["`` Abreviación Tarjeta ``"]
  c_25_1["2"]
  c_25_2["Ejemplo: VI = VISA MC = Mastercard"]
  c_26_0["`` Separador de campo ``"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_27_0["`` Fecha transacción ``"]
  c_27_1["8"]
  c_27_2["Formato: `DDMMAAAA`"]
  c_28_0["`` Separador de campo ``"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_29_0["`` Hora transacción ``"]
  c_29_1["6"]
  c_29_2["Formato: `HHMMSS`"]
  c_30_0["`` Separador de campo ``"]
  c_30_1["1 (opcional)"]
  c_30_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_31_0["`` Campo impresión ``"]
  c_31_1["Variable (opcional)"]
  c_31_2["Campo depende si la caja requiere voucher formateado"]
  c_32_0["`` Separador de campo ``"]
  c_32_1["1 (opcional)"]
  c_32_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_33_0["`` Tipo cuota ``"]
  c_33_1["2 (opcional)"]
  c_33_2["Campo correspondiente al tipo de cuota. Depende si el comercio cuenta con el producto cuotas contratado. Valores: 01 ..."]
  c_34_0["`` Separador de campo ``"]
  c_34_1["1 (opcional)"]
  c_34_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_35_0["`` Número cuota ``"]
  c_35_1["2 (opcional)"]
  c_35_2["Campo correspondiente al número de cuota. Depende si comercio cuenta con el producto cuotas contratado. Valores; 02 =..."]
  c_36_0["`` Separador de campo ``"]
  c_36_1["1 (opcional)"]
  c_36_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_37_0["`` Monto cuota ``"]
  c_37_1["12 máximo (opcional)"]
  c_37_2["Campo correspondiente al monto de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_38_0["`` Separador de campo ``"]
  c_38_1["1 (opcional)"]
  c_38_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_39_0["`` Glosa tipo cuota ``"]
  c_39_1["30 (máximo)"]
  c_39_2["Campo correspondiente a la glosa del tipo de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_40_0["``"]
  c_40_1["1"]
  c_40_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_41_0["`LRC`"]
  c_41_1["1"]
  c_41_2["Resultado del calculo del `LRC` del mensaje"]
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
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\"]
  c_9_0["`` Número de ticket / boleta ``"]
  c_9_1["20"]
  c_9_2["Valor Alfanumérico"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor Alfanumérico (opcional)"]
  c_12_0["`` Separador de campo ``"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico"]
  c_14_0["`` Separador de campo ``"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\"]
  c_15_0["`` Últimos 4 dígitos tarjeta ``"]
  c_15_1["4"]
  c_15_2["Valor Numérico"]
  c_16_0["`` Separador de campo ``"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\"]
  c_17_0["`` Número de operación ``"]
  c_17_1["6"]
  c_17_2["Correl"]
  c_18_0["`` Separador de campo ``"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\"]
  c_19_0["`` Tipo de Tarjeta ``"]
  c_19_1["2"]
  c_19_2["*CR*: Crédito *DB*: Débito"]
  c_20_0["`` Separador de campo ``"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\"]
  c_21_0["`` Fecha Contable ``"]
  c_21_1["6"]
  c_21_2["Valor ASCII. Se utiliza si es tarjeta de Débito"]
  c_22_0["`` Separador de campo ``"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\"]
  c_23_0["`` Número de Cuenta ``"]
  c_23_1["19"]
  c_23_2["Valor ASCII. Se utiliza si es tarjeta de Débito"]
  c_24_0["`` Separador de campo ``"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\"]
  c_25_0["`` Abreviación Tarjeta ``"]
  c_25_1["2"]
  c_25_2["Ejemplo: VI = VISA MC = Mastercard"]
  c_26_0["`` Separador de campo ``"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\"]
  c_27_0["`` Fecha transacción ``"]
  c_27_1["8"]
  c_27_2["Formato: `DDMMAAAA`"]
  c_28_0["`` Separador de campo ``"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\"]
  c_29_0["`` Hora transacción ``"]
  c_29_1["6"]
  c_29_2["Formato: `HHMMSS`"]
  c_30_0["`` Separador de campo ``"]
  c_30_1["1 (opcional)"]
  c_30_2["*valor ASCII*: `\"]
  c_31_0["`` Campo impresión ``"]
  c_31_1["Variable (opcional)"]
  c_31_2["Campo depende si la caja requiere voucher formateado"]
  c_32_0["`` Separador de campo ``"]
  c_32_1["1 (opcional)"]
  c_32_2["*valor ASCII*: `\"]
  c_33_0["`` Tipo cuota ``"]
  c_33_1["2 (opcional)"]
  c_33_2["Campo correspondiente al tipo de cuota. Depende si el comercio cuenta con el producto cuotas contratado. Valores: 01 ..."]
  c_34_0["`` Separador de campo ``"]
  c_34_1["1 (opcional)"]
  c_34_2["*valor ASCII*: `\"]
  c_35_0["`` Número cuota ``"]
  c_35_1["2 (opcional)"]
  c_35_2["Campo correspondiente al número de cuota. Depende si comercio cuenta con el producto cuotas contratado. Valores; 02 =..."]
  c_36_0["`` Separador de campo ``"]
  c_36_1["1 (opcional)"]
  c_36_2["*valor ASCII*: `\"]
  c_37_0["`` Monto cuota ``"]
  c_37_1["12 máximo (opcional)"]
  c_37_2["Campo correspondiente al monto de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_38_0["`` Separador de campo ``"]
  c_38_1["1 (opcional)"]
  c_38_2["*valor ASCII*: `\"]
  c_39_0["`` Glosa tipo cuota ``"]
  c_39_1["30 (máximo)"]
  c_39_2["Campo correspondiente a la glosa del tipo de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_40_0["``"]
  c_40_1["1"]
  c_40_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_41_0["`LRC`"]
  c_41_1["1"]
  c_41_2["Resultado del calculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando     										*valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0210`     										*valor hexadecimal*: `` 0x30 0x32 0x31 0x30 `` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de ticket / boleta `` | 20 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código de Autorización `` | 6 | Valor Alfanumérico (opcional) |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Últimos 4 dígitos tarjeta `` | 4 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número  de operación `` | 6 | Correl |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Tipo de Tarjeta `` | 2 | *CR*: Crédito     										*DB*: Débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Fecha Contable `` | 6 | Valor ASCII. Se utiliza si es tarjeta de Débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de Cuenta `` | 19 | Valor ASCII. Se utiliza si es tarjeta de Débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Abreviación Tarjeta `` | 2 | Ejemplo:    										VI = VISA    										MC = Mastercard |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Fecha transacción `` | 8 | Formato: `DDMMAAAA` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Hora transacción `` | 6 | Formato: `HHMMSS` |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | Variable (opcional) | Campo depende si la caja requiere voucher formateado |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Tipo cuota `` | 2 (opcional) | Campo correspondiente al tipo de cuota. 										Depende si el comercio cuenta con el 										producto cuotas contratado.    										Valores:    										01 = cuota normal    										03 = cuota contado    										04 = n cuotas |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número cuota `` | 2 (opcional) | Campo correspondiente al número de cuota. 										Depende si comercio cuenta con el 										producto cuotas contratado.    										Valores;    										02 = 2 cuotas    										03 = 3 uotas    										xx = xx cuotas |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Monto cuota `` | 12 máximo (opcional) | Campo correspondiente al monto de cuota. 										Depende si comercio cuenta con el 										producto cuotas contratado. |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Glosa tipo cuota `` | 30 (máximo) | Campo correspondiente a la glosa del tipo de cuota. 										Depende si comercio cuenta con el producto cuotas contratado. |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*valor hexadecimal*: `0x03` |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje |


**Ejemplo**

							Requerimiento:  

							`<STX>0200|10000||1|0<ETX><LRC>`

							Respuesta:  

							`` <STX>0210|00|597033311777|V1700005||395561|000010000|1679| 								000054|CR|||VI|2610 2018|145117| COMPROBANTE DE VENTA CON PIN PAGO EN CUOTAS 								TARJETA DE CREDITO Pruebas UX100 Desa Huerfanos 770 Piso 8 								Santiago 597033311777-U18.1A1 FECHA HORA TERMINAL26/10/18 								14:51:17 V1700005 NUMERO DE TARJETA B-VI************1679 								TOTAL: $ 10.000NUMERO DE CUOTAS: 02TIPO DE CUOTAS: CUOTAS 								SIN INTERESVALOR CUOTA 1: $ 5.000VALOR CUOTA 2: $ 5.000NUMERO DE 								BOLETA: NUMERO DE OPERACION: 000054CODIGO DE AUTORIZACION: 								395561 GRACIAS POR SU COMPRA ACEPTO PAGAR SEGÚN 								CONTRATO CON EMISOR |01|03|5000|CUOTAS SIN INTERES 								<ETX><LRC> ``
### Mensaje de venta multicódigo <a id="mensaje-de-venta-multicodigo"></a>


							Este comando es enviado por la caja para solicitar la ejecución de una venta para los
							distintos códigos de comercio asociados en el POS. Solo los códigos de comercios virtuales o
							hijos pueden realizar ventas, el código de comercio del POS es distinto y no puede realizar
							ventas. Los siguientes parámetros deben ser enviados desde la caja:
- `Monto`: Monto en pesos informados al POS. Este parámetro es remitido a
								Transbank para realizar la autorización.
- `` Número Ticket/Boleta ``: Número de la operación de venta.
- `` Campo Impresión ``: Indica si el POS debe devolver un voucher formateado.
- `` Enviar Mensaje ``: Indica al POS si debe enviar a la caja mensajes de estatus
								de la transacción mientras se realiza la venta.
- `` Comercio prestador ``: Código de comercio que ejecutará la venta.

```text
import cl.transbank.pos.POSAutoservicio;
import cl.transbank.pos.responses.autoservicio.*;

POSAutoservicio pos = new POSAutoservicio();
MultiCodeSaleResponse response = pos.multiCodeSale(amount, ticket, commerceCode, true, true);
```

```text
using Transbank.POSAutoservicio;
using Transbank.Responses.CommonResponse;
using Transbank.Responses.AutoservicioResponse;

Task<MultiCodeSaleResponse> response = POSAutoservicio.Instance.MultiCodeSale(amount, ticket, commerceCode, true, true);
```

```text
// No Disponible
```

**Solicitud de Venta Multicódigo**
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
  c_1_2["*valor ASCII*: `0270` *valor hexadecimal*: `` 0x30 0x32 0x37 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`Monto`"]
  c_3_1["9"]
  c_3_2["Valor numérico que debe ser convertido a hexadecimal."]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Número de ticket / boleta ``"]
  c_5_1["20"]
  c_5_2["Valor ASCII, Número de boleta o ticket, que debe ser convertido a hexadecimal"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Campo impresión ``"]
  c_7_1["1"]
  c_7_2["Indica si entrega voucher formateado 1 = Sí, 0 = No"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`` Enviar mensajes ``"]
  c_9_1["1"]
  c_9_2["Indica al POS si debe enviar mensajes intermedios o de estado de la transacción 1: Envía Mensajes 0: No envía mensajes"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_11_0["`` Comercio prestador ``"]
  c_11_1["12"]
  c_11_2["Valor que indica el código de comercio del prestador"]
  c_12_0["``"]
  c_12_1["1"]
  c_12_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`."]
  c_13_0["`LRC`"]
  c_13_1["1"]
  c_13_2["Resultado del calculo del `LRC` del mensaje."]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*valor hexadecimal*: `0x02` |
| `Comando` | 4 | *valor ASCII*: `0270`     										*valor hexadecimal*: `` 0x30 0x32 0x37 0x30 `` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor numérico que debe ser convertido a hexadecimal. |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de ticket / boleta `` | 20 | Valor ASCII, Número de boleta o ticket, que debe ser convertido a 										hexadecimal |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | 1 | Indica si entrega voucher formateado 1 = Sí, 0 = No |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Enviar mensajes `` | 1 | Indica al POS si debe enviar mensajes intermedios o de estado de la transacción    										1: Envía Mensajes    										0: No envía mensajes |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Comercio prestador `` | 12 | Valor que indica el código de comercio del prestador |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*valor hexadecimal*: `0x03`. |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje. |


**Respuesta**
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
  c_1_2["*Valor ASCII*: `0271` *valor hexadecimal*: `` 0x30 0x32 0x37 0x31 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`` Número de ticket / boleta ``"]
  c_9_1["20"]
  c_9_2["Valor Alfanumérico"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor Alfanumérico (opcional)"]
  c_12_0["`` Separador de campo ``"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico"]
  c_14_0["`` Separador de campo ``"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_15_0["`` Últimos 4 dígitos tarjeta ``"]
  c_15_1["4"]
  c_15_2["Valor Numérico"]
  c_16_0["`` Separador de campo ``"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_17_0["`` Número de operación ``"]
  c_17_1["6"]
  c_17_2["Correl"]
  c_18_0["`` Separador de campo ``"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_19_0["`` Tipo de Tarjeta ``"]
  c_19_1["2"]
  c_19_2["*CR*: Crédito *DB*: Débito"]
  c_20_0["`` Separador de campo ``"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_21_0["`` Fecha Contable ``"]
  c_21_1["6"]
  c_21_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_22_0["`` Separador de campo ``"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_23_0["`` Número de cuenta ``"]
  c_23_1["19"]
  c_23_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_24_0["`` Separador de campo ``"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_25_0["`` Abreviación tarjeta ``"]
  c_25_1["2"]
  c_25_2["Ejemplo: VI=VISA, MC=Mastercard"]
  c_26_0["`` Separador de campo ``"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_27_0["`` Fecha transacción ``"]
  c_27_1["8"]
  c_27_2["*Formato*: `DDMMAAAA`"]
  c_28_0["`` Separador de campo ``"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_29_0["`` Hora transacción ``"]
  c_29_1["6"]
  c_29_2["* Formato*: `HHMMSS`"]
  c_30_0["`` Separador de campo ``"]
  c_30_1["1"]
  c_30_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_31_0["`` Comercio Prestador ``"]
  c_31_1["12"]
  c_31_2["Valor que indica el código de comercio del prestador"]
  c_32_0["`` Separador de campo ``"]
  c_32_1["1 (opcional)"]
  c_32_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_33_0["`` Campo impresión ``"]
  c_33_1["Variable (opcional)"]
  c_33_2["Campo depende si la caja requiere voucher formateado"]
  c_34_0["`` Separador de campo ``"]
  c_34_1["1 (opcional)"]
  c_34_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_35_0["`` Tipo cuota ``"]
  c_35_1["2 (opcional)"]
  c_35_2["Campo correspondiente al tipo de cuota. Depende si el comercio cuenta con el producto cuotas contratado. Valores: 01 ..."]
  c_36_0["`` Separador de campo ``"]
  c_36_1["1 (opcional)"]
  c_36_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_37_0["`` Número cuota ``"]
  c_37_1["2 (opcional)"]
  c_37_2["Campo correspondiente al número de cuota. Depende si comercio cuenta con el producto cuotas contratado. Valores; 02 =..."]
  c_38_0["`` Separador de campo ``"]
  c_38_1["1 (opcional)"]
  c_38_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_39_0["`` Monto cuota ``"]
  c_39_1["12 máximo (opcional)"]
  c_39_2["Campo correspondiente al monto de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_40_0["`` Separador de campo ``"]
  c_40_1["1 (opcional)"]
  c_40_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_41_0["`` Glosa tipo cuota ``"]
  c_41_1["30 (máximo)"]
  c_41_2["Campo correspondiente a la glosa del tipo de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_42_0["``"]
  c_42_1["1"]
  c_42_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_43_0["`LRC`"]
  c_43_1["1"]
  c_43_2["Resultado del calculo del `LRC` del mensaje"]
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
  c_1_2["*Valor ASCII*: `0271` *valor hexadecimal*: `` 0x30 0x32 0x37 0x31 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\"]
  c_9_0["`` Número de ticket / boleta ``"]
  c_9_1["20"]
  c_9_2["Valor Alfanumérico"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor Alfanumérico (opcional)"]
  c_12_0["`` Separador de campo ``"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico"]
  c_14_0["`` Separador de campo ``"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\"]
  c_15_0["`` Últimos 4 dígitos tarjeta ``"]
  c_15_1["4"]
  c_15_2["Valor Numérico"]
  c_16_0["`` Separador de campo ``"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\"]
  c_17_0["`` Número de operación ``"]
  c_17_1["6"]
  c_17_2["Correl"]
  c_18_0["`` Separador de campo ``"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\"]
  c_19_0["`` Tipo de Tarjeta ``"]
  c_19_1["2"]
  c_19_2["*CR*: Crédito *DB*: Débito"]
  c_20_0["`` Separador de campo ``"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\"]
  c_21_0["`` Fecha Contable ``"]
  c_21_1["6"]
  c_21_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_22_0["`` Separador de campo ``"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\"]
  c_23_0["`` Número de cuenta ``"]
  c_23_1["19"]
  c_23_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_24_0["`` Separador de campo ``"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\"]
  c_25_0["`` Abreviación tarjeta ``"]
  c_25_1["2"]
  c_25_2["Ejemplo: VI=VISA, MC=Mastercard"]
  c_26_0["`` Separador de campo ``"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\"]
  c_27_0["`` Fecha transacción ``"]
  c_27_1["8"]
  c_27_2["*Formato*: `DDMMAAAA`"]
  c_28_0["`` Separador de campo ``"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\"]
  c_29_0["`` Hora transacción ``"]
  c_29_1["6"]
  c_29_2["* Formato*: `HHMMSS`"]
  c_30_0["`` Separador de campo ``"]
  c_30_1["1"]
  c_30_2["*valor ASCII*: `\"]
  c_31_0["`` Comercio Prestador ``"]
  c_31_1["12"]
  c_31_2["Valor que indica el código de comercio del prestador"]
  c_32_0["`` Separador de campo ``"]
  c_32_1["1 (opcional)"]
  c_32_2["*valor ASCII*: `\"]
  c_33_0["`` Campo impresión ``"]
  c_33_1["Variable (opcional)"]
  c_33_2["Campo depende si la caja requiere voucher formateado"]
  c_34_0["`` Separador de campo ``"]
  c_34_1["1 (opcional)"]
  c_34_2["*valor ASCII*: `\"]
  c_35_0["`` Tipo cuota ``"]
  c_35_1["2 (opcional)"]
  c_35_2["Campo correspondiente al tipo de cuota. Depende si el comercio cuenta con el producto cuotas contratado. Valores: 01 ..."]
  c_36_0["`` Separador de campo ``"]
  c_36_1["1 (opcional)"]
  c_36_2["*valor ASCII*: `\"]
  c_37_0["`` Número cuota ``"]
  c_37_1["2 (opcional)"]
  c_37_2["Campo correspondiente al número de cuota. Depende si comercio cuenta con el producto cuotas contratado. Valores; 02 =..."]
  c_38_0["`` Separador de campo ``"]
  c_38_1["1 (opcional)"]
  c_38_2["*valor ASCII*: `\"]
  c_39_0["`` Monto cuota ``"]
  c_39_1["12 máximo (opcional)"]
  c_39_2["Campo correspondiente al monto de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_40_0["`` Separador de campo ``"]
  c_40_1["1 (opcional)"]
  c_40_2["*valor ASCII*: `\"]
  c_41_0["`` Glosa tipo cuota ``"]
  c_41_1["30 (máximo)"]
  c_41_2["Campo correspondiente a la glosa del tipo de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_42_0["``"]
  c_42_1["1"]
  c_42_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_43_0["`LRC`"]
  c_43_1["1"]
  c_43_2["Resultado del calculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando     										*valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0271`     										*valor hexadecimal*: `` 0x30 0x32 0x37 0x31 `` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de ticket / boleta `` | 20 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código de Autorización `` | 6 | Valor Alfanumérico (opcional) |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Últimos 4 dígitos tarjeta `` | 4 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de operación `` | 6 | Correl |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Tipo de Tarjeta `` | 2 | *CR*: Crédito     										*DB*: Débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Fecha Contable `` | 6 | Valor ASCII. Se utiliza si es tarjeta de débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de cuenta `` | 19 | Valor ASCII. Se utiliza si es tarjeta de débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Abreviación tarjeta `` | 2 | Ejemplo: VI=VISA, MC=Mastercard |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Fecha transacción `` | 8 | *Formato*: `DDMMAAAA` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Hora transacción `` | 6 | * Formato*: `HHMMSS` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Comercio Prestador `` | 12 | Valor que indica el código de comercio del prestador |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | Variable (opcional) | Campo depende si la caja requiere voucher formateado |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Tipo cuota `` | 2 (opcional) | Campo correspondiente al tipo de cuota. 										Depende si el comercio cuenta con el 										producto cuotas contratado.    										Valores:    										01 = cuota normal    										03 = cuota contado    										04 = n cuotas |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número cuota `` | 2 (opcional) | Campo correspondiente al número de cuota. 										Depende si comercio cuenta con el 										producto cuotas contratado.    										Valores;    										02 = 2 cuotas    										03 = 3 uotas    										xx = xx cuotas |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Monto cuota `` | 12 máximo (opcional) | Campo correspondiente al monto de cuota. 										Depende si comercio cuenta con el 										producto cuotas contratado. |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Glosa tipo cuota `` | 30 (máximo) | Campo correspondiente a la glosa del tipo de cuota. 										Depende si comercio cuenta con el producto cuotas contratado. |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*valor hexadecimal*: `0x03` |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje |


**Ejemplo**

							Requerimiento:  

							`<STX>0270|25000|123456|1|0|597001600402<ETX><LRC>`

							Respuesta:  

							`` <STX>0271|00|597001600402|653UX003|123456|831679| 								000026001|2383|000039|CR||| AX|25112020|145014|597001600403| 								**************************************** 								AVISO DE PREMIO **************************************** 								PRUEBA TITULO LARGO 597001600403 25/11/2020 								PEL3DTHMONTO FELICITACIONES 								USTED SE HA GANADO XYX H2H PEL 3 - 								PREMIO COMIENZA Y TERMINA CON - PEL 3 H2H XYX 								EQUIVALENTES A : 1500 CODIGO DEL PREMIO 831679- 								00014340 ESTE VALOR SERA ABONADO EN 								SU ESTADO DE CUENTA SIGUIENTE O SUBSIGUIENTE 								COMPROBANTE DE VENTA PAGO EN CUOTAS TARJETA DE CREDITO 								PRUEBA TITULO LARGO Multicomercio Paraiso Springfield 								597001600402-U20.1V1 597001600403 FECHA HORA 								TERMINAL25/11/20 14:50:14 653UX003 NUMERO DE TARJETA 								C-AX***********2383 AMEX A000000025010402TOTAL: $ 								26.001NUMERO DE CUOTAS : 06TIPO DE CUOTAS : CUOTAS SIN INTERESMONTO 								CUOTA : $ 4.336TASA INTERES : 0,00%NUMERO DE BOLETA: 								123456NUMERO DE OPERACION: 000039CODIGO DE AUTORIZACION: 831679 								GRACIAS POR SU COMPRA ACEPTO PAGAR SEGÚN CONTRATO CON EMISOR 								TRANSACCION PREMIADA CODIGO DEL PREMIO :00014340 								|04|06|4336|CUOTAS SIN INTERES 								<ETX><LRC> ``
### Mensaje de Última Venta <a id="mensaje-de-ultima-venta"></a>


							Comando enviado por la caja solicitando al POS los datos de la última venta guardada en memoria,
							teniendo como dato relevante en la respuesta el número de ticket o boleta.

							Este comando debe ser utilizado por la caja para el caso en que no recibe respuesta al comando de venta,
							y validará el campo ticket o boleta contra el número de ticket asignado al cobro de la transacción,
							en caso que los números comparados sean distintos, la caja debe reintentar el cobro ejecutando nuevamente
							de la transacción de venta, para el caso en que coinciden, significa que el cobro ya fue realizado.
```text
import cl.transbank.pos.POSAutoservicio;
import cl.transbank.pos.responses.autoservicio.*;

POSAutoservicio pos = new POSAutoservicio();
LastSaleResponse lastSaleResponse = pos.lastSale();
```

```text
using Transbank.POSAutoservicio;
using Transbank.Responses.AutoservicioResponse;

Task<LastSaleResponse> response = POSAutoservicio.Instance.LastSale();
```

```text
POS.getLastSale().then( (response) => {
  console.log('getLastSale ejecutado. Respuesta: ', response);
}).catch( (err) => {
  console.log('Ocurrió un error inesperado', err);
});
```

```text
{
    "Function": 260,
    "ResponseCode": 0,
    "ResponseMessage": "Aprobado",
    "Commerce Code": 550062700310,
    "Terminal Id": "ABC1234C",
    "Ticket": "AB123",
    "Authorization Code": "XZ123456",
    "Amount": 15000,
    "Last 4 Digits": 6677,
    "Operation Number": 60,
    "Card Type": "CR",
    "Accounting Date": "28/10/2019 22:35:12",
    "Account Number": "300000000",
    "Card Brand": "AX",
    "Real Date": "28/10/2019 22:35:12",
    "Printing Field": List<string>,
    "Shares Type": 3,
    "Shares Number": 3,
    "Shares Amount": 5000,
    "Shares Type Gloss": " "
}
```


							![Diagrama de Secuencia Última Venta](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/diagrama-ultima-venta.png)
1. 
								La caja envía el requerimiento y espera como respuesta `<ACK>`.
								Si recibe un `<ACK>` la caja debe esperar la respuesta del **POS**,
								en caso de recibir un `<NAK>` debe reintentar enviando el comando 2 veces.
							
2. 
								Una vez recibida la respuesta, la caja calcula el `<LRC>`
								(especificado más adelante en el protocolo de comunicación) del mensaje y lo compara con el recibido,
								si coinciden la caja envía un `<ACK>` al **POS** dando por finalizado el comando,
								en caso contrario envía un `<NAK>`, y vuelve a esperar la respuesta del **POS**.
							

**Solicitud de Última venta**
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
  c_1_2["*valor ASCII*: `0250` *valor hexadecimal*: `` 0x30 0x32 0x35 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`` Campo impresión ``"]
  c_3_1["1"]
  c_3_2["Indica si entrega voucher formateado 1 = Sí, 0 = No"]
  c_4_0["``"]
  c_4_1["1"]
  c_4_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`."]
  c_5_0["`LRC`"]
  c_5_1["1"]
  c_5_2["Resultado del calculo del `LRC` del mensaje."]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*valor hexadecimal*: `0x02` |
| `Comando` | 4 | *valor ASCII*: `0250`     										*valor hexadecimal*: `` 0x30 0x32 0x35 0x30 `` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | 1 | Indica si entrega voucher formateado 1 = Sí, 0 = No |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*valor hexadecimal*: `0x03`. |
| `LRC` | 1 | Resultado del calculo del `LRC` del mensaje. |


**Respuesta**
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
int last4DigitsResponse = response.getLast4Digits();
int operationNumberResponse = response.getOperationNumber();
String cardTypeResponse = response.getCardType();
Date accountingDateResponse = response.getAccountingDate();
String accountNumberResponse = response.getAccountNumber();
String cardBrandResponse = response.getCardBrand();
Date realDateResponse = response.getRealDate();
int sharesTypeResponse = response.getSharesType();
int sharesNumberResponse = response.getSharesNumber();
int sharesAmountResponse = response.getSharesAmount();
String sharesTypeCommentResponse = response.getSharesTypeComment();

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
int? last4Digits = response.Last4Digits;
int? operationNumber = response.OperationNumber;
string cardType = response.CardType;
DateTime? accountingDate = response.AccountingDate;
string accountNumber = response.AccountNumber;
string cardBrand = response.CardBrand;
DateTime? realDate = response.RealDate;
string rawVoucher = response.RawVoucher;
int? installmentsType = response.InstallmentsType;
int? installmentsNumber = response.InstallmentsNumber;
int? installmentsAmount = response.InstallmentsAmount;
string installmentsTypeDescription = response.InstallmentsTypeDescription;

response.PrintingField.ForEach(line =>
{
	string voucherLine = line;
});
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const responseMessage = response.responseMessage;
const commerceCode = response.commerceCode;
const terminalId = response.terminalId;
const successful = response.successful;
const ticket = response.ticket;
const authorizationCode = response.authorizationCode;
const amount = response.amount;
const last4Digits = response.last4Digits;
const operationNumber = response.operationNumber;
const cardType = response.cardType;
const accountingDate = response.accountingDate;
const accountNumber = response.accountNumber;
const cardBrand = response.cardBrand;
const realDate = response.realDate;
const realTime = response.realTime;
const voucher = response.voucher;
const shareType = response.shareType;
const sharesNumber = response.sharesNumber;
const sharesAmount = response.sharesAmount;
const sharesTypeComment = response.sharesTypeComment;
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
  c_1_2["*Valor ASCII*: `0260` *valor hexadecimal*: `` 0x30 0x32 0x36 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_9_0["`` Número de ticket / boleta ``"]
  c_9_1["20"]
  c_9_2["Valor Alfanumérico"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor Alfanumérico (opcional)"]
  c_12_0["`` Separador de campo ``"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico"]
  c_14_0["`` Separador de campo ``"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_15_0["`` Últimos 4 dígitos tarjeta ``"]
  c_15_1["4"]
  c_15_2["Valor Numérico"]
  c_16_0["`` Separador de campo ``"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_17_0["`` Número de operación ``"]
  c_17_1["6"]
  c_17_2["Correl"]
  c_18_0["`` Separador de campo ``"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_19_0["`` Tipo de Tarjeta ``"]
  c_19_1["2"]
  c_19_2["*CR*: Crédito *DB*: Débito"]
  c_20_0["`` Separador de campo ``"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_21_0["`` Fecha Contable ``"]
  c_21_1["6"]
  c_21_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_22_0["`` Separador de campo ``"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_23_0["`` Número de cuenta ``"]
  c_23_1["19"]
  c_23_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_24_0["`` Separador de campo ``"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_25_0["`` Abreviación tarjeta ``"]
  c_25_1["2"]
  c_25_2["Ejemplo: VI=VISA, MC=Mastercard"]
  c_26_0["`` Separador de campo ``"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_27_0["`` Fecha transacción ``"]
  c_27_1["8"]
  c_27_2["*Formato*: `DDMMAAAA`"]
  c_28_0["`` Separador de campo ``"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_29_0["`` Hora transacción ``"]
  c_29_1["6"]
  c_29_2["* Formato*: `HHMMSS`"]
  c_30_0["`` Separador de campo ``"]
  c_30_1["1 (opcional)"]
  c_30_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_31_0["`` Campo impresión ``"]
  c_31_1["Variable (opcional)"]
  c_31_2["Campo depende si la caja requiere voucher formateado"]
  c_32_0["`` Separador de campo ``"]
  c_32_1["1 (opcional)"]
  c_32_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_33_0["`` Tipo cuota ``"]
  c_33_1["2 (opcional)"]
  c_33_2["Campo correspondiente al tipo de cuota. Depende si el comercio cuenta con el producto cuotas contratado. Valores: 01 ..."]
  c_34_0["`` Separador de campo ``"]
  c_34_1["1 (opcional)"]
  c_34_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_35_0["`` Número cuota ``"]
  c_35_1["2 (opcional)"]
  c_35_2["Campo correspondiente al número de cuota. Depende si comercio cuenta con el producto cuotas contratado. Valores; 02 =..."]
  c_36_0["`` Separador de campo ``"]
  c_36_1["1 (opcional)"]
  c_36_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_37_0["`` Monto cuota ``"]
  c_37_1["12 máximo (opcional)"]
  c_37_2["Campo correspondiente al monto de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_38_0["`` Separador de campo ``"]
  c_38_1["1 (opcional)"]
  c_38_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_39_0["`` Glosa tipo cuota ``"]
  c_39_1["30 (máximo)"]
  c_39_2["Campo correspondiente a la glosa del tipo de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_40_0["``"]
  c_40_1["1"]
  c_40_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_41_0["``"]
  c_41_1["1"]
  c_41_2["Resultado del calculo del `LRC` del mensaje"]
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
  c_1_2["*Valor ASCII*: `0260` *valor hexadecimal*: `` 0x30 0x32 0x36 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*valor ASCII*: `\"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*valor ASCII*: `\"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*valor ASCII*: `\"]
  c_9_0["`` Número de ticket / boleta ``"]
  c_9_1["20"]
  c_9_2["Valor Alfanumérico"]
  c_10_0["`` Separador de campo ``"]
  c_10_1["1"]
  c_10_2["*valor ASCII*: `\"]
  c_11_0["`` Código de Autorización ``"]
  c_11_1["6"]
  c_11_2["Valor Alfanumérico (opcional)"]
  c_12_0["`` Separador de campo ``"]
  c_12_1["1"]
  c_12_2["*valor ASCII*: `\"]
  c_13_0["`Monto`"]
  c_13_1["9"]
  c_13_2["Valor Numérico"]
  c_14_0["`` Separador de campo ``"]
  c_14_1["1"]
  c_14_2["*valor ASCII*: `\"]
  c_15_0["`` Últimos 4 dígitos tarjeta ``"]
  c_15_1["4"]
  c_15_2["Valor Numérico"]
  c_16_0["`` Separador de campo ``"]
  c_16_1["1"]
  c_16_2["*valor ASCII*: `\"]
  c_17_0["`` Número de operación ``"]
  c_17_1["6"]
  c_17_2["Correl"]
  c_18_0["`` Separador de campo ``"]
  c_18_1["1"]
  c_18_2["*valor ASCII*: `\"]
  c_19_0["`` Tipo de Tarjeta ``"]
  c_19_1["2"]
  c_19_2["*CR*: Crédito *DB*: Débito"]
  c_20_0["`` Separador de campo ``"]
  c_20_1["1"]
  c_20_2["*valor ASCII*: `\"]
  c_21_0["`` Fecha Contable ``"]
  c_21_1["6"]
  c_21_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_22_0["`` Separador de campo ``"]
  c_22_1["1"]
  c_22_2["*valor ASCII*: `\"]
  c_23_0["`` Número de cuenta ``"]
  c_23_1["19"]
  c_23_2["Valor ASCII. Se utiliza si es tarjeta de débito"]
  c_24_0["`` Separador de campo ``"]
  c_24_1["1"]
  c_24_2["*valor ASCII*: `\"]
  c_25_0["`` Abreviación tarjeta ``"]
  c_25_1["2"]
  c_25_2["Ejemplo: VI=VISA, MC=Mastercard"]
  c_26_0["`` Separador de campo ``"]
  c_26_1["1"]
  c_26_2["*valor ASCII*: `\"]
  c_27_0["`` Fecha transacción ``"]
  c_27_1["8"]
  c_27_2["*Formato*: `DDMMAAAA`"]
  c_28_0["`` Separador de campo ``"]
  c_28_1["1"]
  c_28_2["*valor ASCII*: `\"]
  c_29_0["`` Hora transacción ``"]
  c_29_1["6"]
  c_29_2["* Formato*: `HHMMSS`"]
  c_30_0["`` Separador de campo ``"]
  c_30_1["1 (opcional)"]
  c_30_2["*valor ASCII*: `\"]
  c_31_0["`` Campo impresión ``"]
  c_31_1["Variable (opcional)"]
  c_31_2["Campo depende si la caja requiere voucher formateado"]
  c_32_0["`` Separador de campo ``"]
  c_32_1["1 (opcional)"]
  c_32_2["*valor ASCII*: `\"]
  c_33_0["`` Tipo cuota ``"]
  c_33_1["2 (opcional)"]
  c_33_2["Campo correspondiente al tipo de cuota. Depende si el comercio cuenta con el producto cuotas contratado. Valores: 01 ..."]
  c_34_0["`` Separador de campo ``"]
  c_34_1["1 (opcional)"]
  c_34_2["*valor ASCII*: `\"]
  c_35_0["`` Número cuota ``"]
  c_35_1["2 (opcional)"]
  c_35_2["Campo correspondiente al número de cuota. Depende si comercio cuenta con el producto cuotas contratado. Valores; 02 =..."]
  c_36_0["`` Separador de campo ``"]
  c_36_1["1 (opcional)"]
  c_36_2["*valor ASCII*: `\"]
  c_37_0["`` Monto cuota ``"]
  c_37_1["12 máximo (opcional)"]
  c_37_2["Campo correspondiente al monto de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_38_0["`` Separador de campo ``"]
  c_38_1["1 (opcional)"]
  c_38_2["*valor ASCII*: `\"]
  c_39_0["`` Glosa tipo cuota ``"]
  c_39_1["30 (máximo)"]
  c_39_2["Campo correspondiente a la glosa del tipo de cuota. Depende si comercio cuenta con el producto cuotas contratado."]
  c_40_0["``"]
  c_40_1["1"]
  c_40_2["Indica el fin de texto o comando *valor hexadecimal*: `0x03`"]
  c_41_0["``"]
  c_41_1["1"]
  c_41_2["Resultado del calculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando     										*valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0260`     										*valor hexadecimal*: `` 0x30 0x32 0x36 0x30 `` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de ticket / boleta `` | 20 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Código de Autorización `` | 6 | Valor Alfanumérico (opcional) |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `Monto` | 9 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Últimos 4 dígitos tarjeta `` | 4 | Valor Numérico |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de operación `` | 6 | Correl |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Tipo de Tarjeta `` | 2 | *CR*: Crédito     										*DB*: Débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Fecha Contable `` | 6 | Valor ASCII. Se utiliza si es tarjeta de débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número de cuenta `` | 19 | Valor ASCII. Se utiliza si es tarjeta de débito |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Abreviación tarjeta `` | 2 | Ejemplo: VI=VISA, MC=Mastercard |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Fecha transacción `` | 8 | *Formato*: `DDMMAAAA` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Hora transacción `` | 6 | * Formato*: `HHMMSS` |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | Variable (opcional) | Campo depende si la caja requiere voucher formateado |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Tipo cuota `` | 2 (opcional) | Campo correspondiente al tipo de cuota. 										Depende si el comercio cuenta con el 										producto cuotas contratado.    										Valores:    										01 = cuota normal    										03 = cuota contado    										04 = n cuotas |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Número cuota `` | 2 (opcional) | Campo correspondiente al número de cuota. 										Depende si comercio cuenta con el 										producto cuotas contratado.    										Valores;    										02 = 2 cuotas    										03 = 3 uotas    										xx = xx cuotas |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Monto cuota `` | 12 máximo (opcional) | Campo correspondiente al monto de cuota. 										Depende si comercio cuenta con el 										producto cuotas contratado. |
| `` Separador de campo `` | 1 (opcional) | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Glosa tipo cuota `` | 30 (máximo) | Campo correspondiente a la glosa del tipo de cuota. 										Depende si comercio cuenta con el producto cuotas contratado. |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del calculo del `LRC` del mensaje |


**Ejemplo**

							Requerimiento:  

							`<STX>0250|1<ETX><LRC>`

							Respuesta:  

							`` <STX>0260|00|597033311777|V1700005||389169|000005360|1679|000055| 								CR|||VI|2610 2018|145255| COMPROBANTE DE VENTA CON PIN TARJETA DE CREDITO 								Pruebas UX100 Desa Huerfanos 770 Piso 8 Santiago 								597033311777-U18.1A1 *** DUPLICADO *** FECHA HORA 								TERMINAL26/10/18 14:52:55 V1700005 NUMERO DE TARJETA 								B-VI************1679 TOTAL: $ 5.360NUMERO DE BOLETA: 								NUMERO DE OPERACION: 000055CODIGO DE AUTORIZACION: 389169 								GRACIAS POR SU COMPRA ACEPTO PAGAR SEGÚN CONTRATO CON EMISOR 								|00|00||<ETX><LRC> ``
### Mensaje de Cierre <a id="mensaje-de-cierre"></a>


							Esta es una transacción administrativa que se debe ejecutar diariamente o como mínimo una vez a la semana. Esta
							transacción es gatillada por la caja, y no recibe parámetros, el **POS** ejecuta la transacción de cierre
							contra la caja, enviando como parámetro el tipo de impresión (0=Parámetros de impresión, 1=voucher formateado). Como
							respuesta a la caja se enviará un aprobado o rechazado, y los datos de impresión del voucher para el caso en que fuera
							aprobado.
```text
import cl.transbank.pos.POSAutoservicio;
import cl.transbank.pos.responses.autoservicio.*;

POSAutoservicio pos = new POSAutoservicio();
CloseResponse response = pos.close();
```

```text
using Transbank.POSAutoservicio;
using Transbank.Responses.AutoservicioResponse;

Task<CloseResponse> response = POSAutoservicio.Instance.Close();
```

```text
pos.closeDay().then( (response) => {
  console.log('closeDay ejecutado. Respuesta: ', response);
}).catch( (err) => {
  console.log('Ocurrió un error inesperado', err);
});
```

```text
{
    "FunctionCode": 510,
    "ResponseCode": 0,
    "ResponseMessage": "Aprobado",
    "Success": true,
    "CommerceCode": 550062700310,
    "TerminalId": "ABC1234C",
    "Printing Field": List<string>
}
```

![Diagrama de Cierre](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/diagrama-cierre.png)
1. 
								La caja envía el requerimiento y espera como respuesta
								`<ACK>`/`<NAK>`, en caso de que llegue un
								`<NAK>`, debe reintentar el envío del
								requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta
								de la transacción.
							
2. 
								El POS envía requerimiento al Autorizador, en caso de ser aprobada, se ejecuta
								un reinicio del contador de transacciones en el autorizador y se envía respuesta
								a la caja. En caso de ser rechazada se envía respuesta a la caja indicando el
								estado del rechazo.
							
3. La caja al recibir la respuesta envía un `<ACK>` al **POS**
								si el mensaje está correcto, o un `<NAK>` para el caso en que el
								`LRC` no corresponde.
							
4. El **POS** al recibir el `<ACK>` vuelve al inicio a esperar
								un nuevo comando, para el caso que recibe un `<NAK>` vuelve a enviar la
								respuesta 2 veces más.

**Solicitud de cierre**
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
  c_1_2["*Valor ASCII*: `0500` *Valor hexadecimal*: `` 0x30 0x35 0x30 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["`` Campo impresión ``"]
  c_3_1["1"]
  c_3_2["Indica si entrega voucher formateado"]
  c_4_0["``"]
  c_4_1["1"]
  c_4_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_5_0["``"]
  c_5_1["1"]
  c_5_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0500`     										*Valor hexadecimal*: `` 0x30 0x35 0x30 0x30 `` |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Campo impresión `` | 1 | Indica si entrega voucher formateado |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Respuesta**
```text
int functionCodeResponse = response.getFunctionCode();
int responseCodeResponse = response.getResponseCode();
String responseMessageResponse = response.getResponseMessage();
Boolean successResponse = response.getSuccess();
long commerceCodeResponse = response.getCommerceCode();
String terminalIdResponse = response.getTerminalId();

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
const voucher = response.voucher;
const responseMessage = response.responseMessage;
const successful = response.successful;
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
  c_1_2["*Valor ASCII*: `0510` *Valor hexadecimal*: `` 0x30 0x35 0x31 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["`` Separador de campo ``"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_9_0["`` Campo Impresión ``"]
  c_9_1["Variable (opcional)"]
  c_9_2["Campo depende si la caja requiere voucher formateado"]
  c_10_0["``"]
  c_10_1["1"]
  c_10_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_11_0["``"]
  c_11_1["1"]
  c_11_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0510`     										*Valor hexadecimal*: `` 0x30 0x35 0x31 0x30 `` |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Campo Impresión `` | Variable (opcional) | Campo depende si la caja requiere voucher formateado |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Ejemplo**

							Requerimiento:  

							`<STX>0500|0<ETX><LRC>`

							Respuesta:  

							`<STX>0510|00|597029414300|70000537<ETX><LRC>`
### Mensaje de Carga de Llaves <a id="mensaje-de-carga-de-llaves"></a>


							Esta transacción permite al Aplicativo de caja del comercio requerir y cargar nuevas
							llaves Working Key, desde Transbank. Su uso debe ser limitado como prueba de
							comunicación IP para validar conectividad hacia el exterior.
```text
import cl.transbank.pos.POSAutoservicio;
import cl.transbank.pos.responses.common.*;

POSAutoservicio pos = new POSAutoservicio();
LoadKeysResponse response = pos.loadKeys();
```

```text
using Transbank.POSAutoservicio;
using Transbank.Responses.CommonResponses;

Task<LoadKeysResponse> response = POSAutoservicio.Instance.LoadKeys();
```

```text
pos.loadKeys().then( (response) => {
  console.log('loadKeys ejecutado. Respuesta: ', response);
}).catch( (err) => {
  console.log('Ocurrió un error inesperado', err);
});
```

```text
{
  "FunctionCode": 810,
  "ResponseCode": 0,
  "ResponseMessage": "Aprobado",
  "Success": true,
  "Commerce Code": 550062700310,
  "Terminal Id": "ABC1234C"
}
```


							![Diagrama de Carga de Llaves](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/diagrama-carga-llaves.png)
1. 
								La caja envía el requerimiento y espera como respuesta
								`<ACK>`/`<NAK>`, en caso de que llegue un
								`<NAK>`, debe reintentar el envío del
								requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta
								de la transacción.
							
2. 
								El **POS** envía requerimiento al Autorizador. En caso de ser aprobada
								se guarda nueva llave y se envía respuesta a la caja. En caso de ser rechazada se envía
								respuesta a la caja indicando el estado de rechazo.
							
3. 
								La caja al recibir la respuesta envía un `<ACK>` al **POS**
								si el mensaje está correcto, o un `<NAK>` para el caso en que el
								`<LRC>` no corresponda.
							
4. 
								El **POS** al recibir el `<ACK>` desde la caja vuelve al inicio
								a esperar un nuevo comando, para el caso que recibe un `<NAK>`
								vuelve a enviar la respuesta 2 veces más.
							

**Solicitud de Carga de Llaves**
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
  c_1_2["*Valor ASCII*: `0800` *Valor hexadecimal*: `` 0x30 0x38 0x30 0x30 ``"]
  c_2_0["``"]
  c_2_1["1"]
  c_2_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_3_0["``"]
  c_3_1["1"]
  c_3_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0800`     										*Valor hexadecimal*: `` 0x30 0x38 0x30 0x30 `` |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Respuesta**
```text
int functionCodeResponse = response.getFunctionCode();
int responseCodeResponse = response.getResponseCode();
String responseMessageResponse = response.getResponseMessage();
Boolean successResponse = response.getSuccess();
long commerceCodeResponse = response.getCommerceCode();
String terminalIdResponse = response.getTerminalId();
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
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const commerceCode = response.commerceCode;
const terminalId = response.terminalId;
const responseMessage = response.responseMessage;
const successful = response.successful;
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
  c_1_2["*Valor ASCII*: `0810` *Valor hexadecimal*: `` 0x30 0x38 0x31 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_5_0["`` Código de comercio ``"]
  c_5_1["12"]
  c_5_2["Valor Numérico"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_7_0["`` Terminal ID ``"]
  c_7_1["8"]
  c_7_2["Valor Alfanumérico"]
  c_8_0["``"]
  c_8_1["1"]
  c_8_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_9_0["``"]
  c_9_1["1"]
  c_9_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0810`     										*Valor hexadecimal*: `` 0x30 0x38 0x31 0x30 `` |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Código de comercio `` | 12 | Valor Numérico |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Terminal ID `` | 8 | Valor Alfanumérico |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Ejemplo**

							Requerimiento:  

							`<STX>0800<ETX><LRC>`

							Respuesta:  

							`<STX>0810|00|597029414300|70000537<ETX><LRC>`
### Mensaje de Poll <a id="mensaje-de-poll"></a>


							Este mensaje es enviado por la caja para saber si el **POS** está conectado.
```text
import cl.transbank.pos.POSAutoservicio;

POSAutoservicio pos = new POSAutoservicio();
boolean pollResult = pos.poll();
```

```text
using Transbank.POSAutoservicio;

Task<bool> connected = POSAutoservicio.Instance.Poll();
```

```text
pos.poll().then( (res) => {
  console.log('Resultado ejecución: ', res);
}).catch( (err) => {
  console.log('Ocurrió un error inesperado', err);
});
```

```text
True
```


							![Diagrama Poll](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/diagrama-poll.png)
1. 
								La caja envía el requerimiento y espera como respuesta `<ACK>`.
								Si recibe un `<ACK>` indica que el **POS** está funcionando
								y listo para recibir un comando.
							
2. 
								En caso de no recibir el `<ACK>`, indica existe algún tipo de problema
								con la comunicación entre la caja y el **POS**, y debe reintentar enviando
								el comando de POLLING al menos 3 veces.
							

**Solicitud de poll**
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
  c_1_2["*Valor ASCII*: `0100` *Valor hexadecimal*: `` 0x30 0x31 0x30 0x30 ``"]
  c_2_0["``"]
  c_2_1["1"]
  c_2_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_3_0["``"]
  c_3_1["1"]
  c_3_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0100`     										*Valor hexadecimal*: `` 0x30 0x31 0x30 0x30 `` |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Respuesta**
```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Comando recibido OK *Valor hexadecimal*: `0x06`"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<ACK>` | 1 | Comando recibido OK    										*Valor hexadecimal*: `0x06` |


**Ejemplo**

							Requerimiento:  

							`<STX>0100<ETX><LRC>`

							Respuesta:  

							`<ACK>`
### Mensaje de Inicialización <a id="mensaje-de-inicializacion"></a>


							Esta es una transacción administrativa que se utiliza para cargar los parámetros y aplicativo en el terminal de
							autoservicio de Transbank. Es usada por los técnicos al realizar la instalación de los equipos en el comercio. Previo a
							la ejecución de esta transacción, es necesario realizar una transacción de cierre. Debido a que la transacción de
							Inicialización tiene un tiempo superior a una venta normal y el tiempo en que el POS queda fuera de comunicación con la
							caja es variable, se dividió en 2 comandos:
- Transacción de Inicialización: Indica la acción.
- Respuesta de Inicialización: Utilizado para conocer el resultado de la acción.


							Posterior a la ejecución del comando de Inicialización, el módulo de auto atención del comercio, enviará un comando
							“Polling” para saber si el **POS** está activo o no. Una vez que se encuentre activo (enviando como
							respuesta un `<ACK>`) el módulo de auto atención enviará el comando: respuesta de Inicialización
							donde se responderá si la acción fue exitosa o no. En caso de que la inicialización no fuera exitosa el
							**POS** podrá seguir realizando ventas sin los parámetros actualizados.
1. 
								La caja envía el requerimiento y espera como respuesta
								`<ACK>`/`<NAK>`, en caso de que llegue un
								`<NAK>`, debe reintentar el envío del
								requerimiento 2 veces. Si recibe un `<ACK>` debe esperar la respuesta
								de la transacción.
							
2. 
								El **POS** envía requerimiento al Autorizador. En caso de ser aprobada
								se guarda nueva llave y se envía respuesta a la caja. En caso de ser rechazada se envía
								respuesta a la caja indicando el estado de rechazo.
							
3. 
								La caja al recibir la respuesta envía un `<ACK>` al **POS**
								si el mensaje está correcto, o un `<NAK>` para el caso en que el
								`<LRC>` no corresponda.
							
4. 
								El **POS** al recibir el `<ACK>` desde la caja vuelve al inicio
								a esperar un nuevo comando, para el caso que recibe un `<NAK>`
								vuelve a enviar la respuesta 2 veces más.
							

```text
Transacción de inicialización

import cl.transbank.pos.POSAutoservicio;

POSAutoservicio pos = new POSAutoservicio();
boolean pollResult = pos.initialization();
```

```text
Transacción de inicialización

using Transbank.POSAutoservicio;

Task<bool> initialized = POSAutoservicio.Instance.Initialization();
```

```text
Transacción de inicialización

pos.initialization().then( (res) => {
  console.log('Resultado ejecución: ', res);
}).catch( (err) => {
  console.log('Ocurrió un error inesperado', err);
});
```

**Solicitud de inicialización**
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
  c_1_2["*Valor ASCII*: `0070` *Valor hexadecimal*: `` 0x30 0x30 0x37 0x30 ``"]
  c_2_0["``"]
  c_2_1["1"]
  c_2_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_3_0["``"]
  c_3_1["1"]
  c_3_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0070`     										*Valor hexadecimal*: `` 0x30 0x30 0x37 0x30 `` |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Respuesta**
```text
int functionCodeResponse = response.getFunctionCode();
int responseCodeResponse = response.getResponseCode();
String responseMessageResponse = response.getResponseMessage();
Boolean successResponse = response.getSuccess();
Date realDateResponse = response.getRealDate();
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
DateTime? realDate = response.RealDate;
```

```text
const functionCode = response.functionCode;
const responseCode = response.responseCode;
const transactionDate = response.transactionDate;
const transactionTime = response.transactionTime;
const responseMessage = response.responseMessage;
const successful = response.successful;
```

```mermaid
block-beta
columns 3
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Comando recibido OK *Valor hexadecimal*: `0x06`"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<ACK>` | 1 | Comando recibido OK    										*Valor hexadecimal*: `0x06` |


**Ejemplo**

							Requerimiento:  

							`<STX>0070<ETX><LRC>`

							Respuesta:  

							`<ACK>`
```text
Transacción de respuesta inicialización

import cl.transbank.pos.POSAutoservicio;
import cl.transbank.pos.responses.autoservicio.*;

POSAutoservicio pos = new POSAutoservicio();
InitializationResponse response = pos.initializationResponse();
```

```text
Transacción de respuesta inicialización

using Transbank.POSAutoservicio;
using Transbank.Responses.AutoservicioResponse;

Task<InitializationResponse> response =
POSAutoservicio.Instance.InitializationResponse();
```

```text
Transacción de respuesta inicialización

POS.initializationResponse().then( (res) => {
  console.log('Resultado ejecución: ', res);
}).catch( (err) => {
  console.log('Ocurrió un error inesperado', err);
});
```

```text
{
  "FunctionCode": 1080,
  "ResponseCode": 0,
  "ResponseMessage": "Aprobado",
  "Success": true,
  "Real Date": "28/10/2019 22:35:12"
}
```

**Solicitud de respuesta de inicialización**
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
  c_1_2["*Valor ASCII*: `0080` *Valor hexadecimal*: `` 0x30 0x30 0x38 0x30 ``"]
  c_2_0["``"]
  c_2_1["1"]
  c_2_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_3_0["``"]
  c_3_1["1"]
  c_3_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | Comentario |
|---|---|---|
| `<STX>` | 1 | Indica el inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `0080`     										*Valor hexadecimal*: `` 0x30 0x30 0x38 0x30 `` |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Respuesta**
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
  c_1_2["*Valor ASCII*: `1080` *Valor hexadecimal*: `` 0x31 0x30 0x38 0x30 ``"]
  c_2_0["`` Separador de campo ``"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_3_0["`` Código Respuesta ``"]
  c_3_1["2"]
  c_3_2["Valor Numérico"]
  c_4_0["`` Separador de campo ``"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_5_0["`` Fecha transacción ``"]
  c_5_1["8"]
  c_5_2["Formato: `DDMMAAAA`"]
  c_6_0["`` Separador de campo ``"]
  c_6_1["1"]
  c_6_2["*valor ASCII*: `\|` *valor hexadecimal*: `0x7c`"]
  c_7_0["`` Hora transacción ``"]
  c_7_1["6"]
  c_7_2["Formato: `HHMMSS`"]
  c_8_0["``"]
  c_8_1["1"]
  c_8_2["Indica el fin de texto o comando *Valor hexadecimal*: `0x03`"]
  c_9_0["``"]
  c_9_1["1"]
  c_9_2["Resultado del cálculo del `LRC` del mensaje"]
```

| DATO | LARGO | COMENTARIO |
|---|---|---|
| `<STX>` | 1 | Indica inicio de texto o comando     										*Valor hexadecimal*: `0x02` |
| `Comando` | 4 | *Valor ASCII*: `1080`     										*Valor hexadecimal*: `` 0x31 0x30 0x38 0x30 `` |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Código Respuesta `` | 2 | Valor Numérico |
| `` Separador de campo `` | 1 | *Valor ASCII*: `\ | `     										*Valor hexadecimal*: `0x7c` |
| `` Fecha transacción `` | 8 | Formato: `DDMMAAAA` |
| `` Separador de campo `` | 1 | *valor ASCII*: `\ | `     										*valor hexadecimal*: `0x7c` |
| `` Hora transacción `` | 6 | Formato: `HHMMSS` |
| `<ETX>` | 1 | Indica el fin de texto o comando     										*Valor hexadecimal*: `0x03` |
| `<LRC>` | 1 | Resultado del cálculo del `LRC` del mensaje |


**Ejemplo**

							Requerimiento:  

							`<STX>0080<ETX><LRC>`

							Respuesta:  

							`<STX>1080|90|27022016|120628<ETX><LRC>`
## Vouchers <a id="vouchers"></a>


							Los voucher serán generados por el POS para los casos en que la caja lo indique en el comando de venta, así como también
							para los duplicados, anulaciones y cierres. Cada línea contendrá 40 caracteres, los que se concatenan en un solo buffer
							que será enviado en campo de impresión en la respuesta a transacciones de venta y cierre. La caja al recibir este buffer
							debe considerar que cada 40 caracteres conforman una línea de impresión. Con relación al largo del Voucher, este
							dependerá del tipo de transacción a imprimir.
**Ejemplos**
```mermaid
block-beta
columns 2
  h_0["<b>Transacción Venta en Promoción</b>"]
  h_1["<b>Reporte de Cierre del Terminal</b>"]
  c_0_0["!Diagrama de Comunicación"]
  c_0_1["!Diagrama de Comunicación"]
  c_1_0["Caracteres máximos permitidos Ancho: 40 Largo: 29"]
  c_1_1["Caracteres máximos permitidos Ancho: 40 Largo: 18"]
```

| Transacción Venta en Promoción | Reporte de Cierre del Terminal |
|---|---|
| ![Diagrama de Comunicación](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/voucher-left.png) | ![Diagrama de Comunicación](https://www.transbankdevelopers.cl/public/slate-library/images/referencia/posautoservicio/voucher-right.png) |
| Caracteres máximos permitidos    										Ancho: 40    										Largo: 29 | Caracteres máximos permitidos    										Ancho: 40    										Largo: 18 |


## Tabla de Respuestas <a id="tabla-de-respuestas"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Respuesta</b>"]
  h_1["<b>Código</b>"]
  c_0_0["Aprobado"]
  c_0_1["00"]
  c_1_0["Rechazado"]
  c_1_1["01"]
  c_2_0["Autorizador no Responde"]
  c_2_1["02"]
  c_3_0["Conexión Fallo"]
  c_3_1["03"]
  c_4_0["Transacción ya fue anulada"]
  c_4_1["04"]
  c_5_0["No existe transacción para anular"]
  c_5_1["05"]
  c_6_0["Tarjeta no soportada"]
  c_6_1["06"]
  c_7_0["Transacción cancelada"]
  c_7_1["07"]
  c_8_0["No puede Anular Transacción Débito"]
  c_8_1["08"]
  c_9_0["Error Lectura Tarjeta"]
  c_9_1["09"]
  c_10_0["Monto menor al mínimo permitido"]
  c_10_1["10"]
  c_11_0["No existe venta"]
  c_11_1["11"]
  c_12_0["Transacción No Soportada"]
  c_12_1["12"]
  c_13_0["Debe ejecutar cierre"]
  c_13_1["13"]
  c_14_0["Error Encriptando PAN (BCYCLE)"]
  c_14_1["14"]
  c_15_0["Error Operando con Débito (BCYCLE)"]
  c_15_1["15"]
  c_16_0["Solicitando Conformar Monto"]
  c_16_1["80"]
  c_17_0["Solicitando Ingreso de Clave"]
  c_17_1["81"]
  c_18_0["Enviando transacción al Autorizador"]
  c_18_1["82"]
  c_19_0["Selección menú crédito/redcompra"]
  c_19_1["83"]
  c_20_0["Opere tarjeta"]
  c_20_1["84"]
  c_21_0["Selección de cuotas"]
  c_21_1["85"]
  c_22_0["Ingreso de cuotas"]
  c_22_1["86"]
  c_23_0["Confirmación de cuotas"]
  c_23_1["87"]
  c_24_0["Aceptar consulta cuotas"]
  c_24_1["88"]
  c_25_0["Opción mes de gracia"]
  c_25_1["89"]
  c_26_0["Inicialización Exitosa"]
  c_26_1["90"]
  c_27_0["Inicialización Fallida"]
  c_27_1["91"]
  c_28_0["Lector no Conectado"]
  c_28_1["92"]
  c_29_0["Consultando cuota al Autorizador"]
  c_29_1["93"]
```

| Respuesta | Código |
|---|---|
| Aprobado | 00 |
| Rechazado | 01 |
| Autorizador no Responde | 02 |
| Conexión Fallo | 03 |
| Transacción ya fue anulada | 04 |
| No existe transacción para anular | 05 |
| Tarjeta no soportada | 06 |
| Transacción cancelada | 07 |
| No puede Anular Transacción Débito | 08 |
| Error Lectura Tarjeta | 09 |
| Monto menor al mínimo permitido | 10 |
| No existe venta | 11 |
| Transacción No Soportada | 12 |
| Debe ejecutar cierre | 13 |
| Error Encriptando PAN (BCYCLE) | 14 |
| Error Operando con Débito (BCYCLE) | 15 |
| Solicitando Conformar Monto | 80 |
| Solicitando Ingreso de Clave | 81 |
| Enviando transacción al Autorizador | 82 |
| Selección menú crédito/redcompra | 83 |
| Opere tarjeta | 84 |
| Selección de cuotas | 85 |
| Ingreso de cuotas | 86 |
| Confirmación de cuotas | 87 |
| Aceptar consulta cuotas | 88 |
| Opción mes de gracia | 89 |
| Inicialización Exitosa | 90 |
| Inicialización Fallida | 91 |
| Lector no Conectado | 92 |
| Consultando cuota al Autorizador | 93 |



							Toda transacción cuyo código de respuesta sea distinto de '0' será considerada como un rechazo. Por secreto bancario, el
							detalle de la causa del rechazo no será entregado al comercio.