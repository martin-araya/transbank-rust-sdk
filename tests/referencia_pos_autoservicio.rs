use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use transbank_rust_sdk::pos::protocol::{ACK, NAK};
use transbank_rust_sdk::pos::tables::autoservicio_response_message;
use transbank_rust_sdk::pos::{
    calculate_lrc, decode_frame_with_mode, encode_frame_with_mode, LrcMode, POSAutoservicio,
    PosError, SerialTransport, TbkBaudRate,
};

#[derive(Clone, Default)]
struct SharedBuffer {
    inbound: Arc<Mutex<VecDeque<Result<u8, PosError>>>>,
    outbound: Arc<Mutex<Vec<u8>>>,
    closed: Arc<Mutex<bool>>,
}

impl SharedBuffer {
    fn push_byte(&self, byte: u8) {
        self.inbound.lock().expect("lock").push_back(Ok(byte));
    }

    fn push_bytes(&self, bytes: &[u8]) {
        let mut guard = self.inbound.lock().expect("lock");
        for &b in bytes {
            guard.push_back(Ok(b));
        }
    }

    fn push_rx_frame(&self, payload: &str) {
        self.push_bytes(&encode_frame_with_mode(payload, LrcMode::IncludeStx));
    }

    fn push_timeout(&self) {
        self.inbound
            .lock()
            .expect("lock")
            .push_back(Err(PosError::Timeout));
    }

    fn take_outbound(&self) -> Vec<u8> {
        std::mem::take(&mut *self.outbound.lock().expect("lock"))
    }
}

impl SerialTransport for SharedBuffer {
    fn write_all(&mut self, data: &[u8]) -> Result<(), PosError> {
        self.outbound.lock().expect("lock").extend_from_slice(data);
        Ok(())
    }

    fn read_byte(&mut self, _timeout: Duration) -> Result<u8, PosError> {
        self.inbound
            .lock()
            .expect("lock")
            .pop_front()
            .unwrap_or(Err(PosError::Timeout))
    }

    fn flush(&mut self) -> Result<(), PosError> {
        Ok(())
    }

    fn close(&mut self) -> Result<(), PosError> {
        *self.closed.lock().expect("lock") = true;
        Ok(())
    }
}

#[test]
fn referencia_autoservicio_asymmetric_lrc_vectors() {
    let tx_frame = encode_frame_with_mode("0200|123|", LrcMode::ExcludeStx);
    assert_eq!(
        tx_frame,
        vec![0x02, 0x30, 0x32, 0x30, 0x30, 0x7C, 0x31, 0x32, 0x33, 0x7C, 0x03, 0x31]
    );
    assert_eq!(calculate_lrc(b"0200|123|\x03"), 0x31);
    assert_eq!(
        decode_frame_with_mode(&tx_frame, LrcMode::ExcludeStx).expect("valid tx frame"),
        "0200|123|"
    );
    assert!(matches!(
        decode_frame_with_mode(&tx_frame, LrcMode::IncludeStx),
        Err(PosError::InvalidLrc { .. })
    ));

    let rx_frame = encode_frame_with_mode("0200|123|", LrcMode::IncludeStx);
    assert_eq!(
        rx_frame,
        vec![0x02, 0x30, 0x32, 0x30, 0x30, 0x7C, 0x31, 0x32, 0x33, 0x7C, 0x03, 0x33]
    );
    assert_eq!(
        decode_frame_with_mode(&rx_frame, LrcMode::IncludeStx).expect("valid rx frame"),
        "0200|123|"
    );
    assert!(matches!(
        decode_frame_with_mode(&rx_frame, LrcMode::ExcludeStx),
        Err(PosError::InvalidLrc { .. })
    ));
}

#[test]
fn referencia_autoservicio_baud_rates_and_response_table() {
    assert_eq!(TbkBaudRate::Baud19200.as_u32(), 19_200);
    assert_eq!(TbkBaudRate::Baud115200.as_u32(), 115_200);

    let unknown = autoservicio_response_message(250);
    assert!(!unknown.is_empty());

    for code in (0..=15).chain(80..=93) {
        let msg = autoservicio_response_message(code);
        assert!(!msg.is_empty(), "empty message for code {}", code);
        assert_ne!(msg, unknown, "missing mapping for code {}", code);
    }
}

