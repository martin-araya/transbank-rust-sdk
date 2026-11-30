use std::collections::VecDeque;
use std::io::{Cursor, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use transbank_rust_sdk::host_to_host::{
    encode_tcp_frame, h2h_card_brand_name, h2h_card_type_name, h2h_command_response_message,
    h2h_display_message, read_tcp_frame, ConnResponse, H2hError, H2hExtendedValidationRequest,
    H2hFrameMode, H2hPacket, H2hReadCardRequest, H2hSaleRequest, H2hTransport,
    H2hVoucherPrintRequest, HostToHostClient, HostToHostServerHandler, PinpadEventHandler,
    PinpadInboundRequest, ReimResponse, TcpH2hTransport, TCP_ACK_FRAME, TCP_KEEPALIVE_FRAME,
};
use transbank_rust_sdk::pos::protocol::{encode_frame, ACK};

#[derive(Clone, Default)]
struct MockStream {
    inbound: Arc<Mutex<VecDeque<u8>>>,
    outbound: Arc<Mutex<Vec<u8>>>,
    closed: Arc<Mutex<bool>>,
}

impl MockStream {
    fn push_bytes(&self, bytes: &[u8]) {
        self.inbound
            .lock()
            .expect("lock")
            .extend(bytes.iter().copied());
    }

    fn push_tcp_frame(&self, payload: &str) {
        self.push_bytes(&encode_tcp_frame(payload).expect("valid frame"));
    }

    fn push_ack(&self) {
        self.push_bytes(TCP_ACK_FRAME);
    }

    fn push_keepalive(&self) {
        self.push_bytes(TCP_KEEPALIVE_FRAME);
    }

    fn take_outbound(&self) -> Vec<u8> {
        std::mem::take(&mut *self.outbound.lock().expect("lock"))
    }
}

impl Read for MockStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut guard = self.inbound.lock().expect("lock");
        if guard.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "mock timeout",
            ));
        }
        let mut count = 0;
        while count < buf.len() {
            if let Some(b) = guard.pop_front() {
                buf[count] = b;
                count += 1;
            } else {
                break;
            }
        }
        Ok(count)
    }
}

impl Write for MockStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.outbound.lock().expect("lock").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl H2hTransport for MockStream {
    fn set_read_timeout(&mut self, _timeout: Option<Duration>) -> Result<(), H2hError> {
        Ok(())
    }

    fn close(&mut self) -> Result<(), H2hError> {
        *self.closed.lock().expect("lock") = true;
        Ok(())
    }
}

#[test]
fn referencia_h2h_tcp_framing_and_tables() {
    let conn_frame = encode_tcp_frame("CONN|00|01|Texto linea 1|").expect("encode");
    assert_eq!(&conn_frame[..4], b"0025");

    let mut cursor =
        Cursor::new([TCP_ACK_FRAME, TCP_KEEPALIVE_FRAME, conn_frame.as_slice()].concat());
    assert_eq!(read_tcp_frame(&mut cursor).expect("ack"), H2hPacket::Ack);
    assert_eq!(
        read_tcp_frame(&mut cursor).expect("keepalive"),
        H2hPacket::KeepAlive
    );
    assert_eq!(
        read_tcp_frame(&mut cursor).expect("data"),
        H2hPacket::Data("CONN|00|01|Texto linea 1|".to_string())
    );

    let mut bad_hdr = Cursor::new(b"ABCD".to_vec());
    assert!(matches!(
        read_tcp_frame(&mut bad_hdr),
        Err(H2hError::InvalidLengthHeader(_))
    ));

    let too_big = "X".repeat(10_000);
    assert!(matches!(
        encode_tcp_frame(&too_big),
        Err(H2hError::Validation(_))
    ));

    // Brands
    for abbr in [
        "VI", "MC", "DC", "AX", "MG", "TP", "TM", "TC", "TR", "MT", "EL", "DB",
    ] {
        assert!(h2h_card_brand_name(abbr).is_some(), "missing {abbr}");
    }
    // Card types
    assert_eq!(h2h_card_type_name("CR"), "CREDITO");
    assert_eq!(h2h_card_type_name("DB"), "DEBITO");
    assert_eq!(h2h_card_type_name("NB"), "NO BANCARIA");
    assert_eq!(h2h_card_type_name(""), "Se despliega Menú en PINPAD.");

    // Response codes
    for code in [0u8, 84, 86, 87, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99] {
        assert_ne!(h2h_command_response_message(code), "ERROR DESCONOCIDO");
    }

    // 1100 display codes 0000..=0026 excluding 0012, 0013
    for idx in 0..=26 {
        let code = format!("{idx:04}");
        if idx == 12 || idx == 13 {
            assert!(h2h_display_message(&code).is_none());
        } else {
            assert!(
                h2h_display_message(&code).is_some(),
                "missing display message {code}"
            );
        }
    }
}

