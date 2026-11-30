//! Tablas oficiales de códigos de respuesta y marcas de tarjeta para POS Integrado y Autoservicio.

/// Traduce un código numérico de 2 dígitos de **POS Integrado** (`00`..`95`) a su glosa oficial.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::pos::tables::response_message;
///
/// assert_eq!(response_message(0), "Aprobado");
/// assert_eq!(response_message(78), "Esperando Leer Tarjeta");
/// ```
pub fn response_message(code: u8) -> &'static str {
    match code {
        0 => "Aprobado",
        1 => "Rechazado",
        2 => "Host no Responde",
        3 => "Conexión Fallo",
        4 => "Transacción ya Fue Anulada",
        5 => "No existe Transacción para Anular",
        6 => "Tarjeta no Soportada",
        7 => "Transacción Cancelada desde el POS",
        8 => "No puede Anular Transacción Débito",
        9 => "Error Lectura Tarjeta",
        10 => "Monto menor al mínimo permitido",
        11 => "No existe venta",
        12 => "Transacción No Soportada",
        13 => "Debe ejecutar cierre",
        14 => "No hay Tono",
        15 => "Archivo BITMAP.DAT no encontrado. Favor cargue",
        16 => "Error Formato Respuesta del HOST",
        17 => "Error en los 4 últimos dígitos.",
        18 => "Menú invalido",
        19 => "ERROR_TARJ_DIST",
        20 => "Tarjeta Invalida",
        21 => "Anulación. No Permitida",
        22 => "TIMEOUT",
        24 => "Impresora Sin Papel",
        25 => "Fecha Invalida",
        26 => "Debe Cargar Llaves",
        27 => "Debe Actualizar",
        60 => "Error en Armado de Solicitud",
        61 => "Problema con el Pinpad interno",
        62 => "Error al Procesar la Respuesta del Host",
        65 => "Superó Número Máximo de Ventas, Debe Ejecutar Cierre",
        67 => "Error Genérico, Falla al Ingresar Montos",
        68 => "Error de formato Campo de Boleta MAX 6",
        70 => "Error de Largo Campo de Impresión",
        71 => "Error de Monto Venta, Debe ser Mayor que 0",
        72 => "Terminal ID no configurado",
        73 => "Debe Ejecutar CIERRE",
        74 => "Comercio no tiene Tarjetas Configuradas",
        75 => "Supero Número Máximo de Ventas, Debe Ejecutar CIERRE",
        76 => "Debe Ejecutar Cierre",
        77 => "Debe Ejecutar Cierre",
        78 => "Esperando Leer Tarjeta",
        79 => "Solicitando Confirmar Monto",
        80 => "Selección de Cuotas",
        81 => "Solicitando Ingreso de Clave",
        82 => "Enviando transacción al Host",
        88 => "Error Cantidad Cuotas",
        93 => "Declinada",
        94 => "Error al Procesar Respuesta",
        95 => "Error al Imprimir TASA",
        _ => "Código de respuesta desconocido",
    }
}

/// Traduce un código numérico de 2 dígitos de **POS Autoservicio** (`00..15`, `80..93`) a su glosa oficial.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::pos::tables::autoservicio_response_message;
///
/// assert_eq!(autoservicio_response_message(0), "Aprobado");
/// assert_eq!(autoservicio_response_message(90), "Inicialización Exitosa");
/// ```
pub fn autoservicio_response_message(code: u8) -> &'static str {
    match code {
        0 => "Aprobado",
        1 => "Rechazado",
        2 => "Autorizador no Responde",
        3 => "Conexión Fallo",
        4 => "Transacción ya fue anulada",
        5 => "No existe transacción para anular",
        6 => "Tarjeta no soportada",
        7 => "Transacción cancelada",
        8 => "No puede Anular Transacción Débito",
        9 => "Error Lectura Tarjeta",
        10 => "Monto menor al mínimo permitido",
        11 => "No existe venta",
        12 => "Transacción No Soportada",
        13 => "Debe ejecutar cierre",
        14 => "Error Encriptando PAN (BCYCLE)",
        15 => "Error Operando con Débito (BCYCLE)",
        80 => "Solicitando Conformar Monto",
        81 => "Solicitando Ingreso de Clave",
        82 => "Enviando transacción al Autorizador",
        83 => "Selección menú crédito/redcompra",
        84 => "Opere tarjeta",
        85 => "Selección de cuotas",
        86 => "Ingreso de cuotas",
        87 => "Confirmación de cuotas",
        88 => "Aceptar consulta cuotas",
        89 => "Opción mes de gracia",
        90 => "Inicialización Exitosa",
        91 => "Inicialización Fallida",
        92 => "Lector no Conectado",
        93 => "Consultando cuota al Autorizador",
        _ => "Código de respuesta desconocido",
    }
}

/// Traduce una abreviatura de 2 letras de marca POS (`VI`, `MC`, `DB`, etc.) a su nombre comercial.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::pos::tables::card_brand_name;
///
/// assert_eq!(card_brand_name("vi"), Some("VISA"));
/// assert_eq!(card_brand_name("DB"), Some("REDCOMPRA"));
/// ```
pub fn card_brand_name(abbreviation: &str) -> Option<&'static str> {
    match abbreviation.trim().to_ascii_uppercase().as_str() {
        "VI" => Some("VISA"),
        "MC" => Some("MASTERCARD"),
        "CA" => Some("CABAL"),
        "CR" => Some("CREDENCIAL"),
        "AX" => Some("AMEX"),
        "CE" => Some("CERRADA"),
        "DC" => Some("DINNERS"),
        "TP" => Some("PRESTO"),
        "MG" => Some("MAGNA"),
        "TM" => Some("MAS (CENCOSUD)"),
        "RP" => Some("RIPLEY"),
        "EX" => Some("EXTRA"),
        "TC" => Some("CMR"),
        "DB" => Some("REDCOMPRA"),
        _ => None,
    }
}
