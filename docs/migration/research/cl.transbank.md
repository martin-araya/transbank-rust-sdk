# Investigación: Dependencia `cl.transbank` reportada por `rust-anything analyze`

## Hallazgo
`rust-anything analyze --whole-app` reportó `cl.transbank` como dependencia externa no declarada en `pom.xml` (usada por 1 unidad).

## Verificación en fuentes del repositorio
Al revisar `pom.xml` y los archivos fuente bajo `src/main/java/cl/transbank/`, se confirma que **`cl.transbank` no es una librería externa**, sino el namespace raíz del propio proyecto (`cl.transbank.common`, `cl.transbank.model`, `cl.transbank.util`, `cl.transbank.webpay`, `cl.transbank.patpass`, `cl.transbank.exception`).

## Conclusión
No requiere crate externo de reemplazo. Las únicas dependencias reales declaradas en `pom.xml` para runtime son:
- `org.projectlombok:lombok` (`1.18.46`, scope `provided`) → `derive` macros y constructores/builders en Rust.
- `com.google.code.gson:gson` (`2.14.0`) → `serde` + `serde_json`.
- Biblioteca estándar de Java (`java.net.HttpURLConnection`, `java.util.logging`, `java.nio.charset.StandardCharsets`) → `reqwest`, `tracing`.
