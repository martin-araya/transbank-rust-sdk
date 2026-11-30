---
title: •tbk. | DEVELOPERS - Referencia Api
source_url: https://www.transbankdevelopers.cl/referencia/host-to-host-wifi
tech: adhoc
version: adhoc
scraped_at: '2026-11-30T00:54:35.400692Z'
content_hash: cebc38cb44efb84b3f7b1435b4965352b84b68b78f77386815ae5a833b0d94bc
breadcrumbs: []
parent: null
order: 9
license: null
source_type: direct
extracted_at: '2026-11-30T00:54:35.400692+00:00'
---

# Host to Host Pinpad Wifi <a id="host-to-host-pinpad-wifi"></a>

### Protocolo de mensajería <a id="protocolo-de-mensajeria"></a>

**Seguridad TLS 1.2**
SSL (Secure Sockets Layer) o Capa de Conexiones Seguras. Es un protocolo que hace uso de certificados
digitales para establecer comunicaciones seguras a través de red. Desde el 2015 ha sido sustituido por
TLS (Transport Layer Security) el cual está basado en SSL y son totalmente compatibles.
**Seguridad en la Red WI-FI del Comercio**
En el caso de que la red del Comercio requiera usar conexiones por WI-FI se exige que la red sea una red
cifrada \*WPA2-PSK (AES).
**Recomendaciones de seguridad para una red WI-FI:**
Cambiar regularmente la contraseña de red WI-FI
1. Al cambiar regularmente la contraseña de red WI-FI evita que terceras personas puedan hacer uso de la red del comercio.
2. Configurar la red WI-FI como “No visible”
Al ocultar la red WI-FI se evita que personas externas al comercio puedan encontrar e
intentar acceder a la red del comercio.
Ahora cada vez que se intente conectar un nuevo dispositivo, será necesario colocar
primero la \*SSID, para posteriormente ingresar la contraseña
3. Registrar y restringir las conexiones por MAC
Al tener habilitadas las conexiones por MAC, se especifica que equipos pueden hacer
uso de la red WI-FI, evitando que cualquier otro equipo haga uso de la red del comercio.
4. Restringir el acceso a la “Configuración del Router” desde WI-FI
Al restringir el acceso a la configuración del Router desde conexiones WI-FI se evita que
desde dispositivos WIFI se pueda acceder a esta configuración y se modifiquen sus
parámetros.
5. Monitorear regularmente las conexiones WI-FI
Los Router actuales permiten conocer los dispositivos que están conectados a la red WIFI. Es recomendable monitorear para poder evitar algún dispositivo que esté conectado
sin autorización. 

\*WPA2-PSK (AES): Sistema de protección para redes inalámbricas WI-FI. Es el último estándar de encriptación WI-FI y AES es el
más reciente algoritmo de cifrado.
\*SSID: Difusión de un SSID de red. Un SSID es el nombre público de una red de área local inalámbrica (WLAN) que sirve para
diferenciarla de otras redes inalámbricas en la zona. SSID es el nombre de la red que se especifica al configurar la red WI-Fi.
### Archivo de implementación TLS <a id="archivo-de-implementacion-tls"></a>

La implementación de TLS realizada es la de autenticación mutua two-way, es decir el PinPad valida a la
caja y a la inversa.
Para implementar TLS entre el Pinpad vx680 y la caja del comercio se requieren de los siguientes
archivos:
**Certificados TLS del Pinpad:**
1. Certificado cliente: "client.PEM": Certificado con el que se presenta al Servidor.
2. Llave de validación del certificado de cliente: "client.key": Necesario para validar que el certificado cargado es el que corresponde.
3. Certificado para validar el servidor: "CA.PEM": Para validar el certificado del Servidor.

**Certificados TLS del Servidor (Caja del Comercio):**
1. Certificado servidor: "server.PEM": Certificado con el que se presenta al cliente.
2. Llave de validación del certificado de servidor: "server.key": Llave privada usada para firmar.
3. Certificado para validar el cliente: "CAClient.PEM": Para validar el certificado del cliente.

### Implementación TLS <a id="implementacion-tls"></a>

Se debe cifrar el canal de comunicación con la versión más reciente del protocolo de comunicación TLS.
Se debe usar la autenticación doble (Two-way TLS) para darle mayor seguridad a proceso.
![Implementación TLS](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/implementacion-tls.png)
El cliente tiene la CA del certificado del servidor en su almacén de confianza.
Durante el protocolo de enlace TLS, el cliente compara la CA certificado en su almacén de confianza con el envío del certificado desde el servidor para verificar la identidad del servidor.
El servidor tiene la CA del certificado del cliente en su almacén de confianza.
Durante el protocolo de enlace TLS, el servidor compara la CA en su almacén de confianza con el envío del certificado del cliente para verificar la identidad del cliente.
Dependiendo del lenguaje o plataforma, se debe especificar la ubicación de los “Almacenes de Certificados” (KeyStore y TrustStore).
Dependiendo del lenguaje o plataforma se crea un KeyStore para el certificado y la llave privada del Servidor y un TrustStore para el “Certificado CA” del Pinpad.
```text
//Especificamos el KeyStore que contiene el certificado del Servidor y la llave privada
KeyStore keyStore = KeyStore.getInstance("JKS");
keyStore.load(new FileInputStream("server/serverKeyStore.jks"),"servpass".toCharArray());

KeyManagerFactory kmf = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm());
kmf.init(keyStore, "servpass".toCharArray());

//Especificamos el TrustStore que contiene el Certificado CA del cliente
KeyStore trustedStore = KeyStore.getInstance("JKS");
trustedStore.load(new FileInputStream("server/serverTrustedCerts.jks"),"servpass".toCharArray());

TrustManagerFactory tmf = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm());
tmf.init(trustedStore);

//Creamos la instancia TLS
SSLContext sc = SSLContext.getInstance("TLSv1.2");
TrustManager[] trustManagers = tmf.getTrustManagers();
KeyManager[] keyManagers = kmf.getKeyManagers();
sc.init(keyManagers, trustManagers, null);

//se crea el socket que se usara para la comunicación
SSLServerSocketFactory ssf = sc.getServerSocketFactory();
serverSocket = (SSLServerSocket) ssf.createServerSocket(port);

try {
   //Esperamos que el PINPAD se conecte
   Socket aClient = serverSocket.accept();
   System.out.println("client accepted");
   aClient.setSoLinger(true, 1000);
   aClient.setSoTimeout(10 * 1000);

   //Leemos lo enviado desde el PINPAD
   BufferedReader input = new BufferedReader(new InputStreamReader(aClient.getInputStream()));
   String recibido = input.readLine();
   System.out.println("Recibido " + recibido);

   //Enviamos ACK al Pinpad
   PrintWriter output = new PrintWriter(aClient.getOutputStream());
   output.println("0004ACK ");
   output.flush();

   //Enviamos Comando al Pinpad
   output.println("0025CONN|00|01|Texto línea 1|");
   output.flush();

} catch (Exception e) {
   e.printStackTrace();
}
```

### Protocolo de comunicación TCP/IP <a id="protocolo-de-comunicacion-tcp-ip"></a>

Este protocolo permite la comunicación entre un ECR (Electronic Cash Register) y un
PINPAD a través de una red que soporte el protocolo TCP/IP. Es importante tener en
consideración el control de errores sobre las funciones de TCP/IP para asegurar que cada
uno de los mensajes llegue al destinatario y hacer gestión sobre los reintentos cuando sea
necesario. El siguiente diagrama ejemplifica la construcción de los comandos en el protocolo
TCP/IP.
![Protocolo TCP/IP](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/protocolo-tcp.png)
Donde:
- LARGO\_DATA: 4 bytes indicando el largo del mensaje, sin incluir estos 4 bytes.
- DATA: Es el mensaje que se quiere enviar.

**Diagrama genérico de secuencia de comandos**
El diagrama que se describe corresponde a la generalización del comportamiento de cada
uno de los comandos.
![Protocolo TCP/IP Caja a Pinpad](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/flujo-secuencia-wifi.png)
![Protocolo TCP/IP PinPad a Caja](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/flujo-secuencia-wifi-pinpad-caja.png)
**Flujo de venta detallado**
![Secuencia detallada venta](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/secuencia-detallada-venta-wifi.png)
**Diagrama**
![Diagrama detallada venta](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/diagrama-flujo-detallado-venta.png)
### Ejemplo de venta: <a id="ejemplo-de-venta"></a>

```text
0100|00|N|N|N|12100|CL|CR||0|0|
0110|00|2017111611350940|01|||||5197||MASTERCARD|MC|N| 4
0200|12100|0||0|0|2017111611350940|00|597044440001|S4HOST2HOST3DES1||||17111611361100
000000000754||0123456789ABCDEF|||||5197| v
0210|00|2017111611350940|0737|9.12S4HOST2HOST3DES1
171116113517FO00050000B000000000000012100P1Q0123456789ABCDEFa000000000000000000000000
00NU1711161136110000000000075400000000000000000CL0000000d597044440001e00h0010050081G3
F3308F4S0t74 0000000000000000326-478-322 15.30C
6-E051-I152-O0180152171116B8738FEAC1697887380000669B8C9262000000800000152000000012100
0000000000000014A78003040000716800000000000000FF-P0100224403020002
E0F8C826478322RA00000000410109-A1EL20212223242526272829VI0 6MC0 67DC0
6AX012345OTTP06TR01TE0 TM0 TC12TD12TJ12TH12T812T90
-B41205240-C2100-P000000000000-I0-J0-K000W0161111005CR 0000-
4F552D8E65F6056E543A481CDD07D2525E2D7347C32D2CA5756F176482684949FD0443BCB1235018CC0CD
DC7C0EA41BF| (
0500|2017111611350940|513|9.12S4HOST2HOST3DES1
171116113521FO00000005B000000000000012100D4EF600979
BGA1B5296BH0D9C83C5A59B574F7AF35145C606D5D4ID5879B9816C5A304236AB90B081A60A0P1Q012345
6789ABCDEFS0
T0000000000W0161111005CRCMC0000a00000000000003000000000000NU1711161136110000000000075
400000000000000000CL0000000d597044440001e00g
APROBADOh0010050081ptS4HOST2HOST3DES16-E051-I1529-A1EL20212223242526272829VI0 6MC0
67DC0 6AX012345OTTP06TR01TE0 TM0 TC12TD12TJ12TH12T812T90
-B11205243-C0000-P100000800000|
0510|00|2017111611350940|597044440001|S4HOST2HOST3DES1|0 |0000|600979
B|12100||00||5197|001005008|CREDITO||************5197|MC|171116|113521||||||||1|1|1|1
|0|05|CR|0|0|0000|SIN CUOTAS|||||||0000|||0000|||0000|||005|
APROBADO|N||0|1||001005008|Y|||
```

**NOTA:** Si por algún motivo el pinpad responde un comando en un formato que no
corresponde (tipo de dato erróneo, largo incorrecto, separador incorrecto o faltante,
etcétera) la caja debe solicitar reversa según el “flujo de ejecución de reversa a
solicitud de la caja” detallado a continuación. Posteriormente se debe iniciar un
nuevo flujo de venta.
### Flujo ejecución de reversa a solicitud de la caja <a id="flujo-ejecucion-de-reversa-a-solicitud-de-la-caja"></a>

La caja no tuvo respuesta de algún comando o no tuvo respuesta de un mensaje SPDH en
vuelo, por lo tanto no pudo terminar una venta que inicio, luego no sabe si está aprobada o
rechazada, en este caso debe solicitar una reversa al pinpad.
![Flujo reversa](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/reversa-caja.png)
**Ejemplo de reversa:**
```text
0400|2019062813081650|
0410|00|2019062813081650|0643|9.07S4CAJAHOST000010
190628130853FT00000000B000000000000650000P1Q0123456789ABCDEFa000000150000000000000000
00NU2019062813091100100100000100000000000000000CL0000000d597044440001e00h0010030051G3
F27A500S0t74 0000000000000000326-018-973 18.21P
6-E071-I152-O0180152190628236E485C1DC23FC81980067116EE3A5C000000800000152000000650000
0000000000000110A04001220000000000000000000000FF-P0101221F03020002
00080826018973A00000000410109-A1EL20252627 VI123456MC123456DC
AX123456OTTP06TR1 TE0 TM0 TC12TD12TJ12TH12T812T90
-B41205240-C2100-P000000000000-I0-J1-K000-M1W0161111005CR 0000|
0500|2019062813081650|643|9.07S4CAJAHOST000010
190628130853FT00000000B000000000000650000P1Q0123456789ABCDEFa000000150000000000000000
00NU2019062813091100100100000100000000000000000CL0000000d597044440001e00h0010030051G3
F27A500S0t74 0000000000000000326-018-973 18.21P
6-E071-I152-O0180152190628236E485C1DC23FC81980067116EE3A5C000000800000152000000650000
0000000000000110A04001220000000000000000000000FF-P0101221F03020002
00080826018973A00000000410109-A1EL20252627 AX123456OTTP06TR1 TE0 TM0 TC12TD12TJ12TH12T812T90
-B41205240-C2100-P000000000000-I0-J1-K000-M1W0161111005CR 0000|
0510|00|2019062813081650|597044440001|S4CAJAHOST000010|||265404
B|650000||00||0003|001003005|CREDITO||************0003|
|190628|130853||||||||1|1|1|1|0|05|CR|0|0|0000|SIN
CUOTAS|||||||0000|||0000|||0000|||000|REVERSA APLICADA|N||0|1||001003005|Y|||
```

