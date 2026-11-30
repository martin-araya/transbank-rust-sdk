//! Cliente RS-232 para **Transbank POS Autoservicio** (`cl.transbank.pos.POSAutoservicio`).
//!
//! A diferencia de [`crate::POSIntegrado`], las tramas salientes excluyen `<STX>` del cálculo LRC
//! (`LrcMode::ExcludeStx`) mientras que las respuestas recibidas del terminal **incluyen** `<STX>`
//! (`LrcMode::IncludeStx`). Los comandos que imprimen comprobante dividen automáticamente el bloque
//! `voucher` en líneas fijas de 40 caracteres (`printed_voucher`).

use super::autoservicio_responses::{
    AutoservicioCloseResponse, AutoservicioInitializationResponse, AutoservicioLastSaleResponse,
    AutoservicioLoadKeysResponse, AutoservicioMultiCodeSaleResponse, AutoservicioSaleResponse,
};
use super::error::PosError;
use super::protocol::{
    exchange_command_with_config, try_parse_autoservicio_intermediate, write_with_ack, LrcMode,
    SerialTransport, DEFAULT_ACK_TIMEOUT, DEFAULT_RESPONSE_TIMEOUT,
};
use super::responses::IntermediateMessage;
use std::time::Duration;

const MAX_AUTOSERVICIO_TICKET_LEN: usize = 20;
const MAX_COMMERCE_CODE_LEN: usize = 12;

fn validate_autoservicio_sale_args(amount: u64, ticket: &str) -> Result<(), PosError> {
    if amount == 0 || amount > 999_999_999 {
        return Err(PosError::Validation(
            "amount must be between 1 and 999999999".into(),
        ));
    }
    if ticket.trim().len() > MAX_AUTOSERVICIO_TICKET_LEN {
        return Err(PosError::Validation(format!(
            "ticket cannot exceed {MAX_AUTOSERVICIO_TICKET_LEN} characters"
        )));
    }
    Ok(())
}

/// Cliente serial RS-232 para terminales **POS Autoservicio** (`cl.transbank.pos.POSAutoservicio`).
///
/// Soporta Polling (`0100`), Inicialización (`0070`/`0080`), Venta (`0200`), Venta Multicódigo (`0270`),
/// Última Venta (`0250`), Cierre (`0500`) y Carga de Llaves (`0800`), además de mensajes intermedios
/// (`80..89`, `93`) en las variantes `*_with_status`.
///
/// # Examples
/// ```rust,no_run
/// use transbank_rust_sdk::POSAutoservicio;
///
/// let pos = POSAutoservicio::new();
/// assert!(!pos.is_open());
/// ```
pub struct POSAutoservicio {
    transport: Option<Box<dyn SerialTransport>>,
    ack_timeout: Duration,
    response_timeout: Duration,
}

/// Alias con nomenclatura Rust para [`POSAutoservicio`].
pub type PosAutoservicio = POSAutoservicio;

impl Default for POSAutoservicio {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for POSAutoservicio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("POSAutoservicio")
            .field("is_open", &self.transport.is_some())
            .field("ack_timeout", &self.ack_timeout)
            .field("response_timeout", &self.response_timeout)
            .finish()
    }
}

impl POSAutoservicio {
    /// Creates an unconnected `POSAutoservicio` instance.
    pub fn new() -> Self {
        Self {
            transport: None,
            ack_timeout: DEFAULT_ACK_TIMEOUT,
            response_timeout: DEFAULT_RESPONSE_TIMEOUT,
        }
    }

    /// Creates a `POSAutoservicio` instance bound to a caller-supplied [`SerialTransport`].
    pub fn with_transport(transport: Box<dyn SerialTransport>) -> Self {
        Self {
            transport: Some(transport),
            ack_timeout: DEFAULT_ACK_TIMEOUT,
            response_timeout: DEFAULT_RESPONSE_TIMEOUT,
        }
    }

    pub fn with_ack_timeout(mut self, timeout: Duration) -> Self {
        self.ack_timeout = timeout;
        self
    }

    pub fn with_response_timeout(mut self, timeout: Duration) -> Self {
        self.response_timeout = timeout;
        self
    }