#[test]
fn referencia_h2h_sale_hidden_approval_and_reversal_flows() {
    let stream = MockStream::default();
    let mut client = HostToHostClient::new(Box::new(stream.clone()));

    // 1. 0100 -> 0110 (with mid-flight keep-alive 0000)
    stream.push_keepalive();
    stream.push_ack();
    stream.push_tcp_frame("0110|00|2017111611350940|01|||||5197||MASTERCARD|MC|N|");
    let read_req = H2hReadCardRequest::new(12_100, "CR");
    assert_eq!(
        read_req.encode().expect("0100"),
        "0100|00|N|N|N|12100|CL|CR||0|0|"
    );
    let read_resp = client.read_card(&read_req).expect("0110 ok");
    assert!(read_resp.success);
    assert_eq!(read_resp.context_id.as_deref(), Some("2017111611350940"));
    assert_eq!(read_resp.last_4_digits.as_deref(), Some("5197"));
    assert_eq!(read_resp.card_brand_name.as_deref(), Some("MASTERCARD"));
    assert_eq!(read_resp.card_brand_abbr.as_deref(), Some("MC"));

    let out1 = stream.take_outbound();
    assert!(out1.starts_with(&encode_tcp_frame("0100|00|N|N|N|12100|CL|CR||0|0|").unwrap()));
    assert!(out1.ends_with(TCP_ACK_FRAME));

    // 2. 0200 -> 0210
    stream.push_ack();
    stream.push_tcp_frame("0210|00|2017111611350940|0024|9.12S4HOST2HOST3DES1_SPDH|");
    let sale_req = H2hSaleRequest::new(
        12_100,
        "2017111611350940",
        "597044440001",
        "S4HOST2HOST3DES1",
        "171116113611000000000754",
        "0123456789ABCDEF",
        "5197",
    );
    let sale_resp = client.sale(&sale_req).expect("0210 ok");
    assert!(sale_resp.success);
    assert_eq!(sale_resp.message_length, Some(24));
    assert_eq!(
        sale_resp.spdh_message.as_deref(),
        Some("9.12S4HOST2HOST3DES1_SPDH")
    );
    let _ = stream.take_outbound();

    // 3. 0520 -> 0530 (exact 64-field payload modeled from reference 0510 example)
    let sample_0530 = "0530|00|2017111611350940|597044440001|S4HOST2HOST3DES1|0 |0000|600979B|12100||00||5197|001005008|CREDITO||************5197|MC|171116|113521||||||||1|1|1|1|0|05|CR|0|0|0000|SIN CUOTAS|||||||0000|||0000|||0000|||005|APROBADO|N||0|1||001005008|Y|||";
    stream.push_ack();
    stream.push_tcp_frame(sample_0530);
    let val_resp = client
        .validate_hidden_approval("2017111611350940", "SPDH_DATA")
        .expect("0530 ok");
    assert!(val_resp.success);
    assert_eq!(val_resp.command, "0530");
    assert_eq!(val_resp.commerce_code.as_deref(), Some("597044440001"));
    assert_eq!(val_resp.terminal_id.as_deref(), Some("S4HOST2HOST3DES1"));
    assert_eq!(val_resp.amount, Some(12_100));
    assert_eq!(val_resp.last_4_digits.as_deref(), Some("5197"));
    assert_eq!(val_resp.operation_number.as_deref(), Some("001005008"));
    assert_eq!(val_resp.card_type_label.as_deref(), Some("CREDITO"));
    assert_eq!(val_resp.card_brand_abbr.as_deref(), Some("MC"));
    assert_eq!(
        val_resp.installment_config.installment_gloss.as_deref(),
        Some("SIN CUOTAS")
    );
    assert_eq!(val_resp.transbank_response_code.as_deref(), Some("005"));
    assert_eq!(
        val_resp.transbank_response_gloss.as_deref(),
        Some("APROBADO")
    );
    assert!(val_resp.is_terminal_message);
    assert_eq!(
        stream.take_outbound(),
        [
            encode_tcp_frame("0520|2017111611350940|0009|SPDH_DATA|").unwrap(),
            TCP_ACK_FRAME.to_vec()
        ]
        .concat()
    );

    // 4. 1100 -> 1110 display "APROBADO" after hidden 0520
    stream.push_ack();
    stream.push_tcp_frame("1110|00|");
    let disp = client.display_message("0000", 5).expect("1110 ok");
    assert!(disp.success);
    assert_eq!(
        stream.take_outbound(),
        [
            encode_tcp_frame("1100|0000|05|").unwrap(),
            TCP_ACK_FRAME.to_vec()
        ]
        .concat()
    );

    // 5. Reversal 0400 -> 0410 & 0500 -> 0510
    stream.push_ack();
    stream.push_tcp_frame("0410|00|2019062813081650|0010|REVERSA_TX|");
    let rev = client.reversal("2019062813081650").expect("0410 ok");
    assert!(rev.success);
    assert_eq!(rev.spdh_message.as_deref(), Some("REVERSA_TX"));
    let _ = stream.take_outbound();

    stream.push_ack();
    stream.push_tcp_frame("0510|00|2019062813081650|597044440001|S4CAJAHOST000010|||||||||||||||||||||||||||||||||||||||||||||||||000|REVERSA APLICADA|N||0|1||001003005|Y|||");
    let rev_val = client
        .validate("2019062813081650", "SPDH_REV")
        .expect("0510 ok");
    assert!(rev_val.success);
    assert_eq!(
        rev_val.transbank_response_gloss.as_deref(),
        Some("REVERSA APLICADA")
    );
    let _ = stream.take_outbound();
}

