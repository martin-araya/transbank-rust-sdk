//! Cliente Host-to-Host WiFi (**Caja → Pinpad**) y manejador de eventos entrantes (**Pinpad → Caja**).
//!
//! Todos los comandos sobre TCP/mTLS usan el framing `<LARGO_DATA><DATA>` con confirmación `"0004ACK "`
//! (excepto `validate_extended_with_mode`, que además soporta framing legado `<STX>...<ETX><LRC>`).

use super::error::H2hError;
use super::messages::{
    encode_display_message, encode_spdh_validation, validate_context_id, ConnResponse,
    H2hDisplayMessageResponse, H2hEchoResponse, H2hExtendedValidationRequest,
    H2hExtendedValidationResponse, H2hReadCardRequest, H2hReadCardResponse, H2hSaleRequest,
    H2hSessionResponse, H2hSimpleResponse, H2hSpdhResponse, H2hValidationResponse,
    H2hVoucherPrintRequest, PinpadInboundRequest, ReimResponse,
};
use super::protocol::{
    exchange_h2h_command, read_tcp_frame, send_tcp_response_with_ack, H2hFrameMode, H2hPacket,
    H2hTransport, TcpH2hTransport, DEFAULT_H2H_READ_TIMEOUT, TCP_ACK_FRAME, TCP_KEEPALIVE_FRAME,
};
use std::net::ToSocketAddrs;
use std::time::Duration;

/// Cliente que ejecuta comandos Host-to-Host WiFi iniciados por la Caja (**Caja → Pinpad**).
///
/// Puede conectarse por TCP plano mediante [`Self::connect_tcp`] o recibir cualquier [`H2hTransport`]
/// (por ejemplo `H2hTlsTransport` al habilitar la feature `host-to-host-tls`).
///
/// # Examples
/// ```rust,no_run
/// # fn ejemplo() -> Result<(), transbank_rust_sdk::H2hError> {
/// use transbank_rust_sdk::HostToHostClient;
///
/// let mut client = HostToHostClient::connect_tcp("192.168.1.50:9000")?;
/// let echo = client.echo()?;
/// println!("serial={:?}, data={:?}", echo.serial_number, echo.app_data);
/// # Ok(())
/// # }
/// ```
pub struct HostToHostClient {
    transport: Box<dyn H2hTransport>,
    read_timeout: Duration,
}

impl std::fmt::Debug for HostToHostClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HostToHostClient")
            .field("read_timeout", &self.read_timeout)
            .finish()
    }
}

impl HostToHostClient {
    /// Crea un cliente Host-to-Host a partir de un [`H2hTransport`] ya abierto (timeout por defecto `125s`).
    pub fn new(transport: Box<dyn H2hTransport>) -> Self {
        Self {
            transport,
            read_timeout: DEFAULT_H2H_READ_TIMEOUT,
        }
    }

    /// Abre una conexión TCP directa contra `addr` (`TCP_NODELAY` activo) e inicializa el cliente.
    ///
    /// # Errors
    /// Retorna [`H2hError::Io`] o [`H2hError::Timeout`] si falla la conexión TCP.
    pub fn connect_tcp(addr: impl ToSocketAddrs) -> Result<Self, H2hError> {
        Ok(Self::new(Box::new(TcpH2hTransport::connect(addr)?)))
    }

    /// Configura el tiempo máximo de espera de lectura y ACK del Pinpad.
    pub fn with_read_timeout(mut self, timeout: Duration) -> Self {
        self.read_timeout = timeout;
        self
    }

    /// Retorna una referencia mutable al transporte subyacente.
    pub fn transport_mut(&mut self) -> &mut (dyn H2hTransport + 'static) {
        self.transport.as_mut()
    }

    /// Cierra limpiamente el transporte TCP/TLS subyacente.
    pub fn close(&mut self) -> Result<(), H2hError> {
        self.transport.close()
    }

    fn exchange(&mut self, payload: &str, mode: H2hFrameMode) -> Result<String, H2hError> {
        exchange_h2h_command(self.transport.as_mut(), payload, mode, self.read_timeout)
    }

    /// Lee tarjeta y solicita datos iniciales en el Pinpad (comando `0100` → respuesta `0110`).
    ///
    /// Valida `context_id` de 16 caracteres alfanuméricos (`aaaammddhhmmssmm`) y parámetros de lectura.
    ///
    /// # Errors
    /// Retorna [`H2hError::Validation`], [`H2hError::AckExpected`], [`H2hError::Timeout`] o [`H2hError::UnexpectedCommand`].
    pub fn read_card(
        &mut self,
        request: &H2hReadCardRequest,
    ) -> Result<H2hReadCardResponse, H2hError> {
        let payload = request.encode()?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hReadCardResponse::parse(&raw)
    }