#[test]
fn referencia_autoservicio_poll_and_initialization() {
    let buffer = SharedBuffer::default();
    let mut pos = POSAutoservicio::with_transport(Box::new(buffer.clone()));

    buffer.push_byte(ACK);
    assert!(pos.poll().expect("poll ok"));
    assert_eq!(
        buffer.take_outbound(),
        encode_frame_with_mode("0100", LrcMode::ExcludeStx)
    );

    buffer.push_timeout();
    assert!(matches!(pos.poll(), Err(PosError::Timeout)));
    let _ = buffer.take_outbound();

    buffer.push_byte(ACK);
    assert!(pos.initialization().expect("initialization ok"));
    assert_eq!(
        buffer.take_outbound(),
        encode_frame_with_mode("0070", LrcMode::ExcludeStx)
    );

    buffer.push_byte(ACK);
    buffer.push_rx_frame("1080|90|26112026|143022");
    let init_resp = pos
        .initialization_response()
        .expect("initialization_response ok");
    assert_eq!(init_resp.function_code, 1080);
    assert_eq!(init_resp.response_code, 90);
    assert!(init_resp.success);
    assert_eq!(init_resp.real_date.as_deref(), Some("26112026"));
    assert_eq!(init_resp.real_time.as_deref(), Some("143022"));

    let mut expected_out = encode_frame_with_mode("0080", LrcMode::ExcludeStx);
    expected_out.push(ACK);
    assert_eq!(buffer.take_outbound(), expected_out);

    buffer.push_byte(ACK);
    buffer.push_rx_frame("1080|91|26112026|143100");
    let failed_init = pos
        .initialization_response()
        .expect("failed initialization_response still parses");
    assert_eq!(failed_init.response_code, 91);
    assert!(!failed_init.success);
}

#[test]
fn referencia_autoservicio_sale_and_voucher_splitting() {
    let buffer = SharedBuffer::default();
    let mut pos = POSAutoservicio::with_transport(Box::new(buffer.clone()));

    let line1 = "1234567890123456789012345678901234567890";
    let line2 = "COMERCIO TRANSBANK AUTOSERVICIO LINEA 02";
    let voucher = format!("{}{}", line1, line2);

    buffer.push_byte(ACK);
    buffer.push_rx_frame(&format!(
        "0210|00|597001600402|TER001||123456|10000|4321|000042|CR|26112026|456789XXXXXX4321|VI|26112026|143500|{}|0|3|3334|3 Cuotas Normales",
        voucher
    ));

    let resp = pos.sale(10_000, "", true).expect("sale ok");
    assert_eq!(resp.function_code, 210);
    assert_eq!(resp.response_code, 0);
    assert!(resp.success);
    assert_eq!(resp.commerce_code, Some(597_001_600_402));
    assert_eq!(resp.terminal_id.as_deref(), Some("TER001"));
    assert_eq!(resp.ticket, None);
    assert_eq!(resp.authorization_code.as_deref(), Some("123456"));
    assert_eq!(resp.amount, Some(10_000));
    assert_eq!(resp.last_4_digits, Some(4321));
    assert_eq!(resp.operation_number, Some(42));
    assert_eq!(resp.card_type.as_deref(), Some("CR"));
    assert_eq!(resp.accounting_date.as_deref(), Some("26112026"));
    assert_eq!(resp.account_number.as_deref(), Some("456789XXXXXX4321"));
    assert_eq!(resp.card_brand.as_deref(), Some("VI"));
    assert_eq!(resp.real_date.as_deref(), Some("26112026"));
    assert_eq!(resp.real_time.as_deref(), Some("143500"));
    assert_eq!(resp.printing_field, vec![line1, line2]);
    assert_eq!(resp.shares_type, Some(0));
    assert_eq!(resp.shares_number, Some(3));
    assert_eq!(resp.shares_amount, Some(3_334));
    assert_eq!(
        resp.shares_type_comment.as_deref(),
        Some("3 Cuotas Normales")
    );

    let mut expected_out = encode_frame_with_mode("0200|10000||1|0", LrcMode::ExcludeStx);
    expected_out.push(ACK);
    assert_eq!(buffer.take_outbound(), expected_out);
}