#[test]
fn referencia_h2h_extended_0560_stx_and_operational_commands() {
    let stream = MockStream::default();
    let mut client = HostToHostClient::new(Box::new(stream.clone()));

    // 0560 -> 0570 using STX/ETX/LRC framing
    let pipes_20_to_52 = "|".repeat(34);
    let base_64 = format!(
        "0570|00|2017111611350940|597044440001|S4HOST2HOST3DES1|0 |0000|600979B|12100|0|00||5197|001005008|CREDITO||************5197|MC|171116|113521{pipes_20_to_52}005|APROBADO|N||0|1||001005008|Y|||"
    );
    let ext_fields = "1500||VOUCHER PEL|VISA DEBIT|A000000003|VX805|12.34A|SALDO $5000|";
    let sample_0570 = format!("{base_64}{ext_fields}");

    stream.push_bytes(&[ACK]);
    stream.push_bytes(&encode_frame(&sample_0570));

    let req_0560 = H2hExtendedValidationRequest {
        context_id: "2017111611350940".into(),
        spdh_message: "SPDH_EXT".into(),
        commerce_name: "MI TIENDA".into(),
        commerce_address: "MERCED 156".into(),
        commerce_commune: "SANTIAGO".into(),
    };
    let ext_resp = client
        .validate_extended_with_mode(&req_0560, H2hFrameMode::StxEtxLrc)
        .expect("0570 stx ok");
    assert!(ext_resp.base.success);
    assert_eq!(ext_resp.tip_amount, Some(1_500));
    assert_eq!(ext_resp.pel_voucher.as_deref(), Some("VOUCHER PEL"));
    assert_eq!(ext_resp.emv_label.as_deref(), Some("VISA DEBIT"));
    assert_eq!(ext_resp.emv_rid.as_deref(), Some("A000000003"));
    assert_eq!(ext_resp.pinpad_model.as_deref(), Some("VX805"));
    assert_eq!(ext_resp.pinpad_version.as_deref(), Some("12.34A"));
    assert_eq!(ext_resp.prepaid_balance.as_deref(), Some("SALDO $5000"));
    assert_eq!(
        stream.take_outbound(),
        [
            encode_frame("0560|2017111611350940|0008|SPDH_EXT|MI TIENDA|MERCED 156|SANTIAGO|"),
            vec![ACK]
        ]
        .concat()
    );

    // 0600 -> 0610 & 0700 -> 0710
    stream.push_ack();
    stream.push_tcp_frame("0610|00|2017111611350940|0009|BATCH_REQ|");
    let cb = client.close_batch("2017111611350940").expect("0610 ok");
    assert_eq!(cb.command, "0610");
    let _ = stream.take_outbound();

    stream.push_ack();
    let pipes_5_to_60 = "|".repeat(57);
    stream.push_tcp_frame(&format!(
        "0710|00|2017111611350940|597044440001|S4HOST2HOST3DES1{pipes_5_to_60}Y|||"
    ));
    let cbv = client
        .close_batch_validate("2017111611350940", "BATCH_SPDH")
        .expect("0710 ok");
    assert_eq!(cbv.command, "0710");
    assert!(cbv.is_terminal_message);
    let _ = stream.take_outbound();

    // ECHO, ISES, FSES, VOUC, REST
    stream.push_ack();
    stream.push_tcp_frame("ECHO|00|SN1234567890123|TRANSBANK VER. 4.01A|");
    let echo = client.echo().expect("echo ok");
    assert!(echo.success);
    assert_eq!(echo.serial_number.as_deref(), Some("SN1234567890123"));
    assert_eq!(echo.app_data.as_deref(), Some("TRANSBANK VER. 4.01A"));
    let _ = stream.take_outbound();

    stream.push_ack();
    stream.push_tcp_frame("ISES|00|087|");
    let ises = client.start_session().expect("ises ok");
    assert!(ises.success);
    assert_eq!(ises.battery_percent, Some(87));
    let _ = stream.take_outbound();

    stream.push_ack();
    stream.push_tcp_frame("FSES|00|");
    assert!(client.end_session().expect("fses ok").success);
    let _ = stream.take_outbound();

    stream.push_ack();
    stream.push_tcp_frame("VOUC|00|");
    let vouc = client
        .print_voucher(&H2hVoucherPrintRequest {
            timeout_ms: 15_000,
            gloss_1: "IMPRIMIENDO".into(),
            gloss_2: "ESPERE...".into(),
            voucher: "LINEA 1\\nLINEA 2\\c".into(),
        })
        .expect("vouc ok");
    assert!(vouc.success);
    let _ = stream.take_outbound();

    stream.push_ack();
    stream.push_tcp_frame("REST|00|");
    assert!(client.reset_socket().expect("rest ok").success);
}