**Diagrama Inicialización y conexión al PINPAD**
![Diagrama inicialización y conexión](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/diagrama-inicializacion-y-conexion.png)
**Flujo de ejecución de comandos al PINPAD**
![Flujo de ejecución de comandos](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/flujo-comandos-pinpad-wifi.png)
**Manejo de contexto**
![Flujo de ejecución de comandos](https://www.transbankdevelopers.cl/public/slate-library/images/documentacion/host2host/manejo-de-contexto.png)
## Descripción de comandos <a id="descripcion-de-comandos"></a>

### 0100 - Comando Lectura de tarjeta <a id="0100---comando-lectura-de-tarjeta"></a>

Igual al Retail estándar vx805
### 0200 - Comando Requerimiento de venta/anulación <a id="0200---comando-requerimiento-de-venta-anulacion"></a>

Igual al Retail estándar vx805
### 0400 - Comando Requerimiento de reversa <a id="0400---comando-requerimiento-de-reversa"></a>

Igual al Retail estándar vx805
### 0500 - Comando Requerimiento de validación/actualización <a id="0500---comando-requerimiento-de-validacion-actualizacion"></a>

Igual al Retail estándar vx805
### 0520 - Comando Requerimiento de validación respuesta de transacción <a id="0520---comando-requerimiento-de-validacion-respuesta-de-transaccion"></a>

Este comando es un homologo al 500, donde caja entrega el mensaje spdh al pinpad, pero
el pinpad cuando la transacción está aprobada oculta el mensaje en pantalla, si la
transacción es rechazada se comporta igual al comando 510.
Al finalizar la transacción caja debe enviar comando 1100 al pinpad con el mensaje que se
requiere desplegar en pantalla (Aprobado).
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 0520"]
  c_1_3["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Indicador de contexto"]
  c_3_1["16"]
  c_3_2["Valor alfanumérico Formato aaaammddhhmmssmm"]
  c_3_3["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Largo mensaje"]
  c_5_1["4"]
  c_5_2["Valor Numérico"]
  c_5_3["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_7_0["Mensaje SPDH"]
  c_7_1["2048"]
  c_7_2["Valor alfanumérico (máximo)"]
  c_7_3["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes |  |
| Comando | 4 | Valor 0520 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Indicador de contexto | 16 | Valor alfanumérico Formato aaaammddhhmmssmm |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Largo mensaje | 4 | Valor Numérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Mensaje SPDH | 2048 | Valor alfanumérico (máximo) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


Nota: No despliega glosa en pantalla del PINPAD ni actualiza parámetros
**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 0530"]
  c_1_3["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Respuesta"]
  c_3_1["2"]
  c_3_2["Valor numérico De acuerdo a Tabla de códigos de respuesta decomandos"]
  c_3_3["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Indicador de contexto"]
  c_5_1["16"]
  c_5_2["Valor alfanumérico Formato aaaammddhhmmssmm"]
  c_5_3["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_7_0["Código de comercio"]
  c_7_1["12"]
  c_7_2["Valor alfanumérico"]
  c_7_3["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
  c_9_0["Terminal ID"]
  c_9_1["16"]
  c_9_2["Valor Alfanumérico Campo “t” mensaje SPDH"]
  c_9_3["-"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_10_3["-"]
  c_11_0["Número Ticket/Boleta"]
  c_11_1["20"]
  c_11_2["Valor alfanumérico Campo “S” mensaje SPDH"]
  c_11_3["-"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_12_3["-"]
  c_13_0["Empleado"]
  c_13_1["4"]
  c_13_2["Valor alfanumérico Campo “T” mensaje SPDH"]
  c_13_3["-"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_14_3["-"]
  c_15_0["Código Autorización"]
  c_15_1["8"]
  c_15_2["Valor Alfanumérico (máximo) Campo “F” mensaje SPDH"]
  c_15_3["-"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_16_3["-"]
  c_17_0["Monto"]
  c_17_1["18"]
  c_17_2["Valor numérico (máximo) Campo “B” mensaje SPDH"]
  c_17_3["-"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_18_3["-"]
  c_19_0["Monto vuelto"]
  c_19_1["18"]
  c_19_2["Valor numérico (máximo)"]
  c_19_3["-"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_20_3["-"]
  c_21_0["Numero de Cuotas"]
  c_21_1["2"]
  c_21_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_21_3["-"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_22_3["-"]
  c_23_0["Monto Cuota"]
  c_23_1["14"]
  c_23_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_23_3["-"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_24_3["-"]
  c_25_0["Últimos 4 Dígitos Tarjeta"]
  c_25_1["4"]
  c_25_2["Valor Numérico"]
  c_25_3["-"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_26_3["-"]
  c_27_0["Número Operación"]
  c_27_1["6"]
  c_27_2["Correlativo de transacción del terminal (máximo)"]
  c_27_3["-"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_28_3["-"]
  c_29_0["Glosa Tipo de Tarjeta"]
  c_29_1["7"]
  c_29_2["Valor alfanumérico (máximo) Valor de glosa en Tabla tipo de tarjeta de acuerdo “Tipo de tarjeta” del campo “W” mensaj..."]
  c_29_3["-"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_30_3["-"]
  c_31_0["Fecha Contable"]
  c_31_1["6"]
  c_31_2["Valor alfanumérico Se utiliza sólo si es transacción de Debito Del campo “a” mensaje SPDH"]
  c_31_3["-"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_32_3["-"]
  c_33_0["Número de Cuenta"]
  c_33_1["19"]
  c_33_2["Valor alfanumérico Número de tarjeta enmascarado para incluir en el voucher Campo “E” mensaje SPDH"]
  c_33_3["-"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_34_3["-"]
  c_35_0["Abreviación de la tarjeta"]
  c_35_1["2"]
  c_35_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_35_3["-"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_36_3["-"]
  c_37_0["Fecha Transacción"]
  c_37_1["6"]
  c_37_2["Formato AAMMDD Del encabezado mensaje SPDH"]
  c_37_3["-"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_38_3["-"]
  c_39_0["Hora Transacción"]
  c_39_1["6"]
  c_39_2["Formato HHMMSS Del encabezado mensaje SPDH"]
  c_39_3["-"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_40_3["-"]
  c_41_0["Campo Impresión"]
  c_41_1["8192"]
  c_41_2["Campo depende si la caja requiere voucher formateado (máximo)"]
  c_41_3["-"]
  c_42_0["`Separador`"]
  c_42_1["1"]
  c_42_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_42_3["-"]
  c_43_0["Transacción premiada"]
  c_43_1["1"]
  c_43_2["Valor numérico Posición 1, campo “f” mensaje SPDH (1: Entrega Pto. de Venta) (2: Entrega Diferida)"]
  c_43_3["(3: Devolución al Tarjeta Habiente)"]
  c_44_0["`Separador`"]
  c_44_1["1"]
  c_44_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_44_3["-"]
  c_45_0["Tipo promoción"]
  c_45_1["1"]
  c_45_2["Valor numérico Posición 2, campo “f” mensaje SPDH"]
  c_45_3["-"]
  c_46_0["`Separador`"]
  c_46_1["1"]
  c_46_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_46_3["-"]
  c_47_0["Código promoción"]
  c_47_1["8"]
  c_47_2["Valor alfanumérico Posición 3-10, campo “f” mensaje SPDH"]
  c_47_3["-"]
  c_48_0["`Separador`"]
  c_48_1["1"]
  c_48_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_48_3["-"]
  c_49_0["Nombre promoción"]
  c_49_1["21"]
  c_49_2["Valor alfanumérico Posición 11-31, campo “f” mensaje SPDH"]
  c_49_3["-"]
  c_50_0["`Separador`"]
  c_50_1["1"]
  c_50_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_50_3["-"]
  c_51_0["Glosa vale premio"]
  c_51_1["62"]
  c_51_2["Valor alfanumérico Posición 32-93, campo “f” mensaje SPDH"]
  c_51_3["-"]
  c_52_0["`Separador`"]
  c_52_1["1"]
  c_52_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_52_3["-"]
  c_53_0["Texto vale premio"]
  c_53_1["27"]
  c_53_2["Valor alfanumérico Posición 94-120, campo “f” mensaje SPDH"]
  c_53_3["-"]
  c_54_0["`Separador`"]
  c_54_1["1"]
  c_54_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_54_3["-"]
  c_55_0["Flag permite cuotas"]
  c_55_1["1"]
  c_55_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_55_3["0"]
  c_56_0["`Separador`"]
  c_56_1["1"]
  c_56_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_56_3["-"]
  c_57_0["Flag de gracia"]
  c_57_1["1"]
  c_57_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_57_3["0"]
  c_58_0["`Separador`"]
  c_58_1["1"]
  c_58_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_58_3["-"]
  c_59_0["Flag C2C"]
  c_59_1["1"]
  c_59_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_59_3["0"]
  c_60_0["`Separador`"]
  c_60_1["1"]
  c_60_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_60_3["-"]
  c_61_0["Flag C3C"]
  c_61_1["1"]
  c_61_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_61_3["0"]
  c_62_0["`Separador`"]
  c_62_1["1"]
  c_62_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_62_3["-"]
  c_63_0["Flag NCuotas"]
  c_63_1["1"]
  c_63_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_63_3["0"]
  c_64_0["`Separador`"]
  c_64_1["1"]
  c_64_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_64_3["-"]
  c_65_0["Flag máximo de cuotas"]
  c_65_1["2"]
  c_65_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_65_3["-"]
  c_66_0["`Separador`"]
  c_66_1["1"]
  c_66_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_66_3["-"]
  c_67_0["Tipo de menú"]
  c_67_1["2"]
  c_67_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_67_3["-"]
  c_68_0["`Separador`"]
  c_68_1["1"]
  c_68_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_68_3["-"]
  c_69_0["Indicador transacción con gracia"]
  c_69_1["1"]
  c_69_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_69_3["-"]
  c_70_0["`Separador`"]
  c_70_1["1"]
  c_70_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_70_3["-"]
  c_71_0["Tipo cuotas"]
  c_71_1["1"]
  c_71_2["Valor numérico Del campo “W” mensaje SPDH (1 : Normal) (3 : C3C o C2C) (4 : Cic o N-cuotas)"]
  c_71_3["-"]
  c_72_0["`Separador`"]
  c_72_1["1"]
  c_72_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_72_3["-"]
  c_73_0["Tasa aplicada"]
  c_73_1["4"]
  c_73_2["Valor numérico Del campo “W” mensaje SPDH Solo se imprime en voucher si “Flag imprimir tasa = 1”"]
  c_73_3["-"]
  c_74_0["`Separador`"]
  c_74_1["1"]
  c_74_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_74_3["-"]
  c_75_0["Glosa tipo cuota"]
  c_75_1["30"]
  c_75_2["Valor alfanumérico Del campo “W” mensaje SPDH (Glosa a imprimir en voucher)"]
  c_75_3["-"]
  c_76_0["`Separador`"]
  c_76_1["1"]
  c_76_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_76_3["-"]
  c_77_0["Glosa tipo cuota 2"]
  c_77_1["22"]
  c_77_2["Valor alfanumérico Del campo “W” mensaje SPDH (Glosa que se despliega en PINPAD)"]
  c_77_3["-"]
  c_78_0["`Separador`"]
  c_78_1["1"]
  c_78_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_78_3["-"]
  c_79_0["Glosa promoción"]
  c_79_1["10"]
  c_79_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_79_3["-"]
  c_80_0["`Separador`"]
  c_80_1["1"]
  c_80_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_80_3["-"]
  c_81_0["Id promoción"]
  c_81_1["8"]
  c_81_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_81_3["-"]
  c_82_0["`Separador`"]
  c_82_1["1"]
  c_82_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_82_3["-"]
  c_83_0["Flag imprimir tasa"]
  c_83_1["1"]
  c_83_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_83_3["-"]
  c_84_0["`Separador`"]
  c_84_1["1"]
  c_84_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_84_3["-"]
  c_85_0["Periodo diferido"]
  c_85_1["3"]
  c_85_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_85_3["-"]
  c_86_0["`Separador`"]
  c_86_1["1"]
  c_86_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_86_3["-"]
  c_87_0["Diferido 1 periodo"]
  c_87_1["3"]
  c_87_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_87_3["-"]
  c_88_0["`Separador`"]
  c_88_1["1"]
  c_88_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_88_3["-"]
  c_89_0["Diferido 1 valor tasa"]
  c_89_1["4"]
  c_89_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_89_3["-"]
  c_90_0["`Separador`"]
  c_90_1["1"]
  c_90_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_90_3["-"]
  c_91_0["Diferido 1 valor cuota"]
  c_91_1["14"]
  c_91_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_91_3["-"]
  c_92_0["`Separador`"]
  c_92_1["1"]
  c_92_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_92_3["-"]
  c_93_0["Diferido 2 periodo"]
  c_93_1["3"]
  c_93_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_93_3["-"]
  c_94_0["`Separador`"]
  c_94_1["1"]
  c_94_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_94_3["-"]
  c_95_0["Diferido 2 valor tasa"]
  c_95_1["4"]
  c_95_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_95_3["-"]
  c_96_0["`Separador`"]
  c_96_1["1"]
  c_96_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_96_3["-"]
  c_97_0["Diferido 2 valor cuota"]
  c_97_1["14"]
  c_97_2["'Valor numérico Del campo “W” mensaje SPDH'"]
  c_97_3["-"]
  c_98_0["`Separador`"]
  c_98_1["1"]
  c_98_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_98_3["-"]
  c_99_0["Diferido 3 periodo"]
  c_99_1["3"]
  c_99_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_99_3["-"]
  c_100_0["`Separador`"]
  c_100_1["1"]
  c_100_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_100_3["-"]
  c_101_0["Diferido 3 valor tasa"]
  c_101_1["4"]
  c_101_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_101_3["-"]
  c_102_0["`Separador`"]
  c_102_1["1"]
  c_102_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_102_3["-"]
  c_103_0["Diferido 3 valor cuota"]
  c_103_1["14"]
  c_103_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_103_3["-"]
  c_104_0["`Separador`"]
  c_104_1["1"]
  c_104_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_104_3["-"]
  c_105_0["Número de secuencia transacción original"]
  c_105_1["9"]
  c_105_2["Valor alfanumérico (máximo) Campo “i”. Sólo para anulaciones"]
  c_105_3["-"]
  c_106_0["`Separador`"]
  c_106_1["1"]
  c_106_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_106_3["-"]
  c_107_0["Código respuesta Transbank"]
  c_107_1["3"]
  c_107_2["Valor Numérico"]
  c_107_3["-"]
  c_108_0["`Separador`"]
  c_108_1["1"]
  c_108_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_108_3["-"]
  c_109_0["Glosa respuesta Transbank"]
  c_109_1["48"]
  c_109_2["Valor alfanumérico (máximo) Campo “g” mensaje SPDH"]
  c_109_3["-"]
  c_110_0["`Separador`"]
  c_110_1["1"]
  c_110_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_110_3["-"]
  c_111_0["Flag transacción con PIN"]
  c_111_1["1"]
  c_111_2["Valor alfanumérico (Y: Transacción autentificada con PIN) (N: Transacción autentificada por firma)"]
  c_111_3["-"]
  c_112_0["`Separador`"]
  c_112_1["1"]
  c_112_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_112_3["-"]
  c_113_0["Nombre tarjetahabiente"]
  c_113_1["26"]
  c_113_2["Valor alfanumérico Sólo si “Flag transacción con PIN = N”"]
  c_113_3["-"]
  c_114_0["`Separador`"]
  c_114_1["1"]
  c_114_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_114_3["-"]
  c_115_0["Flag tipo voucher"]
  c_115_1["1"]
  c_115_2["Valor numérico (0: Venta con PIN, sin firma, sin glosa) (1: Venta normal, con firma, con glosa) (2: Venta con PIN, co..."]
  c_115_3["-"]
  c_116_0["`Separador`"]
  c_116_1["1"]
  c_116_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_116_3["-"]
  c_117_0["Flag modalidad cuotas"]
  c_117_1["1"]
  c_117_2["Valor alfanumérico (0: Modalidad 3.1) (1: Modalidad nuevas cuotas)"]
  c_117_3["-"]
  c_118_0["`Separador`"]
  c_118_1["1"]
  c_118_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_118_3["-"]
  c_119_0["Glosa transacción afecta a ahorro"]
  c_119_1["40"]
  c_119_2["Valor alfanumérico (máximo) (Se debe imprimir en el voucher cuando corresponda)"]
  c_119_3["-"]
  c_120_0["`Separador`"]
  c_120_1["1"]
  c_120_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_120_3["-"]
  c_121_0["Número de secuencia"]
  c_121_1["9"]
  c_121_2["Valor numérico"]
  c_121_3["-"]
  c_122_0["`Separador`"]
  c_122_1["1"]
  c_122_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_122_3["-"]
  c_123_0["Flag mensaje terminal"]
  c_123_1["1"]
  c_123_2["Valor alfanumérico (Y: El mensaje es terminal y NO se debe enviar el mensaje SPDH de respuesta) (N: Se debe enviar el..."]
  c_123_3["-"]
  c_124_0["`Separador`"]
  c_124_1["1"]
  c_124_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_124_3["-"]
  c_125_0["Largo mensaje"]
  c_125_1["4"]
  c_125_2["Valor numérico"]
  c_125_3["-"]
  c_126_0["`Separador`"]
  c_126_1["1"]
  c_126_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_126_3["-"]
  c_127_0["Mensaje SPDH Venta/Reversa"]
  c_127_1["2048"]
  c_127_2["Valor alfanumérico (máximo)"]
  c_127_3["-"]
  c_128_0["`Separador`"]
  c_128_1["1"]
  c_128_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_128_3["-"]
```

```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 0530"]
  c_1_3["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\"]
  c_2_3["` *Valor hexadecimal*: `0x7c`"]
  c_3_0["Código Respuesta"]
  c_3_1["2"]
  c_3_2["Valor numérico De acuerdo a Tabla de códigos de respuesta decomandos"]
  c_3_3["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\"]
  c_4_3["` *Valor hexadecimal*: `0x7c`"]
  c_5_0["Indicador de contexto"]
  c_5_1["16"]
  c_5_2["Valor alfanumérico Formato aaaammddhhmmssmm"]
  c_5_3["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\"]
  c_6_3["` *Valor hexadecimal*: `0x7c`"]
  c_7_0["Código de comercio"]
  c_7_1["12"]
  c_7_2["Valor alfanumérico"]
  c_7_3["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\"]
  c_8_3["` *Valor hexadecimal*: `0x7c`"]
  c_9_0["Terminal ID"]
  c_9_1["16"]
  c_9_2["Valor Alfanumérico Campo “t” mensaje SPDH"]
  c_9_3["-"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\"]
  c_10_3["` *Valor hexadecimal*: `0x7c`"]
  c_11_0["Número Ticket/Boleta"]
  c_11_1["20"]
  c_11_2["Valor alfanumérico Campo “S” mensaje SPDH"]
  c_11_3["-"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\"]
  c_12_3["` *Valor hexadecimal*: `0x7c`"]
  c_13_0["Empleado"]
  c_13_1["4"]
  c_13_2["Valor alfanumérico Campo “T” mensaje SPDH"]
  c_13_3["-"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\"]
  c_14_3["` *Valor hexadecimal*: `0x7c`"]
  c_15_0["Código Autorización"]
  c_15_1["8"]
  c_15_2["Valor Alfanumérico (máximo) Campo “F” mensaje SPDH"]
  c_15_3["-"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*Valor ASCII*: `\"]
  c_16_3["` *Valor hexadecimal*: `0x7c`"]
  c_17_0["Monto"]
  c_17_1["18"]
  c_17_2["Valor numérico (máximo) Campo “B” mensaje SPDH"]
  c_17_3["-"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*Valor ASCII*: `\"]
  c_18_3["` *Valor hexadecimal*: `0x7c`"]
  c_19_0["Monto vuelto"]
  c_19_1["18"]
  c_19_2["Valor numérico (máximo)"]
  c_19_3["-"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*Valor ASCII*: `\"]
  c_20_3["` *Valor hexadecimal*: `0x7c`"]
  c_21_0["Numero de Cuotas"]
  c_21_1["2"]
  c_21_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_21_3["-"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*Valor ASCII*: `\"]
  c_22_3["` *Valor hexadecimal*: `0x7c`"]
  c_23_0["Monto Cuota"]
  c_23_1["14"]
  c_23_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_23_3["-"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*Valor ASCII*: `\"]
  c_24_3["` *Valor hexadecimal*: `0x7c`"]
  c_25_0["Últimos 4 Dígitos Tarjeta"]
  c_25_1["4"]
  c_25_2["Valor Numérico"]
  c_25_3["-"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*Valor ASCII*: `\"]
  c_26_3["` *Valor hexadecimal*: `0x7c`"]
  c_27_0["Número Operación"]
  c_27_1["6"]
  c_27_2["Correlativo de transacción del terminal (máximo)"]
  c_27_3["-"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*Valor ASCII*: `\"]
  c_28_3["` *Valor hexadecimal*: `0x7c`"]
  c_29_0["Glosa Tipo de Tarjeta"]
  c_29_1["7"]
  c_29_2["Valor alfanumérico (máximo) Valor de glosa en Tabla tipo de tarjeta de acuerdo “Tipo de tarjeta” del campo “W” mensaj..."]
  c_29_3["-"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*Valor ASCII*: `\"]
  c_30_3["` *Valor hexadecimal*: `0x7c`"]
  c_31_0["Fecha Contable"]
  c_31_1["6"]
  c_31_2["Valor alfanumérico Se utiliza sólo si es transacción de Debito Del campo “a” mensaje SPDH"]
  c_31_3["-"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*Valor ASCII*: `\"]
  c_32_3["` *Valor hexadecimal*: `0x7c`"]
  c_33_0["Número de Cuenta"]
  c_33_1["19"]
  c_33_2["Valor alfanumérico Número de tarjeta enmascarado para incluir en el voucher Campo “E” mensaje SPDH"]
  c_33_3["-"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*Valor ASCII*: `\"]
  c_34_3["` *Valor hexadecimal*: `0x7c`"]
  c_35_0["Abreviación de la tarjeta"]
  c_35_1["2"]
  c_35_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_35_3["-"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*Valor ASCII*: `\"]
  c_36_3["` *Valor hexadecimal*: `0x7c`"]
  c_37_0["Fecha Transacción"]
  c_37_1["6"]
  c_37_2["Formato AAMMDD Del encabezado mensaje SPDH"]
  c_37_3["-"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*Valor ASCII*: `\"]
  c_38_3["` *Valor hexadecimal*: `0x7c`"]
  c_39_0["Hora Transacción"]
  c_39_1["6"]
  c_39_2["Formato HHMMSS Del encabezado mensaje SPDH"]
  c_39_3["-"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*Valor ASCII*: `\"]
  c_40_3["` *Valor hexadecimal*: `0x7c`"]
  c_41_0["Campo Impresión"]
  c_41_1["8192"]
  c_41_2["Campo depende si la caja requiere voucher formateado (máximo)"]
  c_41_3["-"]
  c_42_0["`Separador`"]
  c_42_1["1"]
  c_42_2["*Valor ASCII*: `\"]
  c_42_3["` *Valor hexadecimal*: `0x7c`"]
  c_43_0["Transacción premiada"]
  c_43_1["1"]
  c_43_2["Valor numérico Posición 1, campo “f” mensaje SPDH (1: Entrega Pto. de Venta) (2: Entrega Diferida)"]
  c_43_3["(3: Devolución al Tarjeta Habiente)"]
  c_44_0["`Separador`"]
  c_44_1["1"]
  c_44_2["*Valor ASCII*: `\"]
  c_44_3["` *Valor hexadecimal*: `0x7c`"]
  c_45_0["Tipo promoción"]
  c_45_1["1"]
  c_45_2["Valor numérico Posición 2, campo “f” mensaje SPDH"]
  c_45_3["-"]
  c_46_0["`Separador`"]
  c_46_1["1"]
  c_46_2["*Valor ASCII*: `\"]
  c_46_3["` *Valor hexadecimal*: `0x7c`"]
  c_47_0["Código promoción"]
  c_47_1["8"]
  c_47_2["Valor alfanumérico Posición 3-10, campo “f” mensaje SPDH"]
  c_47_3["-"]
  c_48_0["`Separador`"]
  c_48_1["1"]
  c_48_2["*Valor ASCII*: `\"]
  c_48_3["` *Valor hexadecimal*: `0x7c`"]
  c_49_0["Nombre promoción"]
  c_49_1["21"]
  c_49_2["Valor alfanumérico Posición 11-31, campo “f” mensaje SPDH"]
  c_49_3["-"]
  c_50_0["`Separador`"]
  c_50_1["1"]
  c_50_2["*Valor ASCII*: `\"]
  c_50_3["` *Valor hexadecimal*: `0x7c`"]
  c_51_0["Glosa vale premio"]
  c_51_1["62"]
  c_51_2["Valor alfanumérico Posición 32-93, campo “f” mensaje SPDH"]
  c_51_3["-"]
  c_52_0["`Separador`"]
  c_52_1["1"]
  c_52_2["*Valor ASCII*: `\"]
  c_52_3["` *Valor hexadecimal*: `0x7c`"]
  c_53_0["Texto vale premio"]
  c_53_1["27"]
  c_53_2["Valor alfanumérico Posición 94-120, campo “f” mensaje SPDH"]
  c_53_3["-"]
  c_54_0["`Separador`"]
  c_54_1["1"]
  c_54_2["*Valor ASCII*: `\"]
  c_54_3["` *Valor hexadecimal*: `0x7c`"]
  c_55_0["Flag permite cuotas"]
  c_55_1["1"]
  c_55_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_55_3["0"]
  c_56_0["`Separador`"]
  c_56_1["1"]
  c_56_2["*Valor ASCII*: `\"]
  c_56_3["` *Valor hexadecimal*: `0x7c`"]
  c_57_0["Flag de gracia"]
  c_57_1["1"]
  c_57_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_57_3["0"]
  c_58_0["`Separador`"]
  c_58_1["1"]
  c_58_2["*Valor ASCII*: `\"]
  c_58_3["` *Valor hexadecimal*: `0x7c`"]
  c_59_0["Flag C2C"]
  c_59_1["1"]
  c_59_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_59_3["0"]
  c_60_0["`Separador`"]
  c_60_1["1"]
  c_60_2["*Valor ASCII*: `\"]
  c_60_3["` *Valor hexadecimal*: `0x7c`"]
  c_61_0["Flag C3C"]
  c_61_1["1"]
  c_61_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_61_3["0"]
  c_62_0["`Separador`"]
  c_62_1["1"]
  c_62_2["*Valor ASCII*: `\"]
  c_62_3["` *Valor hexadecimal*: `0x7c`"]
  c_63_0["Flag NCuotas"]
  c_63_1["1"]
  c_63_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_63_3["0"]
  c_64_0["`Separador`"]
  c_64_1["1"]
  c_64_2["*Valor ASCII*: `\"]
  c_64_3["` *Valor hexadecimal*: `0x7c`"]
  c_65_0["Flag máximo de cuotas"]
  c_65_1["2"]
  c_65_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_65_3["-"]
  c_66_0["`Separador`"]
  c_66_1["1"]
  c_66_2["*Valor ASCII*: `\"]
  c_66_3["` *Valor hexadecimal*: `0x7c`"]
  c_67_0["Tipo de menú"]
  c_67_1["2"]
  c_67_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_67_3["-"]
  c_68_0["`Separador`"]
  c_68_1["1"]
  c_68_2["*Valor ASCII*: `\"]
  c_68_3["` *Valor hexadecimal*: `0x7c`"]
  c_69_0["Indicador transacción con gracia"]
  c_69_1["1"]
  c_69_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_69_3["-"]
  c_70_0["`Separador`"]
  c_70_1["1"]
  c_70_2["*Valor ASCII*: `\"]
  c_70_3["` *Valor hexadecimal*: `0x7c`"]
  c_71_0["Tipo cuotas"]
  c_71_1["1"]
  c_71_2["Valor numérico Del campo “W” mensaje SPDH (1 : Normal) (3 : C3C o C2C) (4 : Cic o N-cuotas)"]
  c_71_3["-"]
  c_72_0["`Separador`"]
  c_72_1["1"]
  c_72_2["*Valor ASCII*: `\"]
  c_72_3["` *Valor hexadecimal*: `0x7c`"]
  c_73_0["Tasa aplicada"]
  c_73_1["4"]
  c_73_2["Valor numérico Del campo “W” mensaje SPDH Solo se imprime en voucher si “Flag imprimir tasa = 1”"]
  c_73_3["-"]
  c_74_0["`Separador`"]
  c_74_1["1"]
  c_74_2["*Valor ASCII*: `\"]
  c_74_3["` *Valor hexadecimal*: `0x7c`"]
  c_75_0["Glosa tipo cuota"]
  c_75_1["30"]
  c_75_2["Valor alfanumérico Del campo “W” mensaje SPDH (Glosa a imprimir en voucher)"]
  c_75_3["-"]
  c_76_0["`Separador`"]
  c_76_1["1"]
  c_76_2["*Valor ASCII*: `\"]
  c_76_3["` *Valor hexadecimal*: `0x7c`"]
  c_77_0["Glosa tipo cuota 2"]
  c_77_1["22"]
  c_77_2["Valor alfanumérico Del campo “W” mensaje SPDH (Glosa que se despliega en PINPAD)"]
  c_77_3["-"]
  c_78_0["`Separador`"]
  c_78_1["1"]
  c_78_2["*Valor ASCII*: `\"]
  c_78_3["` *Valor hexadecimal*: `0x7c`"]
  c_79_0["Glosa promoción"]
  c_79_1["10"]
  c_79_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_79_3["-"]
  c_80_0["`Separador`"]
  c_80_1["1"]
  c_80_2["*Valor ASCII*: `\"]
  c_80_3["` *Valor hexadecimal*: `0x7c`"]
  c_81_0["Id promoción"]
  c_81_1["8"]
  c_81_2["Valor alfanumérico Del campo “W” mensaje SPDH"]
  c_81_3["-"]
  c_82_0["`Separador`"]
  c_82_1["1"]
  c_82_2["*Valor ASCII*: `\"]
  c_82_3["` *Valor hexadecimal*: `0x7c`"]
  c_83_0["Flag imprimir tasa"]
  c_83_1["1"]
  c_83_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_83_3["-"]
  c_84_0["`Separador`"]
  c_84_1["1"]
  c_84_2["*Valor ASCII*: `\"]
  c_84_3["` *Valor hexadecimal*: `0x7c`"]
  c_85_0["Periodo diferido"]
  c_85_1["3"]
  c_85_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_85_3["-"]
  c_86_0["`Separador`"]
  c_86_1["1"]
  c_86_2["*Valor ASCII*: `\"]
  c_86_3["` *Valor hexadecimal*: `0x7c`"]
  c_87_0["Diferido 1 periodo"]
  c_87_1["3"]
  c_87_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_87_3["-"]
  c_88_0["`Separador`"]
  c_88_1["1"]
  c_88_2["*Valor ASCII*: `\"]
  c_88_3["` *Valor hexadecimal*: `0x7c`"]
  c_89_0["Diferido 1 valor tasa"]
  c_89_1["4"]
  c_89_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_89_3["-"]
  c_90_0["`Separador`"]
  c_90_1["1"]
  c_90_2["*Valor ASCII*: `\"]
  c_90_3["` *Valor hexadecimal*: `0x7c`"]
  c_91_0["Diferido 1 valor cuota"]
  c_91_1["14"]
  c_91_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_91_3["-"]
  c_92_0["`Separador`"]
  c_92_1["1"]
  c_92_2["*Valor ASCII*: `\"]
  c_92_3["` *Valor hexadecimal*: `0x7c`"]
  c_93_0["Diferido 2 periodo"]
  c_93_1["3"]
  c_93_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_93_3["-"]
  c_94_0["`Separador`"]
  c_94_1["1"]
  c_94_2["*Valor ASCII*: `\"]
  c_94_3["` *Valor hexadecimal*: `0x7c`"]
  c_95_0["Diferido 2 valor tasa"]
  c_95_1["4"]
  c_95_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_95_3["-"]
  c_96_0["`Separador`"]
  c_96_1["1"]
  c_96_2["*Valor ASCII*: `\"]
  c_96_3["` *Valor hexadecimal*: `0x7c`"]
  c_97_0["Diferido 2 valor cuota"]
  c_97_1["14"]
  c_97_2["'Valor numérico Del campo “W” mensaje SPDH'"]
  c_97_3["-"]
  c_98_0["`Separador`"]
  c_98_1["1"]
  c_98_2["*Valor ASCII*: `\"]
  c_98_3["` *Valor hexadecimal*: `0x7c`"]
  c_99_0["Diferido 3 periodo"]
  c_99_1["3"]
  c_99_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_99_3["-"]
  c_100_0["`Separador`"]
  c_100_1["1"]
  c_100_2["*Valor ASCII*: `\"]
  c_100_3["` *Valor hexadecimal*: `0x7c`"]
  c_101_0["Diferido 3 valor tasa"]
  c_101_1["4"]
  c_101_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_101_3["-"]
  c_102_0["`Separador`"]
  c_102_1["1"]
  c_102_2["*Valor ASCII*: `\"]
  c_102_3["` *Valor hexadecimal*: `0x7c`"]
  c_103_0["Diferido 3 valor cuota"]
  c_103_1["14"]
  c_103_2["Valor numérico Del campo “W” mensaje SPDH"]
  c_103_3["-"]
  c_104_0["`Separador`"]
  c_104_1["1"]
  c_104_2["*Valor ASCII*: `\"]
  c_104_3["` *Valor hexadecimal*: `0x7c`"]
  c_105_0["Número de secuencia transacción original"]
  c_105_1["9"]
  c_105_2["Valor alfanumérico (máximo) Campo “i”. Sólo para anulaciones"]
  c_105_3["-"]
  c_106_0["`Separador`"]
  c_106_1["1"]
  c_106_2["*Valor ASCII*: `\"]
  c_106_3["` *Valor hexadecimal*: `0x7c`"]
  c_107_0["Código respuesta Transbank"]
  c_107_1["3"]
  c_107_2["Valor Numérico"]
  c_107_3["-"]
  c_108_0["`Separador`"]
  c_108_1["1"]
  c_108_2["*Valor ASCII*: `\"]
  c_108_3["` *Valor hexadecimal*: `0x7c`"]
  c_109_0["Glosa respuesta Transbank"]
  c_109_1["48"]
  c_109_2["Valor alfanumérico (máximo) Campo “g” mensaje SPDH"]
  c_109_3["-"]
  c_110_0["`Separador`"]
  c_110_1["1"]
  c_110_2["*Valor ASCII*: `\"]
  c_110_3["` *Valor hexadecimal*: `0x7c`"]
  c_111_0["Flag transacción con PIN"]
  c_111_1["1"]
  c_111_2["Valor alfanumérico (Y: Transacción autentificada con PIN) (N: Transacción autentificada por firma)"]
  c_111_3["-"]
  c_112_0["`Separador`"]
  c_112_1["1"]
  c_112_2["*Valor ASCII*: `\"]
  c_112_3["` *Valor hexadecimal*: `0x7c`"]
  c_113_0["Nombre tarjetahabiente"]
  c_113_1["26"]
  c_113_2["Valor alfanumérico Sólo si “Flag transacción con PIN = N”"]
  c_113_3["-"]
  c_114_0["`Separador`"]
  c_114_1["1"]
  c_114_2["*Valor ASCII*: `\"]
  c_114_3["` *Valor hexadecimal*: `0x7c`"]
  c_115_0["Flag tipo voucher"]
  c_115_1["1"]
  c_115_2["Valor numérico (0: Venta con PIN, sin firma, sin glosa) (1: Venta normal, con firma, con glosa) (2: Venta con PIN, co..."]
  c_115_3["-"]
  c_116_0["`Separador`"]
  c_116_1["1"]
  c_116_2["*Valor ASCII*: `\"]
  c_116_3["` *Valor hexadecimal*: `0x7c`"]
  c_117_0["Flag modalidad cuotas"]
  c_117_1["1"]
  c_117_2["Valor alfanumérico (0: Modalidad 3.1) (1: Modalidad nuevas cuotas)"]
  c_117_3["-"]
  c_118_0["`Separador`"]
  c_118_1["1"]
  c_118_2["*Valor ASCII*: `\"]
  c_118_3["` *Valor hexadecimal*: `0x7c`"]
  c_119_0["Glosa transacción afecta a ahorro"]
  c_119_1["40"]
  c_119_2["Valor alfanumérico (máximo) (Se debe imprimir en el voucher cuando corresponda)"]
  c_119_3["-"]
  c_120_0["`Separador`"]
  c_120_1["1"]
  c_120_2["*Valor ASCII*: `\"]
  c_120_3["` *Valor hexadecimal*: `0x7c`"]
  c_121_0["Número de secuencia"]
  c_121_1["9"]
  c_121_2["Valor numérico"]
  c_121_3["-"]
  c_122_0["`Separador`"]
  c_122_1["1"]
  c_122_2["*Valor ASCII*: `\"]
  c_122_3["` *Valor hexadecimal*: `0x7c`"]
  c_123_0["Flag mensaje terminal"]
  c_123_1["1"]
  c_123_2["Valor alfanumérico (Y: El mensaje es terminal y NO se debe enviar el mensaje SPDH de respuesta) (N: Se debe enviar el..."]
  c_123_3["-"]
  c_124_0["`Separador`"]
  c_124_1["1"]
  c_124_2["*Valor ASCII*: `\"]
  c_124_3["` *Valor hexadecimal*: `0x7c`"]
  c_125_0["Largo mensaje"]
  c_125_1["4"]
  c_125_2["Valor numérico"]
  c_125_3["-"]
  c_126_0["`Separador`"]
  c_126_1["1"]
  c_126_2["*Valor ASCII*: `\"]
  c_126_3["` *Valor hexadecimal*: `0x7c`"]
  c_127_0["Mensaje SPDH Venta/Reversa"]
  c_127_1["2048"]
  c_127_2["Valor alfanumérico (máximo)"]
  c_127_3["-"]
  c_128_0["`Separador`"]
  c_128_1["1"]
  c_128_2["*Valor ASCII*: `\"]
  c_128_3["` *Valor hexadecimal*: `0x7c`"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes |  |
| Comando | 4 | Valor 0530 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Respuesta | 2 | Valor numérico De acuerdo a Tabla de códigos de respuesta decomandos |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Indicador de contexto | 16 | Valor alfanumérico Formato aaaammddhhmmssmm |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código de comercio | 12 | Valor alfanumérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Terminal ID | 16 | Valor Alfanumérico    Campo “t” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número Ticket/Boleta | 20 | Valor alfanumérico   Campo “S” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Empleado | 4 | Valor alfanumérico     Campo “T” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Autorización | 8 | Valor Alfanumérico (máximo)     Campo “F” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Monto | 18 | Valor numérico (máximo)     Campo “B” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Monto vuelto | 18 | Valor numérico (máximo) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Numero de Cuotas | 2 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Monto Cuota | 14 | Valor numérico    Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Últimos 4 Dígitos Tarjeta | 4 | Valor Numérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número Operación | 6 | Correlativo de transacción del terminal (máximo) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa Tipo de Tarjeta | 7 | Valor alfanumérico (máximo)     Valor de glosa en Tabla tipo de tarjeta de acuerdo “Tipo de tarjeta” del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Fecha Contable | 6 | Valor alfanumérico     Se utiliza sólo si es transacción de Debito Del campo “a” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número de Cuenta | 19 | Valor alfanumérico     Número de tarjeta enmascarado para incluir en el voucher Campo “E” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Abreviación de la tarjeta | 2 | Valor alfanumérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Fecha Transacción | 6 | Formato AAMMDD Del encabezado mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Hora Transacción | 6 | Formato HHMMSS Del encabezado mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Campo Impresión | 8192 | Campo depende si la caja requiere voucher formateado (máximo) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Transacción premiada | 1 | Valor numérico     Posición 1, campo “f” mensaje SPDH     (1: Entrega Pto. de Venta)    (2: Entrega Diferida) | (3: Devolución al Tarjeta Habiente) |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Tipo promoción | 1 | Valor numérico     Posición 2, campo “f” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código promoción | 8 | Valor alfanumérico     Posición 3-10, campo “f” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Nombre promoción | 21 | Valor alfanumérico      Posición 11-31, campo “f” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa vale premio | 62 | Valor alfanumérico      Posición 32-93, campo “f” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Texto vale premio | 27 | Valor alfanumérico      Posición 94-120, campo “f” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag permite cuotas | 1 | Valor numérico     Del campo “W” mensaje SPDH | 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag de gracia | 1 | Valor numérico      Del campo “W” mensaje SPDH | 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag C2C | 1 | Valor numérico     Del campo “W” mensaje SPDH | 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag C3C | 1 | Valor numérico     Del campo “W” mensaje SPDH | 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag NCuotas | 1 | Valor numérico     Del campo “W” mensaje SPDH | 0 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag máximo de cuotas | 2 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Tipo de menú | 2 | Valor alfanumérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Indicador transacción con gracia | 1 | Valor numérico    Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Tipo cuotas | 1 | Valor numérico    Del campo “W” mensaje SPDH    (1 : Normal)    (3 : C3C o C2C)    (4 : Cic o N-cuotas) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Tasa aplicada | 4 | Valor numérico     Del campo “W” mensaje SPDH     Solo se imprime en voucher si “Flag imprimir tasa = 1” |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa tipo cuota | 30 | Valor alfanumérico     Del campo “W” mensaje SPDH     (Glosa a imprimir en voucher) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa tipo cuota 2 | 22 | Valor alfanumérico     Del campo “W” mensaje SPDH     (Glosa que se despliega en PINPAD) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa promoción | 10 | Valor alfanumérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Id promoción | 8 | Valor alfanumérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag imprimir tasa | 1 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Periodo diferido | 3 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 1 periodo | 3 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 1 valor tasa | 4 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 1 valor cuota | 14 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 2 periodo | 3 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 2 valor tasa | 4 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 2 valor cuota | 14 | "Valor numérico      Del campo “W” mensaje SPDH" |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 3 periodo | 3 | Valor numérico      Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 3 valor tasa | 4 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Diferido 3 valor cuota | 14 | Valor numérico     Del campo “W” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número de secuencia transacción original | 9 | Valor alfanumérico (máximo)      Campo “i”. Sólo para anulaciones |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código respuesta Transbank | 3 | Valor Numérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa respuesta Transbank | 48 | Valor alfanumérico (máximo)     Campo “g” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag transacción con PIN | 1 | Valor alfanumérico      (Y: Transacción autentificada con PIN)     (N: Transacción autentificada por firma) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Nombre tarjetahabiente | 26 | Valor alfanumérico     Sólo si “Flag transacción con PIN = N” |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag tipo voucher | 1 | Valor numérico      (0: Venta con PIN, sin firma, sin glosa)     (1: Venta normal, con firma, con glosa)     (2: Venta con PIN, con firma, sin glosa)     (3: Venta normal, con firma, sin glosa)     Posición 8, subcampo “B” campo “9” mensaje SPDH |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag modalidad cuotas | 1 | Valor alfanumérico      (0: Modalidad 3.1)     (1: Modalidad nuevas cuotas) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa transacción afecta a ahorro | 40 | Valor alfanumérico (máximo)      (Se debe imprimir en el voucher cuando corresponda) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número de secuencia | 9 | Valor numérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Flag mensaje terminal | 1 | Valor alfanumérico      (Y: El mensaje es terminal y NO se debe enviar el mensaje SPDH de respuesta)     (N: Se debe enviar el mensaje SPDH de respuesta) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Largo mensaje | 4 | Valor numérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Mensaje SPDH Venta/Reversa | 2048 | Valor alfanumérico (máximo) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### 0560 - Comando Requerimiento de validación respuesta de transacción <a id="0560---comando-requerimiento-de-validacion-respuesta-de-transaccion"></a>

Este comando es un homologo al 540, donde la caja entrega el mensaje spdh al pinpad.
La diferencia es que el comportamiento definido para el pinpad con este comando es de omitir la glosa de aprobado en pantalla.
La glosa que indica la aprobación de la transacción solo será mostrada en pantalla cuando el pinpad reciba el comando 1100 desde la caja, este comando debe incluir el código del mensaje que se requiere desplegar, para este caso Aprobado.
Cuando la caja requiera finalizar la aprobación de la transacción, una vez haya recibido el comando 570 con el flag terminal en Y, debe enviar el comando 1100 con el código de mensaje a mostrar en el pinpad.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["``"]
  c_0_1["1"]
  c_0_2["Indica inicio de comando Valor Hexa 0x02"]
  c_0_3["STX"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 0560"]
  c_1_3["560"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Indicador de contexto"]
  c_3_1["16"]
  c_3_2["Valor alfanumérico Id entregado por el pinpad por cada transacción"]
  c_3_3["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Largo mensaje"]
  c_5_1["4"]
  c_5_2["Valor Numérico"]
  c_5_3["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_7_0["Mensaje SPDH"]
  c_7_1["2048"]
  c_7_2["Valor alfanumérico (máximo)"]
  c_7_3["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
  c_9_0["Nombre Comercio"]
  c_9_1["40"]
  c_9_2["Valor Alfanumérico Campo paramétrico en caja enviado al pinpad"]
  c_9_3["-"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_10_3["-"]
  c_11_0["Dirección Comercio"]
  c_11_1["40"]
  c_11_2["Valor Alfanumérico Campo paramétrico en caja enviado al pinpad"]
  c_11_3["-"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_12_3["-"]
  c_13_0["Comuna Comercio"]
  c_13_1["40"]
  c_13_2["Valor Alfanumérico Campo paramétrico en caja enviado al pinpad Puede ser comuna o ciudad"]
  c_13_3["-"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_14_3["-"]
  c_15_0["``"]
  c_15_1["1"]
  c_15_2["Indica Fin de comando Valor Hexa 0x03"]
  c_15_3["ETX"]
  c_16_0["``"]
  c_16_1["1"]
  c_16_2["Byte resultado de la operación XOR del mensaje"]
  c_16_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| `<STX>` | 1 | Indica inicio de comando Valor Hexa 0x02 | STX |
| Comando | 4 | Valor 0560 | 560 |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Indicador de contexto | 16 | Valor alfanumérico     Id entregado por el pinpad por cada transacción |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Largo mensaje | 4 | Valor Numérico |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Mensaje SPDH | 2048 | Valor alfanumérico (máximo) |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Nombre Comercio | 40 | Valor Alfanumérico     Campo paramétrico en caja enviado al pinpad |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Dirección Comercio | 40 | Valor Alfanumérico     Campo paramétrico en caja enviado al pinpad |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Comuna Comercio | 40 | Valor Alfanumérico     Campo paramétrico en caja enviado al pinpad      Puede ser comuna o ciudad |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| `<ETX>` | 1 | Indica Fin de comando Valor Hexa 0x03 | ETX |
| `<LRC>` | 1 | Byte resultado de la operación XOR del mensaje |  |


Timeout de espera por comando 560 de 125seg, ya que hay hasta 4 interacción con el usuario
**Respuesta**
```mermaid
block-beta
columns 5
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  h_4["<b>-</b>"]
  c_0_0["-"]
  c_0_1["1"]
  c_0_2["Indica inicio de comando Valor Hexa 0x02"]
  c_0_3["STX"]
  c_0_4["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 0570"]
  c_1_3["570"]
  c_1_4["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_2_4["-"]
  c_3_0["Código Respuesta PinPad"]
  c_3_1["2"]
  c_3_2["'Valor numérico En caso de rechazo se debe desplegar en el punto de venta: RECHAZO PINPAD - : De acuerdo a Tabla de c..."]
  c_3_3["-"]
  c_3_4["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_4_4["-"]
  c_5_0["Indicador de contexto"]
  c_5_1["16"]
  c_5_2["Valor alfanumérico Id entregado por el pinpad por cada transacción"]
  c_5_3["-"]
  c_5_4["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_6_4["-"]
  c_7_0["Código de comercio"]
  c_7_1["12"]
  c_7_2["Valor numérico Código del comercio entregado por TBK y configurado en la caja, se imprime en voucher"]
  c_7_3["-"]
  c_7_4["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
  c_8_4["-"]
  c_9_0["Terminal ID"]
  c_9_1["16"]
  c_9_2["Valor Alfanumérico Dirección lógica entregada por TBK y configurada en la caja, se imprime en voucher"]
  c_9_3["-"]
  c_9_4["-"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_10_3["-"]
  c_10_4["-"]
  c_11_0["Número Ticket/Boleta"]
  c_11_1["20"]
  c_11_2["Valor alfanumérico Campo opcional, si viene se imprime en voucher si no viene se omite el campo"]
  c_11_3["-"]
  c_11_4["-"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_12_3["-"]
  c_12_4["-"]
  c_13_0["Empleado"]
  c_13_1["4"]
  c_13_2["Valor alfanumérico Campo opcional, si viene se imprime en voucher si no viene se omite el campo"]
  c_13_3["-"]
  c_13_4["-"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_14_3["-"]
  c_14_4["-"]
  c_15_0["Código Autorización"]
  c_15_1["8"]
  c_15_2["Valor Alfanumérico (máximo) Código de autorización de la transacción enviado por TBK ejemplo: `` (AB 12 C3) `` Se imp..."]
  c_15_3["-"]
  c_15_4["-"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_16_3["-"]
  c_16_4["-"]
  c_17_0["Monto"]
  c_17_1["18"]
  c_17_2["Valor numérico (máximo) Monto total autorizado (incluye el monto de la venta, propina, vuelto y donación según sea el..."]
  c_17_3["-"]
  c_17_4["-"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_18_3["-"]
  c_18_4["-"]
  c_19_0["Monto vuelto"]
  c_19_1["18"]
  c_19_2["Valor numérico (máximo) Vuelto seleccionado por cliente, solo aplica en débito Se imprime en voucher"]
  c_19_3["-"]
  c_19_4["-"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_20_3["-"]
  c_20_4["-"]
  c_21_0["Numero de Cuotas"]
  c_21_1["2"]
  c_21_2["Valor numérico Cantidad de cuotas de la transacción (para ventas sin cuotas se informa “00”) Se imprime en voucher"]
  c_21_3["-"]
  c_21_4["-"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_22_3["-"]
  c_22_4["-"]
  c_23_0["Monto Cuota"]
  c_23_1["14"]
  c_23_2["Valor numérico Si el monto informado es vacío o `0` caja debe omitir la línea completa en el voucher. Se imprime en v..."]
  c_23_3["-"]
  c_23_4["-"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_24_3["-"]
  c_24_4["-"]
  c_25_0["Últimos 4 Dígitos Tarjeta"]
  c_25_1["4"]
  c_25_2["Valor Numérico No se imprime"]
  c_25_3["-"]
  c_25_4["-"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_26_3["-"]
  c_26_4["-"]
  c_27_0["Número Operación"]
  c_27_1["9"]
  c_27_2["Correlativo de transacción del terminal También conocido como número de secuencia este campo se debe imprimir en vouc..."]
  c_27_3["-"]
  c_27_4["-"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_28_3["-"]
  c_28_4["-"]
  c_29_0["Glosa Tipo de Tarjeta"]
  c_29_1["7"]
  c_29_2["Valor alfanumérico (máximo) Valor de glosa en Tabla tipo de tarjeta"]
  c_29_3["-"]
  c_29_4["-"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_30_3["-"]
  c_30_4["-"]
  c_31_0["Fecha Contable"]
  c_31_1["6"]
  c_31_2["Valor alfanumérico Se utiliza sólo si es transacción de Debito Caja no debe formatear (ej: DDAAMM), simplemente debe ..."]
  c_31_3["-"]
  c_31_4["-"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_32_3["-"]
  c_32_4["-"]
  c_33_0["Número de Cuenta"]
  c_33_1["19"]
  c_33_2["Valor alfanumérico Número de tarjeta enmascarado para incluir en el voucher"]
  c_33_3["-"]
  c_33_4["-"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_34_3["-"]
  c_34_4["-"]
  c_35_0["Abreviación de la tarjeta"]
  c_35_1["2"]
  c_35_2["Valor alfanumérico Valor a imprimir en el voucher"]
  c_35_3["-"]
  c_35_4["-"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_36_3["-"]
  c_36_4["-"]
  c_37_0["Fecha Transacción"]
  c_37_1["6"]
  c_37_2["Formato AAMMDD Valor a imprimir en el voucher"]
  c_37_3["-"]
  c_37_4["-"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_38_3["-"]
  c_38_4["-"]
  c_39_0["Hora Transacción"]
  c_39_1["6"]
  c_39_2["Formato HHMMSS Valor a imprimir en el voucher"]
  c_39_3["-"]
  c_39_4["-"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_40_3["-"]
  c_40_4["-"]
  c_41_0["Campo Impresión"]
  c_41_1["8192"]
  c_41_2["Campo depende si la caja requiere voucher formateado (máximo) En el comando 510 no se envía el voucher En el comando ..."]
  c_41_3["-"]
  c_41_4["-"]
  c_42_0["`Separador`"]
  c_42_1["1"]
  c_42_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_42_3["-"]
  c_42_4["-"]
  c_43_0["Transacción premiada"]
  c_43_1["1"]
  c_43_2["Valor numérico `1`: transacción premiada En este caso caja debe imprimir voucher PEL además del de venta `(vacío)` : ..."]
  c_43_3["-"]
  c_43_4["-"]
  c_44_0["`Separador`"]
  c_44_1["1"]
  c_44_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_44_3["-"]
  c_44_4["-"]
  c_45_0["Tipo promoción"]
  c_45_1["1"]
  c_45_2["Valor numérico `1`: Entrega Pto. de Venta `2`: Entrega Diferida `3`: Devolución al Tarjeta Habiente"]
  c_45_3["-"]
  c_45_4["-"]
  c_46_0["`Separador`"]
  c_46_1["1"]
  c_46_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_46_3["-"]
  c_46_4["-"]
  c_47_0["Código promoción"]
  c_47_1["8"]
  c_47_2["Valor alfanumérico Valor a imprimir en el voucher premiado"]
  c_47_3["-"]
  c_47_4["-"]
  c_48_0["`Separador`"]
  c_48_1["1"]
  c_48_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_48_3["-"]
  c_48_4["-"]
  c_49_0["Nombre promoción"]
  c_49_1["21"]
  c_49_2["Valor alfanumérico Valor a imprimir en el voucher de premio"]
  c_49_3["-"]
  c_49_4["-"]
  c_50_0["`Separador`"]
  c_50_1["1"]
  c_50_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_50_3["-"]
  c_50_4["-"]
  c_51_0["Glosa vale premio"]
  c_51_1["62"]
  c_51_2["Valor alfanumérico Valor a imprimir en el voucher de premio"]
  c_51_3["-"]
  c_51_4["-"]
  c_52_0["`Separador`"]
  c_52_1["1"]
  c_52_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_52_3["-"]
  c_52_4["-"]
  c_53_0["Texto vale premio"]
  c_53_1["27"]
  c_53_2["Valor alfanumérico Valor a imprimir en el voucher de premio"]
  c_53_3["-"]
  c_53_4["-"]
  c_54_0["`Separador`"]
  c_54_1["1"]
  c_54_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_54_3["-"]
  c_54_4["-"]
  c_55_0["Flag permite cuotas"]
  c_55_1["1"]
  c_55_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_55_3["0"]
  c_55_4["-"]
  c_56_0["`Separador`"]
  c_56_1["1"]
  c_56_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_56_3["-"]
  c_56_4["-"]
  c_57_0["Flag de gracia"]
  c_57_1["1"]
  c_57_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_57_3["0"]
  c_57_4["-"]
  c_58_0["`Separador`"]
  c_58_1["1"]
  c_58_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_58_3["-"]
  c_58_4["-"]
  c_59_0["Flag C2C"]
  c_59_1["1"]
  c_59_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_59_3["0"]
  c_59_4["-"]
  c_60_0["`Separador`"]
  c_60_1["1"]
  c_60_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_60_3["-"]
  c_60_4["-"]
  c_61_0["Flag C3C"]
  c_61_1["1"]
  c_61_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_61_3["0"]
  c_61_4["-"]
  c_62_0["`Separador`"]
  c_62_1["1"]
  c_62_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_62_3["-"]
  c_62_4["-"]
  c_63_0["Flag NCuotas"]
  c_63_1["1"]
  c_63_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_63_3["0"]
  c_63_4["-"]
  c_64_0["`Separador`"]
  c_64_1["1"]
  c_64_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_64_3["-"]
  c_64_4["-"]
  c_65_0["Flag máximo de cuotas"]
  c_65_1["2"]
  c_65_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_65_3["0"]
  c_65_4["-"]
  c_66_0["`Separador`"]
  c_66_1["1"]
  c_66_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_66_3["-"]
  c_66_4["-"]
  c_67_0["Tipo de menú"]
  c_67_1["2"]
  c_67_2["Valor alfanumérico Indicador del tipo de menú por el cual se realizó la transacción `CR` : CRÉDITO `DB` : DÉBITO PREP..."]
  c_67_3["-"]
  c_67_4["-"]
  c_68_0["`Separador`"]
  c_68_1["1"]
  c_68_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_68_3["-"]
  c_68_4["-"]
  c_69_0["Indicador transacción con gracia"]
  c_69_1["1"]
  c_69_2["Valor numérico Indicador de modalidad de la transacción `0` transacción sin mes gracia `1` transacción con mes gracia"]
  c_69_3["-"]
  c_69_4["-"]
  c_70_0["`Separador`"]
  c_70_1["1"]
  c_70_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_70_3["-"]
  c_70_4["-"]
  c_71_0["Tipo cuotas"]
  c_71_1["1"]
  c_71_2["Valor numérico `0` Sin cuotas `1` Cuotas normales `3` C3C o C2C `4` CIC o N-cuotas"]
  c_71_3["-"]
  c_71_4["-"]
  c_72_0["`Separador`"]
  c_72_1["1"]
  c_72_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_72_3["-"]
  c_72_4["-"]
  c_73_0["Tasa aplicada"]
  c_73_1["4"]
  c_73_2["Valor numérico Solo se imprime en voucher si “Flag imprimir tasa = 1”"]
  c_73_3["-"]
  c_73_4["-"]
  c_74_0["`Separador`"]
  c_74_1["1"]
  c_74_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_74_3["-"]
  c_74_4["-"]
  c_75_0["Glosa tipo cuota"]
  c_75_1["30"]
  c_75_2["Valor alfanumérico Glosa a imprimir en voucher Si el campo informado viene vacío caja debe omitir la línea en el vouc..."]
  c_75_3["-"]
  c_75_4["-"]
  c_76_0["`Separador`"]
  c_76_1["1"]
  c_76_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_76_3["-"]
  c_76_4["-"]
  c_77_0["Glosa tipo cuota 2"]
  c_77_1["22"]
  c_77_2["Valor alfanumérico Glosa que se despliega en pinpad"]
  c_77_3["-"]
  c_77_4["-"]
  c_78_0["`Separador`"]
  c_78_1["1"]
  c_78_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_78_3["-"]
  c_78_4["-"]
  c_79_0["Glosa promoción"]
  c_79_1["10"]
  c_79_2["Valor alfanumérico Glosa que se despliega en pinpad"]
  c_79_3["-"]
  c_79_4["-"]
  c_80_0["`Separador`"]
  c_80_1["1"]
  c_80_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_80_3["-"]
  c_80_4["-"]
  c_81_0["Id promoción"]
  c_81_1["10"]
  c_81_2["Valor alfanumérico Glosa que se despliega en pinpad"]
  c_81_3["-"]
  c_81_4["-"]
  c_82_0["`Separador`"]
  c_82_1["1"]
  c_82_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_82_3["-"]
  c_82_4["-"]
  c_83_0["Flag imprimir tasa"]
  c_83_1["1"]
  c_83_2["Valor numérico `(vacío)` o `0` no imprime tasa aplicada `1` imprime tasa aplicada"]
  c_83_3["0"]
  c_83_4["-"]
  c_84_0["`Separador`"]
  c_84_1["1"]
  c_84_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_84_3["-"]
  c_84_4["-"]
  c_85_0["Periodo diferido"]
  c_85_1["3"]
  c_85_2["Valor numérico Periodo diferido seleccionado, valor a imprimir en voucher"]
  c_85_3["-"]
  c_85_4["-"]
  c_86_0["`Separador`"]
  c_86_1["1"]
  c_86_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_86_3["-"]
  c_86_4["-"]
  c_87_0["Diferido 1 periodo"]
  c_87_1["3"]
  c_87_2["Valor numérico No utilizado"]
  c_87_3["-"]
  c_87_4["-"]
  c_88_0["`Separador`"]
  c_88_1["1"]
  c_88_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_88_3["-"]
  c_88_4["-"]
  c_89_0["Diferido 1 valor tasa"]
  c_89_1["4"]
  c_89_2["Valor numérico No utilizado"]
  c_89_3["-"]
  c_89_4["-"]
  c_90_0["`Separador`"]
  c_90_1["1"]
  c_90_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_90_3["-"]
  c_90_4["-"]
  c_91_0["Diferido 1 valor cuota"]
  c_91_1["14"]
  c_91_2["Valor numérico No utilizado"]
  c_91_3["-"]
  c_91_4["-"]
  c_92_0["`Separador`"]
  c_92_1["1"]
  c_92_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_92_3["-"]
  c_92_4["-"]
  c_93_0["Diferido 2 periodo"]
  c_93_1["3"]
  c_93_2["Valor numérico No utilizado"]
  c_93_3["-"]
  c_93_4["-"]
  c_94_0["`Separador`"]
  c_94_1["1"]
  c_94_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_94_3["-"]
  c_94_4["-"]
  c_95_0["Diferido 2 valor tasa"]
  c_95_1["4"]
  c_95_2["Valor numérico No utilizado"]
  c_95_3["-"]
  c_95_4["-"]
  c_96_0["`Separador`"]
  c_96_1["1"]
  c_96_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_96_3["-"]
  c_96_4["-"]
  c_97_0["Diferido 2 valor cuota"]
  c_97_1["14"]
  c_97_2["Valor numérico No utilizado"]
  c_97_3["-"]
  c_97_4["-"]
  c_98_0["`Separador`"]
  c_98_1["1"]
  c_98_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_98_3["-"]
  c_98_4["-"]
  c_99_0["Diferido 3 periodo"]
  c_99_1["3"]
  c_99_2["Valor numérico No utilizado"]
  c_99_3["-"]
  c_99_4["-"]
  c_100_0["`Separador`"]
  c_100_1["1"]
  c_100_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_100_3["-"]
  c_100_4["-"]
  c_101_0["Diferido 3 valor tasa"]
  c_101_1["4"]
  c_101_2["Valor numérico No utilizado"]
  c_101_3["-"]
  c_101_4["-"]
  c_102_0["`Separador`"]
  c_102_1["1"]
  c_102_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_102_3["-"]
  c_102_4["-"]
  c_103_0["Diferido 3 valor cuota"]
  c_103_1["14"]
  c_103_2["Valor numérico No utilizado"]
  c_103_3["-"]
  c_103_4["-"]
  c_104_0["`Separador`"]
  c_104_1["1"]
  c_104_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_104_3["-"]
  c_104_4["-"]
  c_105_0["Número de secuencia transacción original"]
  c_105_1["9"]
  c_105_2["Valor alfanumérico (máximo) También conocido como número de operación original de la venta, No se está usando este ca..."]
  c_105_3["-"]
  c_105_4["-"]
  c_106_0["`Separador`"]
  c_106_1["1"]
  c_106_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_106_3["-"]
  c_106_4["-"]
  c_107_0["Código respuesta Transbank"]
  c_107_1["3"]
  c_107_2["Valor numérico Código de respuesta una vez finalizada la transacción. Se debe desplegar en el punto de venta. EJ: RES..."]
  c_107_3["-"]
  c_107_4["-"]
  c_108_0["`Separador`"]
  c_108_1["1"]
  c_108_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_108_3["-"]
  c_108_4["-"]
  c_109_0["Glosa respuesta Transbank"]
  c_109_1["48"]
  c_109_2["Valor alfanumérico (máximo) Glosa que despliega el pinpad una vez finalizada la transacción. Se debe desplegar en el ..."]
  c_109_3["-"]
  c_109_4["-"]
  c_110_0["`Separador`"]
  c_110_1["1"]
  c_110_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_110_3["-"]
  c_110_4["-"]
  c_111_0["Flag transacción con PIN"]
  c_111_1["1"]
  c_111_2["Valor alfanumérico Y: Transacción autentificada con PIN N: Transacción autentificada por firma"]
  c_111_3["-"]
  c_111_4["-"]
  c_112_0["`Separador`"]
  c_112_1["1"]
  c_112_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_112_3["-"]
  c_112_4["-"]
  c_113_0["Nombre tarjetahabiente"]
  c_113_1["26"]
  c_113_2["Valor alfanumérico Sólo imprimir si “Flag tipo voucher = 1, 2 ó 3”"]
  c_113_3["-"]
  c_113_4["-"]
  c_114_0["`Separador`"]
  c_114_1["1"]
  c_114_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_114_3["-"]
  c_114_4["-"]
  c_115_0["Flag tipo voucher"]
  c_115_1["1"]
  c_115_2["Valor numérico Según el número recibido se debe imprimir voucher con o sin firma: `0` = Sin firma `1` o `2` o `3` = c..."]
  c_115_3["-"]
  c_115_4["-"]
  c_116_0["`Separador`"]
  c_116_1["1"]
  c_116_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_116_3["-"]
  c_116_4["-"]
  c_117_0["Flag modalidad cuotas"]
  c_117_1["1"]
  c_117_2["Valor alfanumérico `0`: Modalidad 3.1 (No utilizado) 1: Modalidad cuotas 4.0"]
  c_117_3["1"]
  c_117_4["-"]
  c_118_0["`Separador`"]
  c_118_1["1"]
  c_118_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_118_3["-"]
  c_118_4["-"]
  c_119_0["Glosa transacción afecta a ahorro"]
  c_119_1["40"]
  c_119_2["Valor alfanumérico (máximo) Se debe imprimir en el voucher cuando sea distinta de vacío Campo 9, subcampo D"]
  c_119_3["-"]
  c_119_4["-"]
  c_120_0["`Separador`"]
  c_120_1["1"]
  c_120_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_120_3["-"]
  c_120_4["-"]
  c_121_0["Número de secuencia"]
  c_121_1["9"]
  c_121_2["Valor numérico No se está usando este campo, este no se imprime También conocido como número de operación"]
  c_121_3["-"]
  c_121_4["-"]
  c_122_0["`Separador`"]
  c_122_1["1"]
  c_122_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_122_3["-"]
  c_122_4["-"]
  c_123_0["Flag mensaje terminal"]
  c_123_1["1"]
  c_123_2["Valor alfanumérico Y: El mensaje es terminal y NO se debe enviar el mensaje SPDH de respuesta N: Se debe enviar el me..."]
  c_123_3["-"]
  c_123_4["-"]
  c_124_0["`Separador`"]
  c_124_1["1"]
  c_124_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_124_3["-"]
  c_124_4["-"]
  c_125_0["Largo mensaje"]
  c_125_1["4"]
  c_125_2["Valor numérico"]
  c_125_3["-"]
  c_125_4["-"]
  c_126_0["`Separador`"]
  c_126_1["1"]
  c_126_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_126_3["-"]
  c_126_4["-"]
  c_127_0["Mensaje SPDH Venta/Reversa"]
  c_127_1["2048"]
  c_127_2["Valor alfanumérico (máximo)"]
  c_127_3["-"]
  c_127_4["-"]
  c_128_0["`Separador`"]
  c_128_1["1"]
  c_128_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_128_3["-"]
  c_128_4["-"]
  c_129_0["Propina"]
  c_129_1["18"]
  c_129_2["Valor numérico Monto Propina o Donación"]
  c_129_3["-"]
  c_129_4["-"]
  c_130_0["`Separador`"]
  c_130_1["1"]
  c_130_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_130_3["-"]
  c_130_4["-"]
  c_131_0["Voucher de Rechazo"]
  c_131_1["1024"]
  c_131_2["Valor numérico Cuando transacción es declinada por EMV se debe imprimir un voucher especial. Si este campo viene vací..."]
  c_131_3["-"]
  c_131_4["-"]
  c_132_0["`Separador`"]
  c_132_1["1"]
  c_132_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_132_3["-"]
  c_132_4["-"]
  c_133_0["Voucher PEL"]
  c_133_1["1024"]
  c_133_2["Valor alfanumérico Voucher de PEL si viene la caja debe imprimirlo, solo una vez junto al voucher de venta No se debe..."]
  c_133_3["-"]
  c_133_4["-"]
  c_134_0["`Separador`"]
  c_134_1["1"]
  c_134_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_134_3["-"]
  c_134_4["-"]
  c_135_0["LABEL - EMV"]
  c_135_1["32"]
  c_135_2["Valor alfanumérico Si el campo viene con datos caja debe incluirlo en el voucher en la posición indicada"]
  c_135_3["-"]
  c_135_4["-"]
  c_136_0["`Separador`"]
  c_136_1["1"]
  c_136_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_136_3["-"]
  c_136_4["-"]
  c_137_0["RID - EMV"]
  c_137_1["32"]
  c_137_2["Valor alfanumérico Si el campo viene con datos caja debe incluirlo en el voucher en la posición indicada"]
  c_137_3["-"]
  c_137_4["-"]
  c_138_0["`Separador`"]
  c_138_1["1"]
  c_138_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_138_3["-"]
  c_138_4["-"]
  c_139_0["Modelo pinpad"]
  c_139_1["6"]
  c_139_2["Valor numérico Caja debe incluirlo en el voucher ejemplo: VX805 Campo obligatorio"]
  c_139_3["-"]
  c_139_4["-"]
  c_140_0["`Separador`"]
  c_140_1["1"]
  c_140_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_140_3["-"]
  c_140_4["-"]
  c_141_0["Versión de pinpad"]
  c_141_1["6"]
  c_141_2["Valor numérico Caja debe incluirlo en el voucher ejemplo: 12.34A Campo obligatorio"]
  c_141_3["-"]
  c_141_4["-"]
  c_142_0["`Separador`"]
  c_142_1["1"]
  c_142_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_142_3["-"]
  c_142_4["-"]
  c_143_0["Saldo Prepago"]
  c_143_1["40"]
  c_143_2["Valor alfanumérico (máximo) Indica el saldo de una tarjeta de prepago la cual se debe imprimir en voucher cuando es v..."]
  c_143_3["-"]
  c_143_4["-"]
  c_144_0["`Separador`"]
  c_144_1["1"]
  c_144_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_144_3["-"]
  c_144_4["-"]
  c_145_0["``"]
  c_145_1["1"]
  c_145_2["Indica Fin de comando Valor Hexa 0x03"]
  c_145_3["ETX"]
  c_145_4["-"]
  c_146_0["``"]
  c_146_1["1"]
  c_146_2["Byte resultado de la operación XOR del mensaje"]
  c_146_3["-"]
  c_146_4["-"]
```

```mermaid
block-beta
columns 5
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  h_4["<b>-</b>"]
  c_0_0["-"]
  c_0_1["1"]
  c_0_2["Indica inicio de comando Valor Hexa 0x02"]
  c_0_3["STX"]
  c_0_4["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 0570"]
  c_1_3["570"]
  c_1_4["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\"]
  c_2_3["` *Valor hexadecimal*: `0x7c`"]
  c_2_4["-"]
  c_3_0["Código Respuesta PinPad"]
  c_3_1["2"]
  c_3_2["'Valor numérico En caso de rechazo se debe desplegar en el punto de venta: RECHAZO PINPAD - : De acuerdo a Tabla de c..."]
  c_3_3["-"]
  c_3_4["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\"]
  c_4_3["` *Valor hexadecimal*: `0x7c`"]
  c_4_4["-"]
  c_5_0["Indicador de contexto"]
  c_5_1["16"]
  c_5_2["Valor alfanumérico Id entregado por el pinpad por cada transacción"]
  c_5_3["-"]
  c_5_4["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\"]
  c_6_3["` *Valor hexadecimal*: `0x7c`"]
  c_6_4["-"]
  c_7_0["Código de comercio"]
  c_7_1["12"]
  c_7_2["Valor numérico Código del comercio entregado por TBK y configurado en la caja, se imprime en voucher"]
  c_7_3["-"]
  c_7_4["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\"]
  c_8_3["` *Valor hexadecimal*: `0x7c`"]
  c_8_4["-"]
  c_9_0["Terminal ID"]
  c_9_1["16"]
  c_9_2["Valor Alfanumérico Dirección lógica entregada por TBK y configurada en la caja, se imprime en voucher"]
  c_9_3["-"]
  c_9_4["-"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\"]
  c_10_3["` *Valor hexadecimal*: `0x7c`"]
  c_10_4["-"]
  c_11_0["Número Ticket/Boleta"]
  c_11_1["20"]
  c_11_2["Valor alfanumérico Campo opcional, si viene se imprime en voucher si no viene se omite el campo"]
  c_11_3["-"]
  c_11_4["-"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\"]
  c_12_3["` *Valor hexadecimal*: `0x7c`"]
  c_12_4["-"]
  c_13_0["Empleado"]
  c_13_1["4"]
  c_13_2["Valor alfanumérico Campo opcional, si viene se imprime en voucher si no viene se omite el campo"]
  c_13_3["-"]
  c_13_4["-"]
  c_14_0["`Separador`"]
  c_14_1["1"]
  c_14_2["*Valor ASCII*: `\"]
  c_14_3["` *Valor hexadecimal*: `0x7c`"]
  c_14_4["-"]
  c_15_0["Código Autorización"]
  c_15_1["8"]
  c_15_2["Valor Alfanumérico (máximo) Código de autorización de la transacción enviado por TBK ejemplo: `` (AB 12 C3) `` Se imp..."]
  c_15_3["-"]
  c_15_4["-"]
  c_16_0["`Separador`"]
  c_16_1["1"]
  c_16_2["*Valor ASCII*: `\"]
  c_16_3["` *Valor hexadecimal*: `0x7c`"]
  c_16_4["-"]
  c_17_0["Monto"]
  c_17_1["18"]
  c_17_2["Valor numérico (máximo) Monto total autorizado (incluye el monto de la venta, propina, vuelto y donación según sea el..."]
  c_17_3["-"]
  c_17_4["-"]
  c_18_0["`Separador`"]
  c_18_1["1"]
  c_18_2["*Valor ASCII*: `\"]
  c_18_3["` *Valor hexadecimal*: `0x7c`"]
  c_18_4["-"]
  c_19_0["Monto vuelto"]
  c_19_1["18"]
  c_19_2["Valor numérico (máximo) Vuelto seleccionado por cliente, solo aplica en débito Se imprime en voucher"]
  c_19_3["-"]
  c_19_4["-"]
  c_20_0["`Separador`"]
  c_20_1["1"]
  c_20_2["*Valor ASCII*: `\"]
  c_20_3["` *Valor hexadecimal*: `0x7c`"]
  c_20_4["-"]
  c_21_0["Numero de Cuotas"]
  c_21_1["2"]
  c_21_2["Valor numérico Cantidad de cuotas de la transacción (para ventas sin cuotas se informa “00”) Se imprime en voucher"]
  c_21_3["-"]
  c_21_4["-"]
  c_22_0["`Separador`"]
  c_22_1["1"]
  c_22_2["*Valor ASCII*: `\"]
  c_22_3["` *Valor hexadecimal*: `0x7c`"]
  c_22_4["-"]
  c_23_0["Monto Cuota"]
  c_23_1["14"]
  c_23_2["Valor numérico Si el monto informado es vacío o `0` caja debe omitir la línea completa en el voucher. Se imprime en v..."]
  c_23_3["-"]
  c_23_4["-"]
  c_24_0["`Separador`"]
  c_24_1["1"]
  c_24_2["*Valor ASCII*: `\"]
  c_24_3["` *Valor hexadecimal*: `0x7c`"]
  c_24_4["-"]
  c_25_0["Últimos 4 Dígitos Tarjeta"]
  c_25_1["4"]
  c_25_2["Valor Numérico No se imprime"]
  c_25_3["-"]
  c_25_4["-"]
  c_26_0["`Separador`"]
  c_26_1["1"]
  c_26_2["*Valor ASCII*: `\"]
  c_26_3["` *Valor hexadecimal*: `0x7c`"]
  c_26_4["-"]
  c_27_0["Número Operación"]
  c_27_1["9"]
  c_27_2["Correlativo de transacción del terminal También conocido como número de secuencia este campo se debe imprimir en vouc..."]
  c_27_3["-"]
  c_27_4["-"]
  c_28_0["`Separador`"]
  c_28_1["1"]
  c_28_2["*Valor ASCII*: `\"]
  c_28_3["` *Valor hexadecimal*: `0x7c`"]
  c_28_4["-"]
  c_29_0["Glosa Tipo de Tarjeta"]
  c_29_1["7"]
  c_29_2["Valor alfanumérico (máximo) Valor de glosa en Tabla tipo de tarjeta"]
  c_29_3["-"]
  c_29_4["-"]
  c_30_0["`Separador`"]
  c_30_1["1"]
  c_30_2["*Valor ASCII*: `\"]
  c_30_3["` *Valor hexadecimal*: `0x7c`"]
  c_30_4["-"]
  c_31_0["Fecha Contable"]
  c_31_1["6"]
  c_31_2["Valor alfanumérico Se utiliza sólo si es transacción de Debito Caja no debe formatear (ej: DDAAMM), simplemente debe ..."]
  c_31_3["-"]
  c_31_4["-"]
  c_32_0["`Separador`"]
  c_32_1["1"]
  c_32_2["*Valor ASCII*: `\"]
  c_32_3["` *Valor hexadecimal*: `0x7c`"]
  c_32_4["-"]
  c_33_0["Número de Cuenta"]
  c_33_1["19"]
  c_33_2["Valor alfanumérico Número de tarjeta enmascarado para incluir en el voucher"]
  c_33_3["-"]
  c_33_4["-"]
  c_34_0["`Separador`"]
  c_34_1["1"]
  c_34_2["*Valor ASCII*: `\"]
  c_34_3["` *Valor hexadecimal*: `0x7c`"]
  c_34_4["-"]
  c_35_0["Abreviación de la tarjeta"]
  c_35_1["2"]
  c_35_2["Valor alfanumérico Valor a imprimir en el voucher"]
  c_35_3["-"]
  c_35_4["-"]
  c_36_0["`Separador`"]
  c_36_1["1"]
  c_36_2["*Valor ASCII*: `\"]
  c_36_3["` *Valor hexadecimal*: `0x7c`"]
  c_36_4["-"]
  c_37_0["Fecha Transacción"]
  c_37_1["6"]
  c_37_2["Formato AAMMDD Valor a imprimir en el voucher"]
  c_37_3["-"]
  c_37_4["-"]
  c_38_0["`Separador`"]
  c_38_1["1"]
  c_38_2["*Valor ASCII*: `\"]
  c_38_3["` *Valor hexadecimal*: `0x7c`"]
  c_38_4["-"]
  c_39_0["Hora Transacción"]
  c_39_1["6"]
  c_39_2["Formato HHMMSS Valor a imprimir en el voucher"]
  c_39_3["-"]
  c_39_4["-"]
  c_40_0["`Separador`"]
  c_40_1["1"]
  c_40_2["*Valor ASCII*: `\"]
  c_40_3["` *Valor hexadecimal*: `0x7c`"]
  c_40_4["-"]
  c_41_0["Campo Impresión"]
  c_41_1["8192"]
  c_41_2["Campo depende si la caja requiere voucher formateado (máximo) En el comando 510 no se envía el voucher En el comando ..."]
  c_41_3["-"]
  c_41_4["-"]
  c_42_0["`Separador`"]
  c_42_1["1"]
  c_42_2["*Valor ASCII*: `\"]
  c_42_3["` *Valor hexadecimal*: `0x7c`"]
  c_42_4["-"]
  c_43_0["Transacción premiada"]
  c_43_1["1"]
  c_43_2["Valor numérico `1`: transacción premiada En este caso caja debe imprimir voucher PEL además del de venta `(vacío)` : ..."]
  c_43_3["-"]
  c_43_4["-"]
  c_44_0["`Separador`"]
  c_44_1["1"]
  c_44_2["*Valor ASCII*: `\"]
  c_44_3["` *Valor hexadecimal*: `0x7c`"]
  c_44_4["-"]
  c_45_0["Tipo promoción"]
  c_45_1["1"]
  c_45_2["Valor numérico `1`: Entrega Pto. de Venta `2`: Entrega Diferida `3`: Devolución al Tarjeta Habiente"]
  c_45_3["-"]
  c_45_4["-"]
  c_46_0["`Separador`"]
  c_46_1["1"]
  c_46_2["*Valor ASCII*: `\"]
  c_46_3["` *Valor hexadecimal*: `0x7c`"]
  c_46_4["-"]
  c_47_0["Código promoción"]
  c_47_1["8"]
  c_47_2["Valor alfanumérico Valor a imprimir en el voucher premiado"]
  c_47_3["-"]
  c_47_4["-"]
  c_48_0["`Separador`"]
  c_48_1["1"]
  c_48_2["*Valor ASCII*: `\"]
  c_48_3["` *Valor hexadecimal*: `0x7c`"]
  c_48_4["-"]
  c_49_0["Nombre promoción"]
  c_49_1["21"]
  c_49_2["Valor alfanumérico Valor a imprimir en el voucher de premio"]
  c_49_3["-"]
  c_49_4["-"]
  c_50_0["`Separador`"]
  c_50_1["1"]
  c_50_2["*Valor ASCII*: `\"]
  c_50_3["` *Valor hexadecimal*: `0x7c`"]
  c_50_4["-"]
  c_51_0["Glosa vale premio"]
  c_51_1["62"]
  c_51_2["Valor alfanumérico Valor a imprimir en el voucher de premio"]
  c_51_3["-"]
  c_51_4["-"]
  c_52_0["`Separador`"]
  c_52_1["1"]
  c_52_2["*Valor ASCII*: `\"]
  c_52_3["` *Valor hexadecimal*: `0x7c`"]
  c_52_4["-"]
  c_53_0["Texto vale premio"]
  c_53_1["27"]
  c_53_2["Valor alfanumérico Valor a imprimir en el voucher de premio"]
  c_53_3["-"]
  c_53_4["-"]
  c_54_0["`Separador`"]
  c_54_1["1"]
  c_54_2["*Valor ASCII*: `\"]
  c_54_3["` *Valor hexadecimal*: `0x7c`"]
  c_54_4["-"]
  c_55_0["Flag permite cuotas"]
  c_55_1["1"]
  c_55_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_55_3["0"]
  c_55_4["-"]
  c_56_0["`Separador`"]
  c_56_1["1"]
  c_56_2["*Valor ASCII*: `\"]
  c_56_3["` *Valor hexadecimal*: `0x7c`"]
  c_56_4["-"]
  c_57_0["Flag de gracia"]
  c_57_1["1"]
  c_57_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_57_3["0"]
  c_57_4["-"]
  c_58_0["`Separador`"]
  c_58_1["1"]
  c_58_2["*Valor ASCII*: `\"]
  c_58_3["` *Valor hexadecimal*: `0x7c`"]
  c_58_4["-"]
  c_59_0["Flag C2C"]
  c_59_1["1"]
  c_59_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_59_3["0"]
  c_59_4["-"]
  c_60_0["`Separador`"]
  c_60_1["1"]
  c_60_2["*Valor ASCII*: `\"]
  c_60_3["` *Valor hexadecimal*: `0x7c`"]
  c_60_4["-"]
  c_61_0["Flag C3C"]
  c_61_1["1"]
  c_61_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_61_3["0"]
  c_61_4["-"]
  c_62_0["`Separador`"]
  c_62_1["1"]
  c_62_2["*Valor ASCII*: `\"]
  c_62_3["` *Valor hexadecimal*: `0x7c`"]
  c_62_4["-"]
  c_63_0["Flag NCuotas"]
  c_63_1["1"]
  c_63_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_63_3["0"]
  c_63_4["-"]
  c_64_0["`Separador`"]
  c_64_1["1"]
  c_64_2["*Valor ASCII*: `\"]
  c_64_3["` *Valor hexadecimal*: `0x7c`"]
  c_64_4["-"]
  c_65_0["Flag máximo de cuotas"]
  c_65_1["2"]
  c_65_2["Valor numérico Campo informativo de la configuración del comercio"]
  c_65_3["0"]
  c_65_4["-"]
  c_66_0["`Separador`"]
  c_66_1["1"]
  c_66_2["*Valor ASCII*: `\"]
  c_66_3["` *Valor hexadecimal*: `0x7c`"]
  c_66_4["-"]
  c_67_0["Tipo de menú"]
  c_67_1["2"]
  c_67_2["Valor alfanumérico Indicador del tipo de menú por el cual se realizó la transacción `CR` : CRÉDITO `DB` : DÉBITO PREP..."]
  c_67_3["-"]
  c_67_4["-"]
  c_68_0["`Separador`"]
  c_68_1["1"]
  c_68_2["*Valor ASCII*: `\"]
  c_68_3["` *Valor hexadecimal*: `0x7c`"]
  c_68_4["-"]
  c_69_0["Indicador transacción con gracia"]
  c_69_1["1"]
  c_69_2["Valor numérico Indicador de modalidad de la transacción `0` transacción sin mes gracia `1` transacción con mes gracia"]
  c_69_3["-"]
  c_69_4["-"]
  c_70_0["`Separador`"]
  c_70_1["1"]
  c_70_2["*Valor ASCII*: `\"]
  c_70_3["` *Valor hexadecimal*: `0x7c`"]
  c_70_4["-"]
  c_71_0["Tipo cuotas"]
  c_71_1["1"]
  c_71_2["Valor numérico `0` Sin cuotas `1` Cuotas normales `3` C3C o C2C `4` CIC o N-cuotas"]
  c_71_3["-"]
  c_71_4["-"]
  c_72_0["`Separador`"]
  c_72_1["1"]
  c_72_2["*Valor ASCII*: `\"]
  c_72_3["` *Valor hexadecimal*: `0x7c`"]
  c_72_4["-"]
  c_73_0["Tasa aplicada"]
  c_73_1["4"]
  c_73_2["Valor numérico Solo se imprime en voucher si “Flag imprimir tasa = 1”"]
  c_73_3["-"]
  c_73_4["-"]
  c_74_0["`Separador`"]
  c_74_1["1"]
  c_74_2["*Valor ASCII*: `\"]
  c_74_3["` *Valor hexadecimal*: `0x7c`"]
  c_74_4["-"]
  c_75_0["Glosa tipo cuota"]
  c_75_1["30"]
  c_75_2["Valor alfanumérico Glosa a imprimir en voucher Si el campo informado viene vacío caja debe omitir la línea en el vouc..."]
  c_75_3["-"]
  c_75_4["-"]
  c_76_0["`Separador`"]
  c_76_1["1"]
  c_76_2["*Valor ASCII*: `\"]
  c_76_3["` *Valor hexadecimal*: `0x7c`"]
  c_76_4["-"]
  c_77_0["Glosa tipo cuota 2"]
  c_77_1["22"]
  c_77_2["Valor alfanumérico Glosa que se despliega en pinpad"]
  c_77_3["-"]
  c_77_4["-"]
  c_78_0["`Separador`"]
  c_78_1["1"]
  c_78_2["*Valor ASCII*: `\"]
  c_78_3["` *Valor hexadecimal*: `0x7c`"]
  c_78_4["-"]
  c_79_0["Glosa promoción"]
  c_79_1["10"]
  c_79_2["Valor alfanumérico Glosa que se despliega en pinpad"]
  c_79_3["-"]
  c_79_4["-"]
  c_80_0["`Separador`"]
  c_80_1["1"]
  c_80_2["*Valor ASCII*: `\"]
  c_80_3["` *Valor hexadecimal*: `0x7c`"]
  c_80_4["-"]
  c_81_0["Id promoción"]
  c_81_1["10"]
  c_81_2["Valor alfanumérico Glosa que se despliega en pinpad"]
  c_81_3["-"]
  c_81_4["-"]
  c_82_0["`Separador`"]
  c_82_1["1"]
  c_82_2["*Valor ASCII*: `\"]
  c_82_3["` *Valor hexadecimal*: `0x7c`"]
  c_82_4["-"]
  c_83_0["Flag imprimir tasa"]
  c_83_1["1"]
  c_83_2["Valor numérico `(vacío)` o `0` no imprime tasa aplicada `1` imprime tasa aplicada"]
  c_83_3["0"]
  c_83_4["-"]
  c_84_0["`Separador`"]
  c_84_1["1"]
  c_84_2["*Valor ASCII*: `\"]
  c_84_3["` *Valor hexadecimal*: `0x7c`"]
  c_84_4["-"]
  c_85_0["Periodo diferido"]
  c_85_1["3"]
  c_85_2["Valor numérico Periodo diferido seleccionado, valor a imprimir en voucher"]
  c_85_3["-"]
  c_85_4["-"]
  c_86_0["`Separador`"]
  c_86_1["1"]
  c_86_2["*Valor ASCII*: `\"]
  c_86_3["` *Valor hexadecimal*: `0x7c`"]
  c_86_4["-"]
  c_87_0["Diferido 1 periodo"]
  c_87_1["3"]
  c_87_2["Valor numérico No utilizado"]
  c_87_3["-"]
  c_87_4["-"]
  c_88_0["`Separador`"]
  c_88_1["1"]
  c_88_2["*Valor ASCII*: `\"]
  c_88_3["` *Valor hexadecimal*: `0x7c`"]
  c_88_4["-"]
  c_89_0["Diferido 1 valor tasa"]
  c_89_1["4"]
  c_89_2["Valor numérico No utilizado"]
  c_89_3["-"]
  c_89_4["-"]
  c_90_0["`Separador`"]
  c_90_1["1"]
  c_90_2["*Valor ASCII*: `\"]
  c_90_3["` *Valor hexadecimal*: `0x7c`"]
  c_90_4["-"]
  c_91_0["Diferido 1 valor cuota"]
  c_91_1["14"]
  c_91_2["Valor numérico No utilizado"]
  c_91_3["-"]
  c_91_4["-"]
  c_92_0["`Separador`"]
  c_92_1["1"]
  c_92_2["*Valor ASCII*: `\"]
  c_92_3["` *Valor hexadecimal*: `0x7c`"]
  c_92_4["-"]
  c_93_0["Diferido 2 periodo"]
  c_93_1["3"]
  c_93_2["Valor numérico No utilizado"]
  c_93_3["-"]
  c_93_4["-"]
  c_94_0["`Separador`"]
  c_94_1["1"]
  c_94_2["*Valor ASCII*: `\"]
  c_94_3["` *Valor hexadecimal*: `0x7c`"]
  c_94_4["-"]
  c_95_0["Diferido 2 valor tasa"]
  c_95_1["4"]
  c_95_2["Valor numérico No utilizado"]
  c_95_3["-"]
  c_95_4["-"]
  c_96_0["`Separador`"]
  c_96_1["1"]
  c_96_2["*Valor ASCII*: `\"]
  c_96_3["` *Valor hexadecimal*: `0x7c`"]
  c_96_4["-"]
  c_97_0["Diferido 2 valor cuota"]
  c_97_1["14"]
  c_97_2["Valor numérico No utilizado"]
  c_97_3["-"]
  c_97_4["-"]
  c_98_0["`Separador`"]
  c_98_1["1"]
  c_98_2["*Valor ASCII*: `\"]
  c_98_3["` *Valor hexadecimal*: `0x7c`"]
  c_98_4["-"]
  c_99_0["Diferido 3 periodo"]
  c_99_1["3"]
  c_99_2["Valor numérico No utilizado"]
  c_99_3["-"]
  c_99_4["-"]
  c_100_0["`Separador`"]
  c_100_1["1"]
  c_100_2["*Valor ASCII*: `\"]
  c_100_3["` *Valor hexadecimal*: `0x7c`"]
  c_100_4["-"]
  c_101_0["Diferido 3 valor tasa"]
  c_101_1["4"]
  c_101_2["Valor numérico No utilizado"]
  c_101_3["-"]
  c_101_4["-"]
  c_102_0["`Separador`"]
  c_102_1["1"]
  c_102_2["*Valor ASCII*: `\"]
  c_102_3["` *Valor hexadecimal*: `0x7c`"]
  c_102_4["-"]
  c_103_0["Diferido 3 valor cuota"]
  c_103_1["14"]
  c_103_2["Valor numérico No utilizado"]
  c_103_3["-"]
  c_103_4["-"]
  c_104_0["`Separador`"]
  c_104_1["1"]
  c_104_2["*Valor ASCII*: `\"]
  c_104_3["` *Valor hexadecimal*: `0x7c`"]
  c_104_4["-"]
  c_105_0["Número de secuencia transacción original"]
  c_105_1["9"]
  c_105_2["Valor alfanumérico (máximo) También conocido como número de operación original de la venta, No se está usando este ca..."]
  c_105_3["-"]
  c_105_4["-"]
  c_106_0["`Separador`"]
  c_106_1["1"]
  c_106_2["*Valor ASCII*: `\"]
  c_106_3["` *Valor hexadecimal*: `0x7c`"]
  c_106_4["-"]
  c_107_0["Código respuesta Transbank"]
  c_107_1["3"]
  c_107_2["Valor numérico Código de respuesta una vez finalizada la transacción. Se debe desplegar en el punto de venta. EJ: RES..."]
  c_107_3["-"]
  c_107_4["-"]
  c_108_0["`Separador`"]
  c_108_1["1"]
  c_108_2["*Valor ASCII*: `\"]
  c_108_3["` *Valor hexadecimal*: `0x7c`"]
  c_108_4["-"]
  c_109_0["Glosa respuesta Transbank"]
  c_109_1["48"]
  c_109_2["Valor alfanumérico (máximo) Glosa que despliega el pinpad una vez finalizada la transacción. Se debe desplegar en el ..."]
  c_109_3["-"]
  c_109_4["-"]
  c_110_0["`Separador`"]
  c_110_1["1"]
  c_110_2["*Valor ASCII*: `\"]
  c_110_3["` *Valor hexadecimal*: `0x7c`"]
  c_110_4["-"]
  c_111_0["Flag transacción con PIN"]
  c_111_1["1"]
  c_111_2["Valor alfanumérico Y: Transacción autentificada con PIN N: Transacción autentificada por firma"]
  c_111_3["-"]
  c_111_4["-"]
  c_112_0["`Separador`"]
  c_112_1["1"]
  c_112_2["*Valor ASCII*: `\"]
  c_112_3["` *Valor hexadecimal*: `0x7c`"]
  c_112_4["-"]
  c_113_0["Nombre tarjetahabiente"]
  c_113_1["26"]
  c_113_2["Valor alfanumérico Sólo imprimir si “Flag tipo voucher = 1, 2 ó 3”"]
  c_113_3["-"]
  c_113_4["-"]
  c_114_0["`Separador`"]
  c_114_1["1"]
  c_114_2["*Valor ASCII*: `\"]
  c_114_3["` *Valor hexadecimal*: `0x7c`"]
  c_114_4["-"]
  c_115_0["Flag tipo voucher"]
  c_115_1["1"]
  c_115_2["Valor numérico Según el número recibido se debe imprimir voucher con o sin firma: `0` = Sin firma `1` o `2` o `3` = c..."]
  c_115_3["-"]
  c_115_4["-"]
  c_116_0["`Separador`"]
  c_116_1["1"]
  c_116_2["*Valor ASCII*: `\"]
  c_116_3["` *Valor hexadecimal*: `0x7c`"]
  c_116_4["-"]
  c_117_0["Flag modalidad cuotas"]
  c_117_1["1"]
  c_117_2["Valor alfanumérico `0`: Modalidad 3.1 (No utilizado) 1: Modalidad cuotas 4.0"]
  c_117_3["1"]
  c_117_4["-"]
  c_118_0["`Separador`"]
  c_118_1["1"]
  c_118_2["*Valor ASCII*: `\"]
  c_118_3["` *Valor hexadecimal*: `0x7c`"]
  c_118_4["-"]
  c_119_0["Glosa transacción afecta a ahorro"]
  c_119_1["40"]
  c_119_2["Valor alfanumérico (máximo) Se debe imprimir en el voucher cuando sea distinta de vacío Campo 9, subcampo D"]
  c_119_3["-"]
  c_119_4["-"]
  c_120_0["`Separador`"]
  c_120_1["1"]
  c_120_2["*Valor ASCII*: `\"]
  c_120_3["` *Valor hexadecimal*: `0x7c`"]
  c_120_4["-"]
  c_121_0["Número de secuencia"]
  c_121_1["9"]
  c_121_2["Valor numérico No se está usando este campo, este no se imprime También conocido como número de operación"]
  c_121_3["-"]
  c_121_4["-"]
  c_122_0["`Separador`"]
  c_122_1["1"]
  c_122_2["*Valor ASCII*: `\"]
  c_122_3["` *Valor hexadecimal*: `0x7c`"]
  c_122_4["-"]
  c_123_0["Flag mensaje terminal"]
  c_123_1["1"]
  c_123_2["Valor alfanumérico Y: El mensaje es terminal y NO se debe enviar el mensaje SPDH de respuesta N: Se debe enviar el me..."]
  c_123_3["-"]
  c_123_4["-"]
  c_124_0["`Separador`"]
  c_124_1["1"]
  c_124_2["*Valor ASCII*: `\"]
  c_124_3["` *Valor hexadecimal*: `0x7c`"]
  c_124_4["-"]
  c_125_0["Largo mensaje"]
  c_125_1["4"]
  c_125_2["Valor numérico"]
  c_125_3["-"]
  c_125_4["-"]
  c_126_0["`Separador`"]
  c_126_1["1"]
  c_126_2["*Valor ASCII*: `\"]
  c_126_3["` *Valor hexadecimal*: `0x7c`"]
  c_126_4["-"]
  c_127_0["Mensaje SPDH Venta/Reversa"]
  c_127_1["2048"]
  c_127_2["Valor alfanumérico (máximo)"]
  c_127_3["-"]
  c_127_4["-"]
  c_128_0["`Separador`"]
  c_128_1["1"]
  c_128_2["*Valor ASCII*: `\"]
  c_128_3["` *Valor hexadecimal*: `0x7c`"]
  c_128_4["-"]
  c_129_0["Propina"]
  c_129_1["18"]
  c_129_2["Valor numérico Monto Propina o Donación"]
  c_129_3["-"]
  c_129_4["-"]
  c_130_0["`Separador`"]
  c_130_1["1"]
  c_130_2["*Valor ASCII*: `\"]
  c_130_3["` *Valor hexadecimal*: `0x7c`"]
  c_130_4["-"]
  c_131_0["Voucher de Rechazo"]
  c_131_1["1024"]
  c_131_2["Valor numérico Cuando transacción es declinada por EMV se debe imprimir un voucher especial. Si este campo viene vací..."]
  c_131_3["-"]
  c_131_4["-"]
  c_132_0["`Separador`"]
  c_132_1["1"]
  c_132_2["*Valor ASCII*: `\"]
  c_132_3["` *Valor hexadecimal*: `0x7c`"]
  c_132_4["-"]
  c_133_0["Voucher PEL"]
  c_133_1["1024"]
  c_133_2["Valor alfanumérico Voucher de PEL si viene la caja debe imprimirlo, solo una vez junto al voucher de venta No se debe..."]
  c_133_3["-"]
  c_133_4["-"]
  c_134_0["`Separador`"]
  c_134_1["1"]
  c_134_2["*Valor ASCII*: `\"]
  c_134_3["` *Valor hexadecimal*: `0x7c`"]
  c_134_4["-"]
  c_135_0["LABEL - EMV"]
  c_135_1["32"]
  c_135_2["Valor alfanumérico Si el campo viene con datos caja debe incluirlo en el voucher en la posición indicada"]
  c_135_3["-"]
  c_135_4["-"]
  c_136_0["`Separador`"]
  c_136_1["1"]
  c_136_2["*Valor ASCII*: `\"]
  c_136_3["` *Valor hexadecimal*: `0x7c`"]
  c_136_4["-"]
  c_137_0["RID - EMV"]
  c_137_1["32"]
  c_137_2["Valor alfanumérico Si el campo viene con datos caja debe incluirlo en el voucher en la posición indicada"]
  c_137_3["-"]
  c_137_4["-"]
  c_138_0["`Separador`"]
  c_138_1["1"]
  c_138_2["*Valor ASCII*: `\"]
  c_138_3["` *Valor hexadecimal*: `0x7c`"]
  c_138_4["-"]
  c_139_0["Modelo pinpad"]
  c_139_1["6"]
  c_139_2["Valor numérico Caja debe incluirlo en el voucher ejemplo: VX805 Campo obligatorio"]
  c_139_3["-"]
  c_139_4["-"]
  c_140_0["`Separador`"]
  c_140_1["1"]
  c_140_2["*Valor ASCII*: `\"]
  c_140_3["` *Valor hexadecimal*: `0x7c`"]
  c_140_4["-"]
  c_141_0["Versión de pinpad"]
  c_141_1["6"]
  c_141_2["Valor numérico Caja debe incluirlo en el voucher ejemplo: 12.34A Campo obligatorio"]
  c_141_3["-"]
  c_141_4["-"]
  c_142_0["`Separador`"]
  c_142_1["1"]
  c_142_2["*Valor ASCII*: `\"]
  c_142_3["` *Valor hexadecimal*: `0x7c`"]
  c_142_4["-"]
  c_143_0["Saldo Prepago"]
  c_143_1["40"]
  c_143_2["Valor alfanumérico (máximo) Indica el saldo de una tarjeta de prepago la cual se debe imprimir en voucher cuando es v..."]
  c_143_3["-"]
  c_143_4["-"]
  c_144_0["`Separador`"]
  c_144_1["1"]
  c_144_2["*Valor ASCII*: `\"]
  c_144_3["` *Valor hexadecimal*: `0x7c`"]
  c_144_4["-"]
  c_145_0["``"]
  c_145_1["1"]
  c_145_2["Indica Fin de comando Valor Hexa 0x03"]
  c_145_3["ETX"]
  c_145_4["-"]
  c_146_0["``"]
  c_146_1["1"]
  c_146_2["Byte resultado de la operación XOR del mensaje"]
  c_146_3["-"]
  c_146_4["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |  |
|---|---|---|---|---|
|  | 1 | Indica inicio de comando Valor Hexa 0x02 | STX |  |
| Comando | 4 | Valor 0570 | 570 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código Respuesta PinPad | 2 | "Valor numérico     En caso de rechazo se debe desplegar en el punto de venta:     RECHAZO PINPAD -  :      De acuerdo a Tabla de códigos de respuesta de comandos" |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Indicador de contexto | 16 | Valor alfanumérico     Id entregado por el pinpad por cada transacción |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código de comercio | 12 | Valor numérico      Código del comercio entregado por TBK y configurado en la caja, se imprime en voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Terminal ID | 16 | Valor Alfanumérico     Dirección lógica entregada por TBK y configurada en la caja, se imprime en voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Número Ticket/Boleta | 20 | Valor alfanumérico     Campo opcional, si viene se imprime en voucher si no viene se omite el campo |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Empleado | 4 | Valor alfanumérico     Campo opcional, si viene se imprime en voucher si no viene se omite el campo |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código Autorización | 8 | Valor Alfanumérico (máximo)     Código de autorización de la transacción enviado por TBK ejemplo:  `` [AB 12 C3] ``     Se imprime lo que viene en el voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Monto | 18 | Valor numérico (máximo)     Monto total autorizado (incluye el monto de la venta, propina, vuelto y donación según sea el caso)     Se imprime en voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Monto vuelto | 18 | Valor numérico (máximo)     Vuelto seleccionado por cliente, solo aplica en débito     Se imprime en voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Numero de Cuotas | 2 | Valor numérico     Cantidad de cuotas de la transacción (para ventas sin cuotas se informa “00”)     Se imprime en voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Monto Cuota | 14 | Valor numérico     Si el monto informado es vacío  o `0` caja debe omitir la línea completa en el voucher.     Se imprime en voucher si viene el campo |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Últimos 4 Dígitos Tarjeta | 4 | Valor Numérico     No se imprime |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Número Operación | 9 | Correlativo de transacción del terminal     También conocido como número de secuencia este campo se debe imprimir en voucher de venta y anulación. |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa Tipo de Tarjeta | 7 | Valor alfanumérico (máximo)     Valor de glosa en Tabla tipo de tarjeta |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Fecha Contable | 6 | Valor alfanumérico     Se utiliza sólo si es transacción de Debito     Caja no debe formatear (ej: DDAAMM), simplemente debe transferir el valor al voucher (XX/XX/XX) |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Número de Cuenta | 19 | Valor alfanumérico     Número de tarjeta enmascarado para incluir en el voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Abreviación de la tarjeta | 2 | Valor alfanumérico     Valor a imprimir en el voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Fecha Transacción | 6 | Formato AAMMDD     Valor a imprimir en el voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Hora Transacción | 6 | Formato HHMMSS     Valor a imprimir en el voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Campo Impresión | 8192 | Campo depende si la caja requiere voucher formateado (máximo)     En el comando 510 no se envía el voucher     En el comando 550 se envía voucher siempre |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Transacción premiada | 1 | Valor numérico     `1`: transacción premiada     En este caso caja debe imprimir voucher PEL además del de venta     `[vacío]`  : transacción sin premio |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Tipo promoción | 1 | Valor numérico     `1`: Entrega Pto. de Venta     `2`: Entrega Diferida     `3`: Devolución al Tarjeta Habiente |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código promoción | 8 | Valor alfanumérico     Valor a imprimir en el voucher premiado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Nombre promoción | 21 | Valor alfanumérico     Valor a imprimir en el voucher de premio |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa vale premio | 62 | Valor alfanumérico     Valor a imprimir en el voucher de premio |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Texto vale premio | 27 | Valor alfanumérico     Valor a imprimir en el voucher de premio |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag permite cuotas | 1 | Valor numérico     Campo informativo de la configuración del comercio | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag de gracia | 1 | Valor numérico     Campo informativo de la configuración del comercio | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag C2C | 1 | Valor numérico     Campo informativo de la configuración del comercio | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag C3C | 1 | Valor numérico     Campo informativo de la configuración del comercio | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag NCuotas | 1 | Valor numérico     Campo informativo de la configuración del comercio | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag máximo de cuotas | 2 | Valor numérico     Campo informativo de la configuración del comercio | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Tipo de menú | 2 | Valor alfanumérico     Indicador del tipo de menú por el cual se realizó la transacción     `CR` : CRÉDITO     `DB` : DÉBITO PREPAGO     `NB` : NO BANCARIA     Valor de tipo en Tabla tipo de tarjeta     Una venta hecha como débito puede ser autorizada como prepago |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Indicador transacción con gracia | 1 | Valor numérico     Indicador de modalidad de la transacción     `0` transacción sin mes gracia     `1` transacción con mes gracia |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Tipo cuotas | 1 | Valor numérico     `0` Sin cuotas     `1` Cuotas normales     `3` C3C o C2C     `4` CIC o N-cuotas |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Tasa aplicada | 4 | Valor numérico     Solo se imprime en voucher si “Flag imprimir tasa = 1” |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa tipo cuota | 30 | Valor alfanumérico     Glosa a imprimir en voucher     Si el campo informado viene vacío   caja debe omitir la línea en el voucher. |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa tipo cuota 2 | 22 | Valor alfanumérico     Glosa que se despliega en pinpad |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa promoción | 10 | Valor alfanumérico     Glosa que se despliega en pinpad |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Id promoción | 10 | Valor alfanumérico     Glosa que se despliega en pinpad |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag imprimir tasa | 1 | Valor numérico     `[vacío]` o `0` no imprime tasa aplicada     `1` imprime tasa aplicada | 0 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Periodo diferido | 3 | Valor numérico     Periodo diferido seleccionado, valor a imprimir en voucher |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 1 periodo | 3 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 1 valor tasa | 4 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 1 valor cuota | 14 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 2 periodo | 3 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 2 valor tasa | 4 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 2 valor cuota | 14 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 3 periodo | 3 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 3 valor tasa | 4 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Diferido 3 valor cuota | 14 | Valor numérico     No utilizado |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Número de secuencia transacción original | 9 | Valor alfanumérico (máximo)     También conocido como número de operación original de la venta, No se está usando este campo, no se imprime |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código respuesta Transbank | 3 | Valor numérico     Código de respuesta una vez finalizada la transacción. Se debe desplegar en el punto de venta.     EJ: RESPUESTA TRANSBANK -  : |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa respuesta Transbank | 48 | Valor alfanumérico (máximo)     Glosa que despliega el pinpad una vez finalizada la transacción. Se debe desplegar en el punto de venta.     EJ: RESPUESTA TRANSBANK -  : |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag transacción con PIN | 1 | Valor alfanumérico     Y: Transacción autentificada con PIN     N: Transacción autentificada por firma |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Nombre tarjetahabiente | 26 | Valor alfanumérico     Sólo imprimir si “Flag tipo voucher = 1, 2 ó 3” |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag tipo voucher | 1 | Valor numérico     Según el número recibido se debe imprimir voucher con o sin firma:     `0` = Sin firma     `1` o `2` o `3` = con firma          Cabeceras de los voucher:     Para ventas con crédito:     “VENTA CREDITO”     Para ventas con débito (siempre sin firma):     “VENTA DEBITO”     Para ventas con no bancaria:     “VENTA NO BANCARIA”     Para ventas con prepago (sin firma):     “VENTA PREPAGO”     Para anulaciones con crédito (sin firma):     “ANULACION CREDITO”     Para anulaciones con no bancaria (sin firma):     “ANULACION NO BANCARIA” |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag modalidad cuotas | 1 | Valor alfanumérico     `0`: Modalidad 3.1 (No utilizado)     1: Modalidad cuotas 4.0 | 1 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa transacción afecta a ahorro | 40 | Valor alfanumérico (máximo)     Se debe imprimir en el voucher cuando sea distinta de vacío     Campo 9, subcampo D |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Número de secuencia | 9 | Valor numérico     No se está usando este campo, este no se imprime     También conocido como número de operación |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Flag mensaje terminal | 1 | Valor alfanumérico     Y: El mensaje es terminal y NO se debe enviar el mensaje SPDH de respuesta     N: Se debe enviar el mensaje SPDH de respuesta |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Largo mensaje | 4 | Valor numérico |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Mensaje SPDH Venta/Reversa | 2048 | Valor alfanumérico (máximo) |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Propina | 18 | Valor numérico     Monto Propina o Donación |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Voucher de Rechazo | 1024 | Valor numérico     Cuando transacción es declinada por EMV se debe imprimir un voucher especial.     Si este campo viene vacío no se imprime, si viene con dato se imprime     Este voucher se imprime solo, sin voucher de venta |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Voucher PEL | 1024 | Valor alfanumérico     Voucher de PEL si viene la caja debe imprimirlo, solo una vez junto al voucher de venta     No se debe imprimir en duplicado     Este voucher se imprime junto al de venta |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| LABEL - EMV | 32 | Valor alfanumérico     Si el campo viene con datos caja debe incluirlo en el voucher en la posición indicada |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| RID - EMV | 32 | Valor alfanumérico     Si el campo viene con datos caja debe incluirlo en el voucher en la posición indicada |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Modelo pinpad | 6 | Valor numérico     Caja debe incluirlo en el voucher ejemplo:     VX805     Campo obligatorio |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Versión de pinpad | 6 | Valor numérico     Caja debe incluirlo en el voucher ejemplo:     12.34A     Campo obligatorio |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Saldo Prepago | 40 | Valor alfanumérico (máximo)     Indica el saldo de una tarjeta de prepago la cual se debe imprimir en voucher cuando es venta de prepago y cuando viene el saldo.     Nota: El Pinpad agrega esa glosa al voucher tal como viene en la mensajería. |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| `<ETX>` | 1 | Indica Fin de comando Valor Hexa 0x03 | ETX |  |
| `<LRC>` | 1 | Byte resultado de la operación XOR del mensaje |  |  |


### 0600 - Solicitud comando Cierre batch <a id="0600---solicitud-comando-cierre-batch"></a>

Igual al Retail estándar vx805
### 0700 - Validación comando Cierre batch <a id="0700---validacion-comando-cierre-batch"></a>

Igual al Retail estándar vx805
### 1100 - Comando despliegue mensaje <a id="1100---comando-despliegue-mensaje"></a>

Con este comando la caja puede mostrar en pantalla del pinpad algunos mensajes predefinidos.
**Requerimiento**
```mermaid
block-beta
columns 5
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  h_4["<b>-</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["-"]
  c_0_4["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 1100"]
  c_1_3["-"]
  c_1_4["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_2_4["-"]
  c_3_0["Código mensaje"]
  c_3_1["4"]
  c_3_2["Valor Numérico Revisar: Tabla de código de mensajes"]
  c_3_3["-"]
  c_3_4["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_4_4["-"]
  c_5_0["Timeout mensaje"]
  c_5_1["2"]
  c_5_2["Valor Numérico (00 -\> 09)"]
  c_5_3["-"]
  c_5_4["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_6_4["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |  |
|---|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999)     Indicando el largo del mensaje, sin incluir estos 4 bytes |  |  |
| Comando | 4 | Valor 1100 |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código mensaje | 4 | Valor Numérico Revisar: Tabla de código de mensajes |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Timeout mensaje | 2 | Valor Numérico (00 -\> 09) |  |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor 1110"]
  c_1_3["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código respuesta"]
  c_3_1["2"]
  c_3_2["Valor numérico De acuerdo a Tabla de códigos de respuesta de comandos"]
  c_3_3["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes |  |
| Comando | 4 | Valor 1110 |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código respuesta | 2 | Valor numérico  De acuerdo a Tabla de códigos de respuesta de comandos |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### CONN - Comando Conexión PINPAD – Caja <a id="conn---comando-conexion-pinpad--caja"></a>

Comando enviado desde el PINPAD a la Caja de modo de establecer la conexión. La caja debe abrir un puerto de conexión el cual no debe ser cerrado en ningún momento.w
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘CONN’"]
  c_1_3["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Número Serial"]
  c_3_1["15"]
  c_3_2["Valor alfanumérico Número serial del PINPAD"]
  c_3_3["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Data"]
  c_5_1["20"]
  c_5_2["Valor alfanumérico (TRANSBANK VER. 4.01A) Identificador de la aplicación más la versión de la aplicación"]
  c_5_3["Obligatorio"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes |  |
| Comando | 4 | Valor ‘CONN’ |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número Serial | 15 | Valor alfanumérico Número serial del PINPAD |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Data | 20 | Valor alfanumérico (TRANSBANK VER. 4.01A) Identificador de la aplicación más la versión de la aplicación | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 5
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  h_4["<b>-</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_0_4["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘CONN’"]
  c_1_3["Obligatorio"]
  c_1_4["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_2_4["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: Prompt de inicio) (01: Glosa de rechazo)"]
  c_3_3["Obligatorio"]
  c_3_4["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_4_4["-"]
  c_5_0["Número de Líneas"]
  c_5_1["2"]
  c_5_2["Valor numérico (00 -\> 99) Cantidad de líneas de glosas a desplegar."]
  c_5_3["Obligatorio"]
  c_5_4["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_6_4["-"]
  c_7_0["Glosa"]
  c_7_1["16"]
  c_7_2["Valor alfanumérico Glosa descripción de error."]
  c_7_3["Opcional"]
  c_7_4["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
  c_8_4["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |  |
|---|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |  |
| Comando | 4 | Valor ‘CONN’ | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Código Retorno | 2 | Valor numérico (00: Prompt de inicio) (01: Glosa de rechazo) | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Número de Líneas | 2 | Valor numérico (00 -\> 99) Cantidad de líneas de glosas a desplegar. | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa | 16 | Valor alfanumérico Glosa descripción de error. | Opcional |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |


### ECHO - Comando Echo Caja – PINPAD <a id="echo---comando-echo-caja--pinpad"></a>

Comando que permite a la Caja verificar que el PINPAD se encuentra conectado, identificarlo por su número de serie y versión de aplicación.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘ECHO’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘ECHO’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘ECHO’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: OK, Prompt de inicio) (01: NOK, Glosa de rechazo)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Número Serial"]
  c_5_1["15"]
  c_5_2["Valor alfanumérico Número serial del PINPAD"]
  c_5_3["Obligatorio"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_7_0["Data"]
  c_7_1["20"]
  c_7_2["Valor alfanumérico (TRANSBANK VER. 4.01A) Identificador de la aplicación más la versión de la aplicación"]
  c_7_3["Obligatorio"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘ECHO’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: OK, Prompt de inicio) (01: NOK, Glosa de rechazo) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Número Serial | 15 | Valor alfanumérico Número serial del PINPAD | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Data | 20 | Valor alfanumérico (TRANSBANK VER. 4.01A) Identificador de la aplicación más la versión de la aplicación | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### ISES - Comando Inicio de Sesión Caja- PINPAD <a id="ises---comando-inicio-de-sesion-caja--pinpad"></a>

Este comando permite abrir una sesión con el PINPAD desde la Caja.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘ISES’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘ISES’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘ISES’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: OK) (Otro: Error)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Batería"]
  c_5_1["3"]
  c_5_2["Valor numérico (000 -\> 100) Porcentaje de carga de batería."]
  c_5_3["Obligatorio"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘ISES’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: OK) (Otro: Error) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Batería | 3 | Valor numérico (000 -\> 100) Porcentaje de carga de batería. | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### FSES - Comando Fin de Sesión Caja – PINPAD <a id="fses---comando-fin-de-sesion-caja--pinpad"></a>

Este comando permite cerrar una sesión con el PINPAD desde la Caja.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘FSES’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘FSES’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘FSES’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: OK) (Otro: Error)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘FSES’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: OK) (Otro: Error) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### VOUC - Comando Solicitud Impresión Voucher Caja – PINPAD <a id="vouc---comando-solicitud-impresion-voucher-caja--pinpad"></a>

**Requerimiento**
```mermaid
block-beta
columns 5
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  h_4["<b>-</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_0_4["-"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘VOUC’"]
  c_1_3["Obligatorio"]
  c_1_4["-"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_2_4["-"]
  c_3_0["Time Out"]
  c_3_1["5"]
  c_3_2["Valor numérico (00000 -\> 99999) Timeout del comando en milisegundos."]
  c_3_3["Obligatorio"]
  c_3_4["-"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_4_4["-"]
  c_5_0["Glosa 1"]
  c_5_1["16"]
  c_5_2["Valor alfanumérico Glosa a desplegar primera línea en pantalla."]
  c_5_3["Obligatorio"]
  c_5_4["-"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_6_4["-"]
  c_7_0["Glosa 2"]
  c_7_1["16"]
  c_7_2["Valor alfanumérico Glosa a desplegar segunda línea en pantalla."]
  c_7_3["Obligatorio"]
  c_7_4["-"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
  c_8_4["-"]
  c_9_0["Voucher a Imprimir"]
  c_9_1["4000"]
  c_9_2["Valor alfanumérico Voucher separado por “\\n” para nueva línea, “\\c” para corte de voucher"]
  c_9_3["Obligatorio"]
  c_9_4["-"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_10_3["-"]
  c_10_4["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |  |
|---|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |  |
| Comando | 4 | Valor ‘VOUC’ | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Time Out | 5 | Valor numérico (00000 -\> 99999) Timeout del comando en milisegundos. | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa 1 | 16 | Valor alfanumérico Glosa a desplegar primera línea en pantalla. | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Glosa 2 | 16 | Valor alfanumérico Glosa a desplegar segunda línea en pantalla. | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |
| Voucher a Imprimir | 4000 | Valor alfanumérico Voucher separado por “\\n” para nueva línea, “\\c” para corte de voucher | Obligatorio |  |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘VOUC’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: Impresión OK) (01: Error en la impresión)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘VOUC’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: Impresión OK) (01: Error en la impresión) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### REIM - Comando Solicitud Reimpresión Último Voucher PINPAD – Caja <a id="reim---comando-solicitud-reimpresion-ultimo-voucher-pinpad--caja"></a>

Comando enviado desde el PINPAD a la Caja de modo de que la caja envíe al PINPAD el Voucher de la última venta. Para enviar este comando se debe presionar en el PINPAD `` [ENTER] + [5] ``
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘REIM’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘REIM’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘REIM’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: Recibido OK) (01: No existe impresión disponible)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
  c_5_0["Time Out"]
  c_5_1["5"]
  c_5_2["Valor numérico (00000 -\> 99999) Timeout del comando en milisegundos."]
  c_5_3["Obligatorio"]
  c_6_0["`Separador`"]
  c_6_1["1"]
  c_6_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_6_3["-"]
  c_7_0["Glosa 1"]
  c_7_1["16"]
  c_7_2["Valor alfanumérico Glosa a desplegar primera línea en pantalla."]
  c_7_3["Obligatorio"]
  c_8_0["`Separador`"]
  c_8_1["1"]
  c_8_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_8_3["-"]
  c_9_0["Glosa 2"]
  c_9_1["16"]
  c_9_2["Valor alfanumérico Glosa a desplegar segunda línea en pantalla."]
  c_9_3["Obligatorio"]
  c_10_0["`Separador`"]
  c_10_1["1"]
  c_10_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_10_3["-"]
  c_11_0["Voucher a Imprimir"]
  c_11_1["4000"]
  c_11_2["Valor alfanumérico Voucher separado por `\n` para nueva línea, `\c` para corte de voucher"]
  c_11_3["Obligatorio"]
  c_12_0["`Separador`"]
  c_12_1["1"]
  c_12_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_12_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘REIM’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: Recibido OK) (01: No existe impresión disponible) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Time Out | 5 | Valor numérico (00000 -\> 99999) Timeout del comando en milisegundos. | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa 1 | 16 | Valor alfanumérico Glosa a desplegar primera línea en pantalla. | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Glosa 2 | 16 | Valor alfanumérico Glosa a desplegar segunda línea en pantalla. | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Voucher a Imprimir | 4000 | Valor alfanumérico Voucher separado por `\n` para nueva línea, `\c` para corte de voucher | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### REST - Comando Reset Socket Caja – PINPAD <a id="rest---comando-reset-socket-caja--pinpad"></a>

Comando permite a la Caja realizar un reset al socket del PINPAD.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘REST’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘REST’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘REST’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: Recibido OK) (01: Error Mensaje)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘REST’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: Recibido OK) (01: Error Mensaje) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### LKEY - Comando Carga de Llave PINPAD – Caja <a id="lkey---comando-carga-de-llave-pinpad--caja"></a>

Comando ejecutado a través del menú del PINPAD, el cual permite solicitar a la caja una ‘Carga de llaves’ a la Caja. La transacción de carga de llaves debe ser construida tal como lo define el manual de “Especificaciones Técnicas”.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘LKEY’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘LKEY’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘LKEY’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: Recibido OK) (01: Error en carga de llaves)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘LKEY’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: Recibido OK) (01: Error en carga de llaves) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


### 0000 - Comando TEST PINPAD – Caja <a id="0000---comando-test-pinpad--caja"></a>

Comando enviado desde el PINPAD hacia la Caja para mantener el socket abierto.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["Comando"]
  c_0_1["4"]
  c_0_2["Valor ‘0000’"]
  c_0_3["Obligatorio"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| Comando | 4 | Valor ‘0000’ | Obligatorio |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["Comando"]
  c_0_1["4"]
  c_0_2["Valor ‘0000’"]
  c_0_3["Obligatorio"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| Comando | 4 | Valor ‘0000’ | Obligatorio |


### CLSB - Comando Cierre Batch PINPAD – Caja <a id="clsb---comando-cierre-batch-pinpad--caja"></a>

Comando ejecutado a través del menú del PINPAD, el cual permite indicar a la caja el envío de una solicitud de ‘Cierre batch’.
**Requerimiento**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘CLSB’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘CLSB’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


**Respuesta**
```mermaid
block-beta
columns 4
  h_0["<b>DATO</b>"]
  h_1["<b>LARGO</b>"]
  h_2["<b>COMENTARIO</b>"]
  h_3["<b>VALOR POR DEFECTO</b>"]
  c_0_0["LARGO\_DATA"]
  c_0_1["4"]
  c_0_2["Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes"]
  c_0_3["Obligatorio"]
  c_1_0["Comando"]
  c_1_1["4"]
  c_1_2["Valor ‘CLSB’"]
  c_1_3["Obligatorio"]
  c_2_0["`Separador`"]
  c_2_1["1"]
  c_2_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_2_3["-"]
  c_3_0["Código Retorno"]
  c_3_1["2"]
  c_3_2["Valor numérico (00: Recibido OK) (Otro: Error)"]
  c_3_3["Obligatorio"]
  c_4_0["`Separador`"]
  c_4_1["1"]
  c_4_2["*Valor ASCII*: `\|` *Valor hexadecimal*: `0x7c`"]
  c_4_3["-"]
```

| DATO | LARGO | COMENTARIO | VALOR POR DEFECTO |
|---|---|---|---|
| LARGO\_DATA | 4 | Valor numérico (0000 -\> 9999) Indicando el largo del mensaje, sin incluir estos 4 bytes | Obligatorio |
| Comando | 4 | Valor ‘CLSB’ | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |
| Código Retorno | 2 | Valor numérico (00: Recibido OK) (Otro: Error) | Obligatorio |
| `Separador` | 1 | *Valor ASCII*: `\ | `    *Valor hexadecimal*: `0x7c` |  |


## Otros datos <a id="otros-datos"></a>

### Tabla de marcas de tajetas <a id="tabla-de-marcas-de-tajetas"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Nombre</b>"]
  h_1["<b>Abreviación</b>"]
  c_0_0["VISA"]
  c_0_1["VI"]
  c_1_0["MASTERCARD"]
  c_1_1["MC"]
  c_2_0["DINERS"]
  c_2_1["DC"]
  c_3_0["AMEX"]
  c_3_1["AX"]
  c_4_0["MAGNA"]
  c_4_1["MG"]
  c_5_0["PRESTO"]
  c_5_1["TP"]
  c_6_0["MAS"]
  c_6_1["TM"]
  c_7_0["CMR"]
  c_7_1["TC"]
  c_8_0["RIPLEY"]
  c_8_1["TR"]
  c_9_0["MAESTRO"]
  c_9_1["MT"]
  c_10_0["ELECTRON"]
  c_10_1["EL"]
  c_11_0["DEBITO"]
  c_11_1["DB"]
```

| Nombre | Abreviación |
|---|---|
| VISA | VI |
| MASTERCARD | MC |
| DINERS | DC |
| AMEX | AX |
| MAGNA | MG |
| PRESTO | TP |
| MAS | TM |
| CMR | TC |
| RIPLEY | TR |
| MAESTRO | MT |
| ELECTRON | EL |
| DEBITO | DB |


### Tabla de tipo de tarjeta <a id="tabla-de-tipo-de-tarjeta"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Código</b>"]
  h_1["<b>Glosa</b>"]
  c_0_0["CR"]
  c_0_1["CREDITO"]
  c_1_0["DB"]
  c_1_1["DEBITO"]
  c_2_0["NB"]
  c_2_1["NO BANCARIA"]
  c_3_0["Null (vacío)"]
  c_3_1["Se despliega Menú en PINPAD."]
```

| Código | Glosa |
|---|---|
| CR | CREDITO |
| DB | DEBITO |
| NB | NO BANCARIA |
| Null (vacío) | Se despliega Menú en PINPAD. |


### Tabla de códigos de respuesta de comandos <a id="tabla-de-codigos-de-respuesta-de-comandos"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Código de respuesta</b>"]
  h_1["<b>Glosa</b>"]
  c_0_0["00"]
  c_0_1["RESPUESTA OK"]
  c_1_0["84"]
  c_1_1["NO EXISTE CODIGO DE MENSAJE"]
  c_2_0["86"]
  c_2_1["ERROR DE LECTURA."]
  c_3_0["87"]
  c_3_1["PINPAD SIN MASTER KEY"]
  c_4_0["89"]
  c_4_1["TRANSACCIÓN DECLINADA POR LA TARJETA CHIP"]
  c_5_0["90"]
  c_5_1["TARJETA NO PERMITIDA PARA EL MODO SELECCIONADO"]
  c_6_0["91"]
  c_6_1["ERROR CANTIDAD DE CUOTAS"]
  c_7_0["92"]
  c_7_1["NO COINCIDE CON TARJETA DE PRIMER “TAPEO”"]
  c_8_0["93"]
  c_8_1["ERROR DE MONTO MÍNIMO"]
  c_9_0["94"]
  c_9_1["ERROR DE VALIDACIÓN MONTO VUELTO"]
  c_10_0["95"]
  c_10_1["ERROR ID DE CONTEXTO"]
  c_11_0["96"]
  c_11_1["NO COINCIDE LOS 4 ULTIMOS DIGITOS"]
  c_12_0["97"]
  c_12_1["LA TRANSACCIÓN NO PERMITE REVERSA"]
  c_13_0["98"]
  c_13_1["ERROR DE FORMATO DEL MENSAJE"]
  c_14_0["99"]
  c_14_1["CANCELACIÓN DEL COMANDO A TRAVÉS DE LA TECLA `(CANCEL)` / TIMEOUT"]
```

| Código de respuesta | Glosa |
|---|---|
| 00 | RESPUESTA OK |
| 84 | NO EXISTE CODIGO DE MENSAJE |
| 86 | ERROR DE LECTURA. |
| 87 | PINPAD SIN MASTER KEY |
| 89 | TRANSACCIÓN DECLINADA POR LA TARJETA CHIP |
| 90 | TARJETA NO PERMITIDA PARA EL MODO SELECCIONADO |
| 91 | ERROR CANTIDAD DE CUOTAS |
| 92 | NO COINCIDE CON TARJETA DE PRIMER “TAPEO” |
| 93 | ERROR DE MONTO MÍNIMO |
| 94 | ERROR DE VALIDACIÓN MONTO VUELTO |
| 95 | ERROR ID DE CONTEXTO |
| 96 | NO COINCIDE LOS 4 ULTIMOS DIGITOS |
| 97 | LA TRANSACCIÓN NO PERMITE REVERSA |
| 98 | ERROR DE FORMATO DEL MENSAJE |
| 99 | CANCELACIÓN DEL COMANDO A TRAVÉS DE LA TECLA `[CANCEL]` / TIMEOUT |


### Tabla de códigos de mensajes de despliegue en PINPAD <a id="tabla-de-codigos-de-mensajes-de-despliegue-en-pinpad"></a>

```mermaid
block-beta
columns 2
  h_0["<b>Código de respuesta</b>"]
  h_1["<b>Glosa</b>"]
  c_0_0["0000"]
  c_0_1["APROBADO"]
  c_1_0["0001"]
  c_1_1["ERROR INTERNO DE MENSAJERIA"]
  c_2_0["0002"]
  c_2_1["ERROR INTERNO DE MENSAJERIA"]
  c_3_0["0003"]
  c_3_1["NIVEL DE BATERIA BAJO"]
  c_4_0["0004"]
  c_4_1["CANCELACION DE OPERACIÓN"]
  c_5_0["0005"]
  c_5_1["EMISOR NO DISPONIBLE"]
  c_6_0["0006"]
  c_6_1["TERMINAL NO DISPONIBLE"]
  c_7_0["0007"]
  c_7_1["NO HAY CONFIRMACION"]
  c_8_0["0008"]
  c_8_1["ERROR EN OPERACIÓN CON POS"]
  c_9_0["0009"]
  c_9_1["MAXIMO INTENTOS SUPERADOS CONEXIÓN SWITCH SERVER"]
  c_10_0["0010"]
  c_10_1["CANCELACION DE OPERACIÓN"]
  c_11_0["0011"]
  c_11_1["MEDIOS DE PAGO NO DISPONIBLES"]
  c_12_0["0014"]
  c_12_1["ERROR INTERNO DE SISTEMA"]
  c_13_0["0015"]
  c_13_1["ERROR INTERNO DE SISTEMA"]
  c_14_0["0016"]
  c_14_1["ERROR INTERNO DE MENSAJERIA"]
  c_15_0["0017"]
  c_15_1["ERROR INTERNO DE MENSAJERIA"]
  c_16_0["0018"]
  c_16_1["TRANSACCION DE VENTA INEXISTENTE"]
  c_17_0["0019"]
  c_17_1["TRANSACCION ORIGINAL NO ES UNA VENTA"]
  c_18_0["0020"]
  c_18_1["TRANSACCION ORIGINAL NO TERMINADA"]
  c_19_0["0021"]
  c_19_1["TRANSACCION PENDIENTE EMISOR"]
  c_20_0["0022"]
  c_20_1["MONTO A ANULAR MAYOR AL MONTO DE VENTA"]
  c_21_0["0023"]
  c_21_1["MONTO A ANULAR DISTINTO AL MONTO DE VENTA"]
  c_22_0["0024"]
  c_22_1["TARJETA NO PERMITIDA"]
  c_23_0["0025"]
  c_23_1["ERROR RESPUESTA TERMINAL"]
  c_24_0["0026"]
  c_24_1["ERROR RESPUESTA TERMINAL"]
```

| Código de respuesta | Glosa |
|---|---|
| 0000 | APROBADO |
| 0001 | ERROR INTERNO DE MENSAJERIA |
| 0002 | ERROR INTERNO DE MENSAJERIA |
| 0003 | NIVEL DE BATERIA BAJO |
| 0004 | CANCELACION DE OPERACIÓN |
| 0005 | EMISOR NO DISPONIBLE |
| 0006 | TERMINAL NO DISPONIBLE |
| 0007 | NO HAY CONFIRMACION |
| 0008 | ERROR EN OPERACIÓN CON POS |
| 0009 | MAXIMO INTENTOS SUPERADOS CONEXIÓN SWITCH SERVER |
| 0010 | CANCELACION DE OPERACIÓN |
| 0011 | MEDIOS DE PAGO NO DISPONIBLES |
| 0014 | ERROR INTERNO DE SISTEMA |
| 0015 | ERROR INTERNO DE SISTEMA |
| 0016 | ERROR INTERNO DE MENSAJERIA |
| 0017 | ERROR INTERNO DE MENSAJERIA |
| 0018 | TRANSACCION DE VENTA INEXISTENTE |
| 0019 | TRANSACCION ORIGINAL NO ES UNA VENTA |
| 0020 | TRANSACCION ORIGINAL NO TERMINADA |
| 0021 | TRANSACCION PENDIENTE EMISOR |
| 0022 | MONTO A ANULAR MAYOR AL MONTO DE VENTA |
| 0023 | MONTO A ANULAR DISTINTO AL MONTO DE VENTA |
| 0024 | TARJETA NO PERMITIDA |
| 0025 | ERROR RESPUESTA TERMINAL |
| 0026 | ERROR RESPUESTA TERMINAL |
