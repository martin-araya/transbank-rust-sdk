use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use transbank_rust_sdk::pos::protocol::{ACK, NAK};
use transbank_rust_sdk::pos::tables::{card_brand_name, response_message};
use transbank_rust_sdk::pos::{
    calculate_lrc, decode_frame, encode_frame, POSIntegrado, PosError, SerialTransport, TbkBaudRate,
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

    fn push_frame(&self, payload: &str) {
        self.push_bytes(&encode_frame(payload));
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
fn referencia_pos_lrc_vectors_and_frame_validation() {
    assert_eq!(
        encode_frame("0200|123|"),
        vec![0x02, 0x30, 0x32, 0x30, 0x30, 0x7C, 0x31, 0x32, 0x33, 0x7C, 0x03, 0x31]
    );
    assert_eq!(
        encode_frame("0250|"),
        vec![0x02, 0x30, 0x32, 0x35, 0x30, 0x7C, 0x03, 0x78]
    );
    assert_eq!(
        encode_frame("0280|1"),
        vec![0x02, 0x30, 0x32, 0x38, 0x30, 0x7C, 0x31, 0x03, 0x44]
    );
    assert_eq!(
        encode_frame("0500||"),
        vec![0x02, 0x30, 0x35, 0x30, 0x30, 0x7C, 0x7C, 0x03, 0x06]
    );
    assert_eq!(
        encode_frame("0700||"),
        vec![0x02, 0x30, 0x37, 0x30, 0x30, 0x7C, 0x7C, 0x03, 0x04]
    );
    assert_eq!(
        encode_frame("0800"),
        vec![0x02, 0x30, 0x38, 0x30, 0x30, 0x03, 0x0B]
    );
    assert_eq!(
        encode_frame("0100"),
        vec![0x02, 0x30, 0x31, 0x30, 0x30, 0x03, 0x02]
    );
    assert_eq!(
        encode_frame("0300"),
        vec![0x02, 0x30, 0x33, 0x30, 0x30, 0x03, 0x00]
    );
    assert_eq!(calculate_lrc(b"0200|123|\x03"), 0x31);

    let encoded = encode_frame("0210|00|");
    assert_eq!(decode_frame(&encoded).expect("valid frame"), "0210|00|");

    let mut bad_lrc = encoded;
    let last = bad_lrc.len() - 1;
    bad_lrc[last] ^= 0xFF;
    assert!(matches!(
        decode_frame(&bad_lrc),
        Err(PosError::InvalidLrc { .. })
    ));

    assert_eq!(TbkBaudRate::default().as_u32(), 115_200);
    assert_eq!(response_message(0), "Aprobado");
    assert_eq!(response_message(78), "Esperando Leer Tarjeta");
    assert_eq!(card_brand_name("AX"), Some("AMEX"));
    assert_eq!(card_brand_name("DB"), Some("REDCOMPRA"));
}

#[test]
fn referencia_pos_poll_set_normal_nak_retry_and_lrc_recovery() {
    let buf = SharedBuffer::default();
    // 1. Poll retries once on NAK then succeeds with ACK
    buf.push_byte(NAK);
    buf.push_byte(ACK);

    // 2. SetNormalMode succeeds on ACK
    buf.push_byte(ACK);

    // 3. Sale receives ACK, intermediate 78, corrupted LRC frame (triggers NAK from Caja), then valid 0210
    buf.push_byte(ACK);
    buf.push_frame("0900|78");
    let mut corrupt = encode_frame("0210|00|550062700310|ABC1234C|AB123|XZ1234|15000|3|5000|6677|60|CR|281019|30000000|AX|28102019|223512|1|1500|");
    let last = corrupt.len() - 1;
    corrupt[last] ^= 0x01;
    buf.push_bytes(&corrupt);
    buf.push_frame("0210|00|550062700310|ABC1234C|AB123|XZ1234|15000|3|5000|6677|60|CR|281019|30000000|AX|28102019|223512|1|1500|LINEA1 LINEA2 LINEA3 LINEA4 LINEA5 LINEA6|");

    let mut pos = POSIntegrado::with_transport(Box::new(buf.clone()));
    assert!(pos.is_open());
    assert!(pos.poll().expect("poll retry must pass"));
    assert!(pos.set_normal_mode().expect("set_normal_mode must pass"));

    let mut intermediates = Vec::new();
    let sale = pos
        .sale_with_status(15000, "AB123", true, |msg| intermediates.push(msg))
        .expect("sale must recover after bad LRC");
    assert_eq!(intermediates.len(), 1);
    assert_eq!(intermediates[0].response_code, 78);
    assert_eq!(intermediates[0].message, "Esperando Leer Tarjeta");
    assert!(sale.success);
    assert_eq!(sale.commerce_code, Some(550_062_700_310));
    assert_eq!(sale.amount, Some(15_000));
    assert_eq!(sale.shares_number, Some(3));
    assert_eq!(sale.tip, Some(1_500));
    assert_eq!(sale.printing_field.len(), 2);

    let outbound = buf.take_outbound();
    assert!(outbound.contains(&NAK));
    assert!(outbound.contains(&ACK));

    // 4. Three consecutive NAKs fail with NakLimitExceeded
    buf.push_bytes(&[NAK, NAK, NAK]);
    assert_eq!(pos.poll(), Err(PosError::NakLimitExceeded));

    pos.close_port().expect("close_port must succeed");
    assert!(!pos.is_open());
    assert!(*buf.closed.lock().expect("lock"));
    assert_eq!(pos.poll(), Err(PosError::PortNotOpen));
}

#[test]
fn referencia_pos_all_twelve_commands_and_validations() {
    let buf = SharedBuffer::default();

    // 1. sale (print_voucher=false, no status callback)
    buf.push_byte(ACK);
    buf.push_frame("0210|00|550062700310|ABC1234C|T01|AUTH01|10000|1|0|1234|11|DB|291126|999|VI|29112026|120000|1|0||");

    // 2. multi_code_sale (0270 -> 0271)
    buf.push_byte(ACK);
    buf.push_frame("0271|00|550062700310|ABC1234C|T02|AUTH02|15000|3|5000|6677|60|CR||30000000|AX|28102019|223512|1|1500|VOUCHER|20000|550062712310|");

    // 3. last_sale (0250| -> 0260)
    buf.push_byte(ACK);
    buf.push_frame("0260|00|550062700310|ABC1234C|T01|AUTH01|10000|1|0|1234|11|CR||30000000|VI|29112026|120000|1|0|");

    // 4. multi_code_last_sale (0280|1 -> 0260)
    buf.push_byte(ACK);
    buf.push_frame("0260|00|550062700310|ABC1234C|T02|AUTH02|15000|3|5000|6677|60|CR||30000000|AX|28102019|223512|1|1500|VOUCHER COMPLETO DE VENTA|20000|550062712310|");

    // 5. refund (1200|21| -> 1210)
    buf.push_byte(ACK);
    buf.push_frame("1210|00|597029414300|ABCD1234|AUTH99|21");

    // 6. close (0500|| -> 0510)
    buf.push_byte(ACK);
    buf.push_frame("0510|00|550062700310|ABC1234C|2|25000");

    // 7. totals (0700|| -> 0710)
    buf.push_byte(ACK);
    buf.push_frame("0710|00|3|15000");

    // 8. details(false) -> 2 valid 0261 frames + terminal marker (response_code 11)
    buf.push_byte(ACK);
    buf.push_frame(
        "0261|00|550062700310|ABC1234C|T01|AUTH01|10000|1234|11|CR|||VI|29112026|120000|1|0|0|1|",
    );
    buf.push_frame("0261|00|550062700310|ABC1234C|T02|AUTH02|15000|6677|12|CR|||AX|29112026|120500|1|1500|5000|3|");
    buf.push_frame("0261|11|");

    // 9. details(true) -> printOnPOS=true sends 0260|0| and expects ACK only
    buf.push_byte(ACK);

    // 10. multi_code_details(false) -> 1 0291 record + timeout
    buf.push_byte(ACK);
    buf.push_frame("0291|00|550062700310|ABC1234C|T03|AUTH03|15000|6677|60|CR|||AX|28102019|223512|1|1500|5000|3|20000|550062712310|");
    buf.push_timeout();

    // 11. load_keys (0800 -> 0810)
    buf.push_byte(ACK);
    buf.push_frame("0810|00|550062700310|ABC1234C|");

    let mut pos = POSIntegrado::with_transport(Box::new(buf.clone()));

    let s = pos.sale(10000, "T01", false).expect("sale");
    assert_eq!(s.function_code, 210);
    assert_eq!(s.card_brand.as_deref(), Some("VI"));

    let ms = pos
        .multi_code_sale(15000, "T02", "550062712310", true)
        .expect("multi_code_sale");
    assert_eq!(ms.base.function_code, 271);
    assert_eq!(ms.change, Some(20_000));
    assert_eq!(ms.commerce_provider_code, Some(550_062_712_310));

    let ls = pos.last_sale().expect("last_sale");
    assert_eq!(ls.function_code, 260);
    assert_eq!(ls.operation_number, Some(11));

    let mls = pos
        .multi_code_last_sale(true)
        .expect("multi_code_last_sale");
    assert_eq!(
        mls.base.raw_voucher.as_deref(),
        Some("VOUCHER COMPLETO DE VENTA")
    );
    assert_eq!(mls.commerce_provider_code, Some(550_062_712_310));

    let r = pos.refund(21).expect("refund");
    assert!(r.success);
    assert_eq!(r.authorization_code.as_deref(), Some("AUTH99"));
    assert_eq!(r.operation_id, Some(21));

    let c = pos.close().expect("close");
    assert_eq!(c.function_code, 510);
    assert_eq!(c.tx_total, Some(25_000));

    let t = pos.totals().expect("totals");
    assert_eq!(t.tx_count, 3);
    assert_eq!(t.tx_total, 15_000);

    let dets = pos.details(false).expect("details(false)");
    assert_eq!(dets.len(), 2);
    assert_eq!(dets[1].shares_amount, Some(5_000));
    assert_eq!(dets[1].shares_number, Some(3));

    assert!(pos.details(true).expect("details(true)").is_empty());

    let mdets = pos.multi_code_details(false).expect("multi_code_details");
    assert_eq!(mdets.len(), 1);
    assert_eq!(mdets[0].change, Some(20_000));
    assert_eq!(mdets[0].commerce_provider_code, Some(550_062_712_310));

    let lk = pos.load_keys().expect("load_keys");
    assert_eq!(lk.function_code, 810);
    assert!(lk.success);

    // Local input validations
    assert!(matches!(
        pos.sale(0, "T01", false),
        Err(PosError::Validation(_))
    ));
    assert!(matches!(
        pos.sale(1000, "1234567", false),
        Err(PosError::Validation(_))
    ));
    assert!(matches!(
        pos.multi_code_sale(1000, "T01", "1234567890123", false),
        Err(PosError::Validation(_))
    ));
    assert!(matches!(
        pos.refund(1_000_000),
        Err(PosError::Validation(_))
    ));
}