struct TestPinpadHandler;

impl PinpadEventHandler for TestPinpadHandler {
    fn on_conn(&mut self, serial_number: &str, app_data: &str) -> ConnResponse {
        assert_eq!(serial_number, "SN9988776655");
        assert_eq!(app_data, "TRANSBANK VER. 4.01A");
        ConnResponse::ok(1, "Texto linea 1")
    }

    fn on_reim(&mut self) -> ReimResponse {
        ReimResponse {
            return_code: 0,
            timeout_ms: 5_000,
            gloss_1: "REIMPRESION".into(),
            gloss_2: "OK".into(),
            voucher: "COPIA VOUCHER\\nTOTAL $1000\\c".into(),
        }
    }

    fn on_lkey(&mut self) -> u8 {
        0
    }

    fn on_clsb(&mut self) -> u8 {
        0
    }
}

#[test]
fn referencia_h2h_tcp_server_handles_pinpad_to_register_commands() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");

    let pinpad_thread = thread::spawn(move || {
        let mut peer = TcpH2hTransport::connect(addr).expect("connect");

        // 1. CONN
        peer.write_all(&encode_tcp_frame("CONN|SN9988776655|TRANSBANK VER. 4.01A|").unwrap())
            .unwrap();
        peer.flush().unwrap();
        assert_eq!(read_tcp_frame(&mut peer).unwrap(), H2hPacket::Ack);
        assert_eq!(
            read_tcp_frame(&mut peer).unwrap(),
            H2hPacket::Data("CONN|00|01|Texto linea 1|".to_string())
        );
        peer.write_all(TCP_ACK_FRAME).unwrap();
        peer.flush().unwrap();

        // 2. 0000 Keep-Alive
        peer.write_all(TCP_KEEPALIVE_FRAME).unwrap();
        peer.flush().unwrap();
        assert_eq!(read_tcp_frame(&mut peer).unwrap(), H2hPacket::KeepAlive);

        // 3. REIM
        peer.write_all(&encode_tcp_frame("REIM|").unwrap()).unwrap();
        peer.flush().unwrap();
        assert_eq!(read_tcp_frame(&mut peer).unwrap(), H2hPacket::Ack);
        assert_eq!(
            read_tcp_frame(&mut peer).unwrap(),
            H2hPacket::Data(
                "REIM|00|05000|REIMPRESION|OK|COPIA VOUCHER\\nTOTAL $1000\\c|".to_string()
            )
        );
        peer.write_all(TCP_ACK_FRAME).unwrap();
        peer.flush().unwrap();

        // 4. LKEY
        peer.write_all(&encode_tcp_frame("LKEY|").unwrap()).unwrap();
        peer.flush().unwrap();
        assert_eq!(read_tcp_frame(&mut peer).unwrap(), H2hPacket::Ack);
        assert_eq!(
            read_tcp_frame(&mut peer).unwrap(),
            H2hPacket::Data("LKEY|00|".to_string())
        );
        peer.write_all(TCP_ACK_FRAME).unwrap();
        peer.flush().unwrap();

        // 5. CLSB
        peer.write_all(&encode_tcp_frame("CLSB|").unwrap()).unwrap();
        peer.flush().unwrap();
        assert_eq!(read_tcp_frame(&mut peer).unwrap(), H2hPacket::Ack);
        assert_eq!(
            read_tcp_frame(&mut peer).unwrap(),
            H2hPacket::Data("CLSB|00|".to_string())
        );
        peer.write_all(TCP_ACK_FRAME).unwrap();
        peer.flush().unwrap();
    });

    let (stream, _) = listener.accept().expect("accept");
    let mut transport = TcpH2hTransport::from_stream(stream).expect("from_stream");
    let mut handler = TestPinpadHandler;
    let timeout = Duration::from_secs(5);

    assert!(matches!(
        HostToHostServerHandler::handle_next(&mut transport, &mut handler, timeout).expect("conn"),
        PinpadInboundRequest::Conn { .. }
    ));
    assert_eq!(
        HostToHostServerHandler::handle_next(&mut transport, &mut handler, timeout)
            .expect("keepalive"),
        PinpadInboundRequest::KeepAlive
    );
    assert_eq!(
        HostToHostServerHandler::handle_next(&mut transport, &mut handler, timeout).expect("reim"),
        PinpadInboundRequest::Reim
    );
    assert_eq!(
        HostToHostServerHandler::handle_next(&mut transport, &mut handler, timeout).expect("lkey"),
        PinpadInboundRequest::Lkey
    );
    assert_eq!(
        HostToHostServerHandler::handle_next(&mut transport, &mut handler, timeout).expect("clsb"),
        PinpadInboundRequest::Clsb
    );

    pinpad_thread.join().expect("pinpad thread ok");
}