    /// Inicia flujo de venta o anulación SPDH en el Pinpad (comando `0200` → respuesta `0210`).
    ///
    /// Retorna la carga útil SPDH generada por el Pinpad para que la Caja la envíe al autorizador Transbank
    /// y posteriormente confirme con [`Self::validate`] o [`Self::validate_hidden_approval`].
    pub fn sale(&mut self, request: &H2hSaleRequest) -> Result<H2hSpdhResponse, H2hError> {
        let payload = request.encode()?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hSpdhResponse::parse(&raw, &["0210"])
    }

    /// Solicita mensaje SPDH de reversa al Pinpad (`0400` → `0410`, *Flujo ejecución de reversa*).
    ///
    /// Requiere `context_id` de 16 caracteres alfanuméricos.
    pub fn reversal(&mut self, context_id: &str) -> Result<H2hSpdhResponse, H2hError> {
        validate_context_id(context_id)?;
        let raw = self.exchange(&format!("0400|{context_id}|"), H2hFrameMode::LengthPrefixed)?;
        H2hSpdhResponse::parse(&raw, &["0410"])
    }

    /// Valida/cierra transacción entregando la respuesta SPDH del host al Pinpad (`0500` → `0510`).
    ///
    /// Valida `context_id` (16 alfanuméricos) y `spdh_message` (`1..=2048` bytes).
    pub fn validate(
        &mut self,
        context_id: &str,
        spdh_message: &str,
    ) -> Result<H2hValidationResponse, H2hError> {
        let payload = encode_spdh_validation("0500", context_id, spdh_message)?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hValidationResponse::parse(&raw, &["0510"])
    }

    /// Valida respuesta SPDH ocultando temporalmente la glosa de aprobación (`0520` → `0530`).
    ///
    /// Útil cuando la Caja requiere mostrar la glosa definitiva después mediante [`Self::display_message`] (`1100`).
    pub fn validate_hidden_approval(
        &mut self,
        context_id: &str,
        spdh_message: &str,
    ) -> Result<H2hValidationResponse, H2hError> {
        let payload = encode_spdh_validation("0520", context_id, spdh_message)?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hValidationResponse::parse(&raw, &["0530"])
    }

    /// Ejecuta validación extendida usando framing TCP estándar `LARGO_DATA` (`0560` → `0570`).
    pub fn validate_extended(
        &mut self,
        request: &H2hExtendedValidationRequest,
    ) -> Result<H2hExtendedValidationResponse, H2hError> {
        self.validate_extended_with_mode(request, H2hFrameMode::LengthPrefixed)
    }

    /// Ejecuta validación extendida (`0560` → `0570`) eligiendo framing (`LengthPrefixed` o `StxEtxLrc`).
    pub fn validate_extended_with_mode(
        &mut self,
        request: &H2hExtendedValidationRequest,
        mode: H2hFrameMode,
    ) -> Result<H2hExtendedValidationResponse, H2hError> {
        let payload = request.encode()?;
        let raw = self.exchange(&payload, mode)?;
        H2hExtendedValidationResponse::parse(&raw)
    }

    /// Solicita al Pinpad iniciar el mensaje SPDH de cierre de lote (`0600` → `0610`).
    pub fn close_batch(&mut self, context_id: &str) -> Result<H2hSpdhResponse, H2hError> {
        validate_context_id(context_id)?;
        let raw = self.exchange(&format!("0600|{context_id}|"), H2hFrameMode::LengthPrefixed)?;
        H2hSpdhResponse::parse(&raw, &["0610"])
    }

    /// Entrega al Pinpad la respuesta SPDH de cierre de lote recibida desde Transbank (`0700` → `0710`).
    pub fn close_batch_validate(
        &mut self,
        context_id: &str,
        spdh_message: &str,
    ) -> Result<H2hValidationResponse, H2hError> {
        let payload = encode_spdh_validation("0700", context_id, spdh_message)?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hValidationResponse::parse(&raw, &["0710"])
    }

    /// Despliega en la pantalla del Pinpad un mensaje predefinido de 4 dígitos (`1100` → `1110`).
    ///
    /// Consultar códigos válidos (`"0000"`..=`"0026"`) en [`super::tables::h2h_display_message`].
    pub fn display_message(
        &mut self,
        message_code: &str,
        timeout_secs: u8,
    ) -> Result<H2hDisplayMessageResponse, H2hError> {
        let payload = encode_display_message(message_code, timeout_secs)?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hDisplayMessageResponse::parse(&raw)
    }

    /// Verifica conectividad, número de serie y versión de aplicación del Pinpad (`ECHO|` → `ECHO`).
    pub fn echo(&mut self) -> Result<H2hEchoResponse, H2hError> {
        let raw = self.exchange("ECHO|", H2hFrameMode::LengthPrefixed)?;
        H2hEchoResponse::parse(&raw)
    }

