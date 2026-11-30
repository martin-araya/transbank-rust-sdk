//! Cliente RS-232 para **Transbank POS Integrado** covering los 12 comandos seriales (`cl.transbank.pos.POSIntegrado`).

use super::error::PosError;
use super::protocol::{
    exchange_command, read_next_stream_frame, write_with_ack, SerialTransport, DEFAULT_ACK_TIMEOUT,
    DEFAULT_RESPONSE_TIMEOUT,
};
use super::responses::{
    IntermediateMessage, PosCloseResponse, PosDetailResponse, PosLastSaleResponse,
    PosLoadKeysResponse, PosMultiCodeDetailResponse, PosMultiCodeLastSaleResponse,
    PosMultiCodeSaleResponse, PosRefundResponse, PosSaleResponse, PosTotalsResponse,
};
use std::time::Duration;

const MAX_TICKET_LEN: usize = 6;
const MAX_COMMERCE_CODE_LEN: usize = 12;
const MAX_OPERATION_ID_LEN: usize = 6;

fn validate_sale_args(amount: u64, ticket: &str) -> Result<(), PosError> {
    if amount == 0 || amount > 999_999_999 {
        return Err(PosError::Validation(
            "amount must be between 1 and 999999999".into(),
        ));
    }
    let trimmed = ticket.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_TICKET_LEN {
        return Err(PosError::Validation(format!(
            "ticket must be 1..={MAX_TICKET_LEN} characters"
        )));
    }
    Ok(())
}

/// Cliente RS-232 para terminales **POS Integrado** (`cl.transbank.pos.POSIntegrado`).
///
/// Utiliza framing `<STX>DATOS<ETX><LRC>` con LRC estándar (`LrcMode::ExcludeStx`) tanto en envío
/// como en recepción. Con la feature `pos-serial` permite abrir puertos físicos (`open_port`) o usar
/// cualquier implementación propia de [`SerialTransport`] mediante [`Self::with_transport`].
///
/// # Examples
/// ```rust,no_run
/// # fn ejemplo() -> Result<(), transbank_rust_sdk::PosError> {
/// use transbank_rust_sdk::pos::TbkBaudRate;
/// use transbank_rust_sdk::POSIntegrado;
///
/// let mut pos = POSIntegrado::new();
/// // Con feature `pos-serial`:
/// // pos.open_port("/dev/ttyUSB0", TbkBaudRate::Baud115200)?;
/// // pos.poll()?;
/// // let venta = pos.sale(5_000, "T001", true)?;
/// # let _ = TbkBaudRate::Baud115200;
/// # let _ = pos;
/// # Ok(())
/// # }
/// ```
pub struct POSIntegrado {
    transport: Option<Box<dyn SerialTransport>>,
    ack_timeout: Duration,
    response_timeout: Duration,
}

/// Alias con nomenclatura Rust para [`POSIntegrado`].
pub type PosIntegrado = POSIntegrado;

impl Default for POSIntegrado {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for POSIntegrado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("POSIntegrado")
            .field("is_open", &self.transport.is_some())
            .field("ack_timeout", &self.ack_timeout)
            .field("response_timeout", &self.response_timeout)
            .finish()
    }
}

impl POSIntegrado {
    /// Creates an unconnected `POSIntegrado` instance.
    pub fn new() -> Self {
        Self {
            transport: None,
            ack_timeout: DEFAULT_ACK_TIMEOUT,
            response_timeout: DEFAULT_RESPONSE_TIMEOUT,
        }
    }

    /// Creates a `POSIntegrado` instance bound to a caller-supplied [`SerialTransport`].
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

    /// Lists available serial ports (`POSIntegrado.listPorts()`).
    #[cfg(feature = "pos-serial")]
    pub fn list_ports() -> Result<Vec<String>, PosError> {
        super::protocol::list_ports()
    }

    /// Opens an `8N1` serial port (`POSIntegrado.openPort(portName, baudRate)`).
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

