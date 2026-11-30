//! SDK serial RS-232 para terminales **POS Integrado** y **POS Autoservicio** de Transbank (`cl.transbank.pos`).
//!
//! Implementa comunicación 8N1 sobre tramas `<STX>DATOS<ETX><LRC>` con handshake `<ACK>`/`<NAK>`
//! (hasta 2 reintentos automáticos):
//! - [`POSIntegrado`]: 12 comandos (Polling `0100`, Modo Normal `0300`, Venta `0200`, Multicódigo `0270`,
//!   Última Venta `0250`/`0280`, Anulación `1200`, Cierre `0500`, Totales `0700`, Detalle `0260`/`0290`, Carga de Llaves `0800`).
//! - [`POSAutoservicio`]: comandos `0100`, Inicialización `0070`/`0080`, Venta `0200` / Multicódigo `0270`,
//!   Última Venta `0250`, Cierre `0500` y Carga de Llaves `0800`, con LRC asimétrico (`ExcludeStx` en request, `IncludeStx` en response)
//!   y división automática del voucher impreso (`printed_voucher`).
//! - Puertos seriales físicos habilitados opcionalmente mediante la feature de Cargo `pos-serial`.

pub mod autoservicio;
pub mod autoservicio_responses;
pub mod error;
pub mod integrado;
pub mod protocol;
pub mod responses;
pub mod tables;

pub use autoservicio::{POSAutoservicio, PosAutoservicio};
pub use autoservicio_responses::{
    AutoservicioCloseResponse, AutoservicioInitializationResponse, AutoservicioLastSaleResponse,
    AutoservicioLoadKeysResponse, AutoservicioMultiCodeSaleResponse, AutoservicioSaleResponse,
};
pub use error::PosError;
pub use integrado::{POSIntegrado, PosIntegrado};
pub use protocol::{
    calculate_lrc, decode_frame, decode_frame_with_mode, encode_frame, encode_frame_with_mode,
    LrcMode, SerialTransport, TbkBaudRate,
};
#[cfg(feature = "pos-serial")]
pub use protocol::{list_ports, SerialPortTransport};
pub use responses::{
    IntermediateMessage, PosCloseResponse, PosDetailResponse, PosLastSaleResponse,
    PosLoadKeysResponse, PosMultiCodeDetailResponse, PosMultiCodeLastSaleResponse,
    PosMultiCodeSaleResponse, PosRefundResponse, PosSaleResponse, PosTotalsResponse,
};