#[test]
fn referencia_h2h_validations() {
    let stream = MockStream::default();
    let mut client = HostToHostClient::new(Box::new(stream));

    assert!(matches!(
        client.reversal("short"),
        Err(H2hError::Validation(_))
    ));
    assert!(matches!(
        client.display_message("9999", 5),
        Err(H2hError::Validation(_))
    ));
    assert!(matches!(
        client.display_message("0000", 10),
        Err(H2hError::Validation(_))
    ));
    assert!(matches!(
        client.validate("2017111611350940", ""),
        Err(H2hError::Validation(_))
    ));
    assert!(matches!(
        client.print_voucher(&H2hVoucherPrintRequest {
            timeout_ms: 100_000,
            gloss_1: "ok".into(),
            gloss_2: "ok".into(),
            voucher: "ok".into(),
        }),
        Err(H2hError::Validation(_))
    ));
}

#[cfg(feature = "host-to-host-tls")]
#[test]
fn referencia_h2h_tls_config_validates_pem_inputs() {
    use transbank_rust_sdk::host_to_host::H2hTlsConfig;

    let empty = H2hTlsConfig::from_pem_bytes(b"", b"", b"");
    assert!(matches!(empty, Err(H2hError::Tls(_))));

    let missing = H2hTlsConfig::from_pem_files(
        "/nonexistent/server.PEM",
        "/nonexistent/server.key",
        "/nonexistent/CAClient.PEM",
    );
    assert!(matches!(missing, Err(H2hError::Io(_))));
}