#[test]
fn referencia_autoservicio_sale_with_intermediate_status_and_nak_recovery() {
    let buffer = SharedBuffer::default();
    let mut pos = POSAutoservicio::with_transport(Box::new(buffer.clone()));

    buffer.push_byte(ACK);
    buffer.push_rx_frame("0900|80");
    buffer.push_rx_frame("0900|81");
    buffer.push_rx_frame("0900|93");

    // Inject corrupt RX frame (wrong LRC) followed by valid retransmitted frame
    let valid_final = encode_frame_with_mode(
        "0210|00|597001600402|TER001|TKT-01|654321|15000|9999|000100|DB|26112026||MG|26112026|150000||",
        LrcMode::IncludeStx,
    );
    let mut corrupt_final = valid_final.clone();
    let last_idx = corrupt_final.len() - 1;
    corrupt_final[last_idx] ^= 0xFF;

    buffer.push_bytes(&corrupt_final);
    buffer.push_bytes(&valid_final);

    let mut events = Vec::new();
    let resp = pos
        .sale_with_status(15_000, "TKT-01", false, |msg| {
            events.push((msg.response_code, msg.message));
        })
        .expect("sale_with_status ok");

    assert_eq!(resp.ticket.as_deref(), Some("TKT-01"));
    assert_eq!(resp.amount, Some(15_000));
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].0, 80);
    assert_eq!(events[1].0, 81);
    assert_eq!(events[2].0, 93);

    let mut expected_out = encode_frame_with_mode("0200|15000|TKT-01|0|1", LrcMode::ExcludeStx);
    expected_out.extend_from_slice(&[ACK, ACK, ACK, NAK, ACK]);
    assert_eq!(buffer.take_outbound(), expected_out);
}