    /// Closes the active serial port (`POSIntegrado.closePort()`).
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
        exchange_command(
            transport,
            payload,
            ack_timeout,
            response_timeout,
            status_callback,
        )
    }

    /// Envía comando `Poll` (`0100`) esperando `<ACK>` para verificar conectividad serial con el POS.
    ///
    /// # Errors
    /// Retorna [`PosError::PortNotOpen`], [`PosError::NakLimitExceeded`] o [`PosError::Timeout`].
    pub fn poll(&mut self) -> Result<bool, PosError> {
        let ack_timeout = self.ack_timeout;
        let transport = self.transport_mut()?;
        write_with_ack(transport, "0100", ack_timeout)?;
        Ok(true)
    }

    /// Cambia el POS a Modo Normal (`0300`) esperando `<ACK>` de confirmación.
    ///
    /// # Errors
    /// Retorna [`PosError`] si el puerto no está abierto o el terminal rechaza con `<NAK>`.
    pub fn set_normal_mode(&mut self) -> Result<bool, PosError> {
        let ack_timeout = self.ack_timeout;
        let transport = self.transport_mut()?;
        write_with_ack(transport, "0300", ack_timeout)?;
        Ok(true)
    }

    /// Ejecuta una venta estándar (`0200` → respuesta `0210`).
    ///
    /// # Parámetros y límites
    /// - `amount`: monto entero en CLP entre `1` y `999_999_999`.
    /// - `ticket`: número de boleta no vacío de 1 a 6 caracteres.
    /// - `print_voucher_on_pos_response`: `true` para que el POS imprima el voucher al responder.
    ///
    /// # Errors
    /// Retorna [`PosError::Validation`] si `amount` o `ticket` exceden límites, o error serial/LRC.
    pub fn sale(
        &mut self,
        amount: u64,
        ticket: &str,
        print_voucher_on_pos_response: bool,
    ) -> Result<PosSaleResponse, PosError> {
        self.execute_sale(amount, ticket, print_voucher_on_pos_response, None)
    }

    /// Ejecuta una venta estándar (`0200`) habilitando el envío de estados intermedios (`status = 1`, códigos `78..82`).
    ///
    /// Cada progreso recibido del POS invoca `on_status` con un [`IntermediateMessage`] antes de retornar el `0210` final.
    pub fn sale_with_status<F>(
        &mut self,
        amount: u64,
        ticket: &str,
        print_voucher_on_pos_response: bool,
        mut on_status: F,
    ) -> Result<PosSaleResponse, PosError>
    where
        F: FnMut(IntermediateMessage),
    {
        self.execute_sale(
            amount,
            ticket,
            print_voucher_on_pos_response,
            Some(&mut on_status),
        )
    }

    fn execute_sale(
        &mut self,
        amount: u64,
        ticket: &str,
        print_voucher: bool,
        callback: Option<&mut dyn FnMut(IntermediateMessage)>,
    ) -> Result<PosSaleResponse, PosError> {
        validate_sale_args(amount, ticket)?;
        let send_status = u8::from(callback.is_some());
        let voucher_flag = u8::from(print_voucher);
        let payload = format!(
            "0200|{amount}|{}||{voucher_flag}|{send_status}|",
            ticket.trim()
        );
        let raw = self.run_command(&payload, callback)?;
        PosSaleResponse::parse(&raw)
    }

    /// Ejecuta una venta multicódigo (`0270` → `0271`) especificando `commerce_code` (máx. 12 caracteres).
    pub fn multi_code_sale(
        &mut self,
        amount: u64,
        ticket: &str,
        commerce_code: &str,
        print_voucher_on_pos_response: bool,
    ) -> Result<PosMultiCodeSaleResponse, PosError> {
        self.execute_multi_code_sale(
            amount,
            ticket,
            commerce_code,
            print_voucher_on_pos_response,
            None,
        )
    }

    /// Ejecuta una venta multicódigo (`0270`) transmitiendo mensajes intermedios (`78..82`) vía `on_status`.
    pub fn multi_code_sale_with_status<F>(
        &mut self,
        amount: u64,
        ticket: &str,
        commerce_code: &str,
        print_voucher_on_pos_response: bool,
        mut on_status: F,
    ) -> Result<PosMultiCodeSaleResponse, PosError>
    where
        F: FnMut(IntermediateMessage),
    {
        self.execute_multi_code_sale(
            amount,
            ticket,
            commerce_code,
            print_voucher_on_pos_response,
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
    ) -> Result<PosMultiCodeSaleResponse, PosError> {
        validate_sale_args(amount, ticket)?;
        let code = commerce_code.trim();
        if code.len() > MAX_COMMERCE_CODE_LEN {
            return Err(PosError::Validation(format!(
                "commerce_code cannot exceed {MAX_COMMERCE_CODE_LEN} characters"
            )));
        }
        let send_status = u8::from(callback.is_some());
        let voucher_flag = u8::from(print_voucher);
        let payload = format!(
            "0270|{amount}|{}||{voucher_flag}|{send_status}|{code}|",
            ticket.trim()
        );
        let raw = self.run_command(&payload, callback)?;
        PosMultiCodeSaleResponse::parse(&raw)
    }

    /// Consulta los datos de la última venta aprobada (`0250` → `0260`).
    pub fn last_sale(&mut self) -> Result<PosLastSaleResponse, PosError> {
        let raw = self.run_command("0250|", None)?;
        PosLastSaleResponse::parse(&raw)
    }

    /// Consulta la última venta multicódigo (`0280|{0|1}` → `0260`), incluyendo opcionalmente el voucher formateado.
    pub fn multi_code_last_sale(
        &mut self,
        get_voucher_info: bool,
    ) -> Result<PosMultiCodeLastSaleResponse, PosError> {
        let flag = u8::from(get_voucher_info);
        let payload = format!("0280|{flag}");
        let raw = self.run_command(&payload, None)?;
        PosMultiCodeLastSaleResponse::parse(&raw)
    }

    /// Anula una transacción del lote vigente indicando su `operation_id` (máx. 6 dígitos, comando `1200` → `1210`).
    pub fn refund(&mut self, operation_id: u32) -> Result<PosRefundResponse, PosError> {
        let op_str = operation_id.to_string();
        if op_str.len() > MAX_OPERATION_ID_LEN {
            return Err(PosError::Validation(format!(
                "operation_id cannot exceed {MAX_OPERATION_ID_LEN} digits"
            )));
        }
        let payload = format!("1200|{op_str}|");
        let raw = self.run_command(&payload, None)?;
        PosRefundResponse::parse(&raw)
    }

    /// Ejecuta el cierre de lote / caja del día en el POS (`0500||` → `0510`).
    pub fn close(&mut self) -> Result<PosCloseResponse, PosError> {
        let raw = self.run_command("0500||", None)?;
        PosCloseResponse::parse(&raw)
    }

    /// Obtiene los totales acumulados del lote vigente sin cerrarlo (`0700||` → `0710`).
    pub fn totals(&mut self) -> Result<PosTotalsResponse, PosError> {
        let raw = self.run_command("0700||", None)?;
        PosTotalsResponse::parse(&raw)
    }

    /// Obtiene o imprime en POS el detalle de ventas almacenadas (`0260|{0|1}|` → tramas `0261`).
    ///
    /// Si `print_on_pos` es `true`, envía `0` (imprime en el terminal y retorna `vec![]`); si es `false`,
    /// envía `1` y recolecta cada registro `0261` hasta la trama terminal.
    pub fn details(&mut self, print_on_pos: bool) -> Result<Vec<PosDetailResponse>, PosError> {
        let flag = u8::from(!print_on_pos);
        let payload = format!("0260|{flag}|");
        let mut results = Vec::new();
        self.stream_records(&payload, print_on_pos, |raw| {
            let parsed = PosDetailResponse::parse(raw)?;
            let done = parsed.is_terminal_marker();
            if !done {
                results.push(parsed);
            }
            Ok(!done)
        })?;
        Ok(results)
    }

    /// Obtiene o imprime en POS el detalle de ventas multicódigo almacenadas (`0290|{0|1}|` → tramas `0291`).
    pub fn multi_code_details(
        &mut self,
        print_on_pos: bool,
    ) -> Result<Vec<PosMultiCodeDetailResponse>, PosError> {
        let flag = u8::from(!print_on_pos);
        let payload = format!("0290|{flag}|");
        let mut results = Vec::new();
        self.stream_records(&payload, print_on_pos, |raw| {
            let parsed = PosMultiCodeDetailResponse::parse(raw)?;
            let done = parsed.base.is_terminal_marker();
            if !done {
                results.push(parsed);
            }
            Ok(!done)
        })?;
        Ok(results)
    }

    fn stream_records<F>(
        &mut self,
        payload: &str,
        print_on_pos: bool,
        mut on_frame: F,
    ) -> Result<(), PosError>
    where
        F: FnMut(&str) -> Result<bool, PosError>,
    {
        let ack_timeout = self.ack_timeout;
        let response_timeout = self.response_timeout;
        let transport = self.transport_mut()?;
        write_with_ack(transport, payload, ack_timeout)?;
        if print_on_pos {
            return Ok(());
        }
        while let Some(raw) = read_next_stream_frame(transport, response_timeout)? {
            if !on_frame(&raw)? {
                break;
            }
        }
        Ok(())
    }

    /// Carga nuevas llaves criptográficas (*Working Keys*) desde Transbank (`0800` → `0810`).
    pub fn load_keys(&mut self) -> Result<PosLoadKeysResponse, PosError> {
        let raw = self.run_command("0800", None)?;
        PosLoadKeysResponse::parse(&raw)
    }
}