    /// Lists available serial ports (`POSAutoservicio.listPorts()`).
    #[cfg(feature = "pos-serial")]
    pub fn list_ports() -> Result<Vec<String>, PosError> {
        super::protocol::list_ports()
    }

    /// Opens an `8N1` serial port (`Baud19200` default for RS-232, `Baud115200` for USB).
    #[cfg(feature = "pos-serial")]
    pub fn open_port(
        &mut self,
        port_name: &str,
        baud_rate: super::protocol::TbkBaudRate,
    ) -> Result<(), PosError> {
        let port = super::protocol::SerialPortTransport::open(port_name, baud_rate)?;
        self.transport = Some(Box::new(port));
        Ok(())
    }

    /// Closes the active serial port (`POSAutoservicio.closePort()`).
    pub fn close_port(&mut self) -> Result<(), PosError> {
        if let Some(mut transport) = self.transport.take() {
            transport.close()?;
        }
        Ok(())
    }

    /// Returns `true` when a serial transport is currently open.
    pub fn is_open(&self) -> bool {
        self.transport.is_some()
    }

    fn transport_mut(&mut self) -> Result<&mut (dyn SerialTransport + 'static), PosError> {
        match self.transport.as_mut() {
            Some(transport) => Ok(transport.as_mut()),
            None => Err(PosError::PortNotOpen),
        }
    }

    fn run_command(
        &mut self,
        payload: &str,
        status_callback: Option<&mut dyn FnMut(IntermediateMessage)>,
    ) -> Result<String, PosError> {
        let ack_timeout = self.ack_timeout;
        let response_timeout = self.response_timeout;
        let transport = self.transport_mut()?;
        exchange_command_with_config(
            transport,
            payload,
            ack_timeout,
            response_timeout,
            LrcMode::ExcludeStx,
            LrcMode::IncludeStx,
            status_callback,
            try_parse_autoservicio_intermediate,
        )
    }

    /// Envía comando `Poll` (`0100`) esperando `<ACK>` para verificar conectividad serial.
    pub fn poll(&mut self) -> Result<bool, PosError> {
        let ack_timeout = self.ack_timeout;
        let transport = self.transport_mut()?;
        write_with_ack(transport, "0100", ack_timeout)?;
        Ok(true)
    }

    /// Inicia la inicialización de parámetros del terminal Autoservicio (`0070` → `<ACK>`).
    ///
    /// Consultar luego el resultado con [`Self::initialization_response`].
    pub fn initialization(&mut self) -> Result<bool, PosError> {
        let ack_timeout = self.ack_timeout;
        let transport = self.transport_mut()?;
        write_with_ack(transport, "0070", ack_timeout)?;
        Ok(true)
    }

    /// Consulta el resultado de la inicialización previa (`0080` → `1080`).
    pub fn initialization_response(
        &mut self,
    ) -> Result<AutoservicioInitializationResponse, PosError> {
        let raw = self.run_command("0080", None)?;
        AutoservicioInitializationResponse::parse(&raw)
    }

    /// Ejecuta una venta POS Autoservicio (`0200` → `0210`).
    ///
    /// # Parámetros y límites
    /// - `amount`: monto entero entre `1` y `999_999_999`.
    /// - `ticket`: boleta opcional (máx. **20** caracteres en Autoservicio; puede ser vacío).
    /// - `print_voucher`: solicita bloque `voucher` dividido en líneas (`printing_field`).
    pub fn sale(
        &mut self,
        amount: u64,
        ticket: &str,
        print_voucher: bool,
    ) -> Result<AutoservicioSaleResponse, PosError> {
        self.execute_sale(amount, ticket, print_voucher, None)
    }

    /// Ejecuta una venta POS Autoservicio (`0200`) transmitiendo códigos intermedios (`80..89`, `93`).
    pub fn sale_with_status<F>(
        &mut self,
        amount: u64,
        ticket: &str,
        print_voucher: bool,
        mut on_status: F,
    ) -> Result<AutoservicioSaleResponse, PosError>
    where
        F: FnMut(IntermediateMessage),
    {
        self.execute_sale(amount, ticket, print_voucher, Some(&mut on_status))
    }