    /// Inicia una sesión operativa en el Pinpad y obtiene el porcentaje de batería (`ISES|` → `ISES`).
    pub fn start_session(&mut self) -> Result<H2hSessionResponse, H2hError> {
        let raw = self.exchange("ISES|", H2hFrameMode::LengthPrefixed)?;
        H2hSessionResponse::parse(&raw, "ISES")
    }

    /// Finaliza la sesión operativa vigente en el Pinpad (`FSES|` → `FSES`).
    pub fn end_session(&mut self) -> Result<H2hSessionResponse, H2hError> {
        let raw = self.exchange("FSES|", H2hFrameMode::LengthPrefixed)?;
        H2hSessionResponse::parse(&raw, "FSES")
    }

    /// Envía líneas de voucher formateadas (`\n`, `\c`) para impresión en el Pinpad (`VOUC` → `VOUC`).
    pub fn print_voucher(
        &mut self,
        request: &H2hVoucherPrintRequest,
    ) -> Result<H2hSimpleResponse, H2hError> {
        let payload = request.encode()?;
        let raw = self.exchange(&payload, H2hFrameMode::LengthPrefixed)?;
        H2hSimpleResponse::parse(&raw, "VOUC")
    }

    /// Reinicia el socket TCP interno del Pinpad (`REST|` → `REST`).
    pub fn reset_socket(&mut self) -> Result<H2hSimpleResponse, H2hError> {
        let raw = self.exchange("REST|", H2hFrameMode::LengthPrefixed)?;
        H2hSimpleResponse::parse(&raw, "REST")
    }
}

/// Callbacks implementados por la Caja para atender comandos iniciados por el Pinpad (**Pinpad → Caja**).
pub trait PinpadEventHandler {
    /// Maneja comando `CONN` (registro/verificación de serie y versión del Pinpad al conectar).
    fn on_conn(&mut self, serial_number: &str, app_data: &str) -> ConnResponse;
    /// Maneja comando `REIM` (solicitud de fecha/hora o parámetros de reimpresión).
    fn on_reim(&mut self) -> ReimResponse;
    /// Maneja comando `LKEY` (solicitud de carga de llaves, retorna código de respuesta `00` = OK).
    fn on_lkey(&mut self) -> u8;
    /// Maneja comando `CLSB` (solicitud de cierre de lote iniciado desde el Pinpad).
    fn on_clsb(&mut self) -> u8;
}

/// Despachador servidor para atender peticiones TCP/mTLS iniciadas por el Pinpad (**Pinpad → Caja**).
pub struct HostToHostServerHandler;

impl HostToHostServerHandler {
    /// Lee un comando entrante (`CONN`, `REIM`, `LKEY`, `CLSB`, o `0000` keep-alive),
    /// responde `"0004ACK "` (o `"0000"` para keep-alive), invoca `handler` y transmite la respuesta.
    ///
    /// # Errors
    /// Retorna [`H2hError::Timeout`], [`H2hError::Closed`], [`H2hError::MalformedFrame`] o [`H2hError::AckExpected`].
    pub fn handle_next<T: H2hTransport + ?Sized, H: PinpadEventHandler>(
        transport: &mut T,
        handler: &mut H,
        read_timeout: Duration,
    ) -> Result<PinpadInboundRequest, H2hError> {
        transport.set_read_timeout(Some(read_timeout))?;
        let packet = read_tcp_frame(transport)?;
        let req = PinpadInboundRequest::parse_packet(packet)?;

        if matches!(req, PinpadInboundRequest::KeepAlive) {
            transport.write_all(TCP_KEEPALIVE_FRAME)?;
            transport.flush()?;
            return Ok(req);
        }

        // Send TCP ACK for Pinpad-initiated command before replying.
        transport.write_all(TCP_ACK_FRAME)?;
        transport.flush()?;

        let response_payload = match &req {
            PinpadInboundRequest::Conn {
                serial_number,
                app_data,
            } => handler.on_conn(serial_number, app_data).encode()?,
            PinpadInboundRequest::Reim => handler.on_reim().encode()?,
            PinpadInboundRequest::Lkey => format!("LKEY|{:02}|", handler.on_lkey()),
            PinpadInboundRequest::Clsb => format!("CLSB|{:02}|", handler.on_clsb()),
            PinpadInboundRequest::KeepAlive => unreachable!(),
        };

        // Ensure ACK received for our response (ignore trailing keepalives).
        if let Err(err) = send_tcp_response_with_ack(transport, &response_payload, read_timeout) {
            return match err {
                H2hError::Closed => Ok(req),
                other => Err(other),
            };
        }
        Ok(req)
    }

    /// Reads raw packet directly when callers inspect keepalive/ACK packets explicitly.
    pub fn read_packet<T: H2hTransport + ?Sized>(transport: &mut T) -> Result<H2hPacket, H2hError> {
        read_tcp_frame(transport)
    }
}
