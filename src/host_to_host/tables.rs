//! Tablas oficiales de consulta para **Host-to-Host Pinpad WiFi**.

/// Traduce una abreviatura de marca de 2 letras Host-to-Host a su nombre comercial (*Tabla de marcas de tarjetas*).
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::host_to_host::h2h_card_brand_name;
///
/// assert_eq!(h2h_card_brand_name("VI"), Some("VISA"));
/// assert_eq!(h2h_card_brand_name("DB"), Some("DEBITO"));
/// ```
pub fn h2h_card_brand_name(abbr: &str) -> Option<&'static str> {
    match abbr.trim().to_ascii_uppercase().as_str() {
        "VI" => Some("VISA"),
        "MC" => Some("MASTERCARD"),
        "DC" => Some("DINERS"),
        "AX" => Some("AMEX"),
        "MG" => Some("MAGNA"),
        "TP" => Some("PRESTO"),
        "TM" => Some("MAS"),
        "TC" => Some("CMR"),
        "TR" => Some("RIPLEY"),
        "MT" => Some("MAESTRO"),
        "EL" => Some("ELECTRON"),
        "DB" => Some("DEBITO"),
        _ => None,
    }
}

/// Traduce un código de tipo de tarjeta Host-to-Host (*Tabla de tipo de tarjeta*: `CR`, `DB`, `NB` o vacío).
pub fn h2h_card_type_name(code: &str) -> &'static str {
    match code.trim().to_ascii_uppercase().as_str() {
        "CR" => "CREDITO",
        "DB" => "DEBITO",
        "NB" => "NO BANCARIA",
        "" => "Se despliega Menú en PINPAD.",
        _ => "TIPO DE TARJETA DESCONOCIDO",
    }
}

/// Traduce un código numérico de respuesta de comando Host-to-Host (`00`, `84..=99`) a su glosa oficial.
pub fn h2h_command_response_message(code: u8) -> &'static str {
    match code {
        0 => "RESPUESTA OK",
        84 => "NO EXISTE CODIGO DE MENSAJE",
        86 => "ERROR DE LECTURA.",
        87 => "PINPAD SIN MASTER KEY",
        89 => "TRANSACCIÓN DECLINADA POR LA TARJETA CHIP",
        90 => "TARJETA NO PERMITIDA PARA EL MODO SELECCIONADO",
        91 => "ERROR CANTIDAD DE CUOTAS",
        92 => "NO COINCIDE CON TARJETA DE PRIMER “TAPEO”",
        93 => "ERROR DE MONTO MÍNIMO",
        94 => "ERROR DE VALIDACIÓN MONTO VUELTO",
        95 => "ERROR ID DE CONTEXTO",
        96 => "NO COINCIDE LOS 4 ULTIMOS DIGITOS",
        97 => "LA TRANSACCIÓN NO PERMITE REVERSA",
        98 => "ERROR DE FORMATO DEL MENSAJE",
        99 => "CANCELACIÓN DEL COMANDO A TRAVÉS DE LA TECLA [CANCEL] / TIMEOUT",
        _ => "ERROR DESCONOCIDO",
    }
}

/// Traduce un código de mensaje predefinido de 4 dígitos (`1100`) al texto mostrado en el Pinpad.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::host_to_host::h2h_display_message;
///
/// assert_eq!(h2h_display_message("0000"), Some("APROBADO"));
/// assert_eq!(h2h_display_message("0003"), Some("NIVEL DE BATERIA BAJO"));
/// ```
pub fn h2h_display_message(code: &str) -> Option<&'static str> {
    match code.trim() {
        "0000" => Some("APROBADO"),
        "0001" | "0002" | "0016" | "0017" => Some("ERROR INTERNO DE MENSAJERIA"),
        "0003" => Some("NIVEL DE BATERIA BAJO"),
        "0004" | "0010" => Some("CANCELACION DE OPERACIÓN"),
        "0005" => Some("EMISOR NO DISPONIBLE"),
        "0006" => Some("TERMINAL NO DISPONIBLE"),
        "0007" => Some("NO HAY CONFIRMACION"),
        "0008" => Some("ERROR EN OPERACIÓN CON POS"),
        "0009" => Some("MAXIMO INTENTOS SUPERADOS CONEXIÓN SWITCH SERVER"),
        "0011" => Some("MEDIOS DE PAGO NO DISPONIBLES"),
        "0014" | "0015" => Some("ERROR INTERNO DE SISTEMA"),
        "0018" => Some("TRANSACCION DE VENTA INEXISTENTE"),
        "0019" => Some("TRANSACCION ORIGINAL NO ES UNA VENTA"),
        "0020" => Some("TRANSACCION ORIGINAL NO TERMINADA"),
        "0021" => Some("TRANSACCION PENDIENTE EMISOR"),
        "0022" => Some("MONTO A ANULAR MAYOR AL MONTO DE VENTA"),
        "0023" => Some("MONTO A ANULAR DISTINTO AL MONTO DE VENTA"),
        "0024" => Some("TARJETA NO PERMITIDA"),
        "0025" | "0026" => Some("ERROR RESPUESTA TERMINAL"),
        _ => None,
    }
}