    fn execute_sale(
        &mut self,
        amount: u64,
        ticket: &str,
        print_voucher: bool,
        callback: Option<&mut dyn FnMut(IntermediateMessage)>,
    ) -> Result<AutoservicioSaleResponse, PosError> {
        validate_autoservicio_sale_args(amount, ticket)?;
        let voucher_flag = u8::from(print_voucher);
        let send_status = u8::from(callback.is_some());
        let payload = format!(
            "0200|{amount}|{}|{voucher_flag}|{send_status}",
            ticket.trim()
        );
        let raw = self.run_command(&payload, callback)?;
        AutoservicioSaleResponse::parse(&raw)
    }

    /// Ejecuta una venta multicódigo Autoservicio (`0270` → `0271`) para un `commerce_code` (máx. 12 caracteres).
    pub fn multi_code_sale(
        &mut self,
        amount: u64,
        ticket: &str,
        commerce_code: &str,
        print_voucher: bool,
    ) -> Result<AutoservicioMultiCodeSaleResponse, PosError> {
        self.execute_multi_code_sale(amount, ticket, commerce_code, print_voucher, None)
    }

    /// Ejecuta una venta multicódigo Autoservicio (`0270`) transmitiendo mensajes intermedios (`80..89`, `93`).
    pub fn multi_code_sale_with_status<F>(
        &mut self,
        amount: u64,
        ticket: &str,
        commerce_code: &str,
        print_voucher: bool,
        mut on_status: F,
    ) -> Result<AutoservicioMultiCodeSaleResponse, PosError>
    where
        F: FnMut(IntermediateMessage),
    {
        self.execute_multi_code_sale(
            amount,
            ticket,
            commerce_code,
            print_voucher,
            Some(&mut on_status),
        )
    }

    fn execute_multi_code_sale(
        &mut self,
        amount: u64,
        ticket: &str,
        commerce_code: &str,
        print_voucher: bool,
        callback: Option<&mut dyn FnMut(IntermediateMessage)>,
    ) -> Result<AutoservicioMultiCodeSaleResponse, PosError> {
        validate_autoservicio_sale_args(amount, ticket)?;
        let code = commerce_code.trim();
        if code.is_empty() || code.len() > MAX_COMMERCE_CODE_LEN {
            return Err(PosError::Validation(format!(
                "commerce_code must be 1..={MAX_COMMERCE_CODE_LEN} characters"
            )));
        }
        let voucher_flag = u8::from(print_voucher);
        let send_status = u8::from(callback.is_some());
        let payload = format!(
            "0270|{amount}|{}|{voucher_flag}|{send_status}|{code}",
            ticket.trim()
        );
        let raw = self.run_command(&payload, callback)?;
        AutoservicioMultiCodeSaleResponse::parse(&raw)
    }

    /// Consulta la última venta (`0250|1` → `0260`) retornando el voucher formateado en líneas de 40 caracteres.
    pub fn last_sale(&mut self) -> Result<AutoservicioLastSaleResponse, PosError> {
        self.last_sale_with_voucher(true)
    }

    /// Consulta la última venta (`0250|{0|1}` → `0260`) controlando la emisión del voucher formateado.
    pub fn last_sale_with_voucher(
        &mut self,
        print_voucher: bool,
    ) -> Result<AutoservicioLastSaleResponse, PosError> {
        let flag = u8::from(print_voucher);
        let raw = self.run_command(&format!("0250|{flag}"), None)?;
        AutoservicioLastSaleResponse::parse(&raw)
    }

    /// Ejecuta el cierre de lote (`0500|0` → `0510`) sin voucher formateado.
    pub fn close(&mut self) -> Result<AutoservicioCloseResponse, PosError> {
        self.close_with_voucher(false)
    }

    /// Ejecuta el cierre de lote (`0500|{0|1}` → `0510`) controlando la emisión del voucher formateado.
    pub fn close_with_voucher(
        &mut self,
        print_voucher: bool,
    ) -> Result<AutoservicioCloseResponse, PosError> {
        let flag = u8::from(print_voucher);
        let raw = self.run_command(&format!("0500|{flag}"), None)?;
        AutoservicioCloseResponse::parse(&raw)
    }

    /// Carga nuevas *Working Keys* desde Transbank (`0800` → `0810`).
    pub fn load_keys(&mut self) -> Result<AutoservicioLoadKeysResponse, PosError> {
        let raw = self.run_command("0800", None)?;
        AutoservicioLoadKeysResponse::parse(&raw)
    }
}