#[test]
fn referencia_autoservicio_multicode_last_sale_close_and_load_keys() {
    let buffer = SharedBuffer::default();
    let mut pos = POSAutoservicio::with_transport(Box::new(buffer.clone()));

    // Multi-code sale (0270 -> 0271)
    buffer.push_byte(ACK);
    buffer.push_rx_frame("0900|85");
    buffer.push_rx_frame(
        "0271|00|597001600402|TER001|123456|778899|25000|1111|000007|CR|26112026|1234|AX|26112026|160000|597000000001|LINEA UNO|2|6|4500|Cuotas Com.",
    );
    let mut status_codes = Vec::new();
    let mc = pos
        .multi_code_sale_with_status(25_000, "123456", "597001600402", true, |msg| {
            status_codes.push(msg.response_code);
        })
        .expect("multi_code_sale_with_status ok");
    assert_eq!(status_codes, vec![85]);
    assert_eq!(mc.base.function_code, 271);
    assert_eq!(mc.commerce_provider_code, Some(597_000_000_001));
    assert_eq!(mc.base.printing_field, vec!["LINEA UNO"]);
    assert_eq!(mc.base.shares_type, Some(2));
    assert_eq!(mc.base.shares_number, Some(6));
    assert_eq!(mc.base.shares_amount, Some(4_500));
    assert_eq!(mc.base.shares_type_comment.as_deref(), Some("Cuotas Com."));

    let mut expected_mc =
        encode_frame_with_mode("0270|25000|123456|1|1|597001600402", LrcMode::ExcludeStx);
    expected_mc.extend_from_slice(&[ACK, ACK]);
    assert_eq!(buffer.take_outbound(), expected_mc);

    // Multi-code sale without status (0270|...|0|597001600402)
    buffer.push_byte(ACK);
    buffer.push_rx_frame(
        "0271|00|597001600402|TER001|123456|778899|25000|1111|000008|CR|26112026||AX|26112026|160500|597000000002||",
    );
    let mc_sync = pos
        .multi_code_sale(25_000, "123456", "597001600402", false)
        .expect("multi_code_sale ok");
    assert_eq!(mc_sync.commerce_provider_code, Some(597_000_000_002));
    assert_eq!(
        buffer.take_outbound(),
        [
            encode_frame_with_mode("0270|25000|123456|0|0|597001600402", LrcMode::ExcludeStx),
            vec![ACK]
        ]
        .concat()
    );

    // Last sale default (0250|1 -> 0260) and explicit false (0250|0 -> 0260)
    buffer.push_byte(ACK);
    buffer.push_rx_frame("0260|00|597001600402|TER001|T1|111222|5000|2222|10|DB|26112026||MC|26112026|161000|VOUCHER|");
    let last = pos.last_sale().expect("last_sale ok");
    assert_eq!(last.function_code, 260);
    assert_eq!(last.printing_field, vec!["VOUCHER"]);
    assert_eq!(
        buffer.take_outbound(),
        [
            encode_frame_with_mode("0250|1", LrcMode::ExcludeStx),
            vec![ACK]
        ]
        .concat()
    );

    buffer.push_byte(ACK);
    buffer.push_rx_frame("0260|11|597001600402|TER001|||||||||||||");
    let last_empty = pos
        .last_sale_with_voucher(false)
        .expect("last_sale_with_voucher ok");
    assert_eq!(last_empty.response_code, 11);
    assert!(!last_empty.success);
    assert_eq!(
        buffer.take_outbound(),
        [
            encode_frame_with_mode("0250|0", LrcMode::ExcludeStx),
            vec![ACK]
        ]
        .concat()
    );

    // Close default (0500|0 -> 0510) and explicit true (0500|1 -> 0510)
    buffer.push_byte(ACK);
    buffer.push_rx_frame("0510|00|597001600402|TER001|");
    let close_default = pos.close().expect("close ok");
    assert_eq!(close_default.function_code, 510);
    assert!(close_default.success);
    assert_eq!(
        buffer.take_outbound(),
        [
            encode_frame_with_mode("0500|0", LrcMode::ExcludeStx),
            vec![ACK]
        ]
        .concat()
    );

    buffer.push_byte(ACK);
    buffer.push_rx_frame("0510|00|597001600402|TER001|CIERRE DETALLE");
    let close_voucher = pos.close_with_voucher(true).expect("close_with_voucher ok");
    assert_eq!(close_voucher.printing_field, vec!["CIERRE DETALLE"]);
    assert_eq!(
        buffer.take_outbound(),
        [
            encode_frame_with_mode("0500|1", LrcMode::ExcludeStx),
            vec![ACK]
        ]
        .concat()
    );

    // Load keys (0800 -> 0810)
    buffer.push_byte(ACK);
    buffer.push_rx_frame("0810|00|597001600402|TER001|");
    let keys = pos.load_keys().expect("load_keys ok");
    assert_eq!(keys.function_code, 810);
    assert!(keys.success);
    assert_eq!(
        buffer.take_outbound(),
        [
            encode_frame_with_mode("0800", LrcMode::ExcludeStx),
            vec![ACK]
        ]
        .concat()
    );

    pos.close_port().expect("close_port ok");
    assert!(!pos.is_open());
}

#[test]
fn referencia_autoservicio_input_validations() {
    let buffer = SharedBuffer::default();
    let mut pos = POSAutoservicio::with_transport(Box::new(buffer));

    assert!(matches!(
        pos.sale(0, "123", true),
        Err(PosError::Validation(_))
    ));
    assert!(matches!(
        pos.sale(100, "123456789012345678901", true),
        Err(PosError::Validation(_))
    ));
    assert!(matches!(
        pos.multi_code_sale(100, "123", "", true),
        Err(PosError::Validation(_))
    ));
    assert!(matches!(
        pos.multi_code_sale(100, "123", "597001600402999", true),
        Err(PosError::Validation(_))
    ));
}
