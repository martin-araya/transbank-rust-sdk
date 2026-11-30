# Migration Map (`transbank-sdk-java` → `transbank-rust-sdk`)

- **Objetivo**: Migrar el SDK completo de Transbank Java (`v6.2.1`, 104 archivos, 3.269 LOC, 54 tests JUnit) a un crate puro Rust (`transbank-rust-sdk`) usando `rust-anything`.
- **Decisiones**: Ver [DECISIONS.md](DECISIONS.md) (`ADR-001` a `ADR-007`).
- **Glosario**: Ver [GLOSSARY.md](GLOSSARY.md).
- **Reglas**: Ver [RULES.md](RULES.md) (gestionado con `rust-anything rules`).
- **Estado medido generado**: Ver [PORT_MAP.md](PORT_MAP.md) (`rust-anything map --write`).
- **Fuera de alcance**: `.devcontainer/` y `.github/` específicos de Maven Central / SonarCloud del repo Java original; soporte de Java `< 8`.

## Plan de Unidades por Oleada (Waves 0–3)

### Wave 0 — Núcleo, Modelos Base y Excepción Raíz
| Pieza / Unidad | LOC | Estado | Notas / Resultado |
| --- | ---: | --- | --- |
| `src/main/java/cl/transbank/common/` + `src/main/java/cl/transbank/model/` *(tangled)* | 294 | `done` | Portado a `rust/app/src/{common,model}.rs`; `cargo test` ok (ADR-006 aplicado) |
| `src/main/java/cl/transbank/exception/` | 40 | `done` | Portado a `rust/app/src/exception.rs` (`TransbankError`) |
| `src/main/java/cl/transbank/patpass/responses/` | 111 | `done` | Portado a `rust/app/src/patpass/responses.rs` |
| `src/main/java/cl/transbank/webpay/oneclick/model/` | 69 | `done` | Portado a `rust/app/src/webpay/oneclick/model.rs` (ADR-006 aplicado) |

### Wave 1 — Requests, Responses y Excepciones de Productos
| Pieza / Unidad | LOC | Estado | Notas / Resultado |
| --- | ---: | --- | --- |
| `src/main/java/cl/transbank/patpass/model/` | 42 | `done` | `rust/app/src/patpass/model.rs` (`PatpassOptions`, `PatPassInfo`) |
| `src/main/java/cl/transbank/patpass/requests/` | 102 | `done` | `rust/app/src/patpass/requests.rs` (conserva `@SerializedName` camelCase) |
| `src/main/java/cl/transbank/webpay/common/` | 73 | `done` | `rust/app/src/webpay/common.rs` (`WebpayOptions`, capture/refund requests) |
| `src/main/java/cl/transbank/webpay/exception/` | 159 | `done` | `rust/app/src/webpay/exception.rs` (`WebpayError`, `WebpayErrorKind`) |
| `src/main/java/cl/transbank/webpay/oneclick/requests/` | 65 | `done` | `rust/app/src/webpay/oneclick/requests.rs` |
| `src/main/java/cl/transbank/webpay/oneclick/responses/` | 144 | `done` | `rust/app/src/webpay/oneclick/responses.rs` |
| `src/main/java/cl/transbank/webpay/transaccioncompleta/model/` + `requests/` *(tangled)* | 172 | `done` | `rust/app/src/webpay/transaccioncompleta/{model,requests}.rs` (ADR-006 aplicado) |
| `src/main/java/cl/transbank/webpay/webpayplus/requests/` | 30 | `done` | `rust/app/src/webpay/webpayplus/requests.rs` |
| `src/main/java/cl/transbank/webpay/webpayplus/responses/` | 102 | `done` | `rust/app/src/webpay/webpayplus/responses.rs` |

### Wave 2 — Infraestructura (`util/`) y Responses Complejas
| Pieza / Unidad | LOC | Estado | Notas / Resultado |
| --- | ---: | --- | --- |
| `src/main/java/cl/transbank/util/` *(Start Here #1)* | 583 | `done` | `string-utils-rs` (211/211 gate pass), `validation-rs` (659/659 gate pass) + `rust/app/src/util/{json,http,api_resource}.rs` (`reqwest` + `blocking` + `wiremock` tests ok) |
| `src/main/java/cl/transbank/webpay/transaccioncompleta/responses/` | 236 | `done` | `rust/app/src/webpay/transaccioncompleta/responses.rs` |

### Wave 3 — Fachadas Públicas del SDK
| Pieza / Unidad | LOC | Estado | Notas / Resultado |
| --- | ---: | --- | --- |
| `src/main/java/cl/transbank/patpass/` | 72 | `done` | `rust/app/src/patpass/inscription.rs` (`Inscription`, `PatpassStartInput`) |
| `src/main/java/cl/transbank/webpay/webpayplus/` | 184 | `done` | `rust/app/src/webpay/webpayplus/transaction.rs` (`Transaction`, `MallTransaction`) |
| `src/main/java/cl/transbank/webpay/oneclick/` | 264 | `done` | `rust/app/src/webpay/oneclick/client.rs` (`MallInscription`, `MallTransaction`, `MallBinInfo`) |
| `src/main/java/cl/transbank/webpay/transaccioncompleta/` | 527 | `done` | `rust/app/src/webpay/transaccioncompleta/client.rs` (`FullTransaction`, `MallFullTransaction`) |

## Checkpoints
- **Checkpoint 0**: Repo Git reiniciado + `rust/` scaffolding + `front-door --library` compilando.
- **Checkpoint 1**: Wave 0 completa y `gate` pasando en todas sus piezas.
- **Checkpoint 2**: Wave 1 completa y `gate` pasando.
- **Checkpoint 3**: Wave 2 (`util/` + `transaccioncompleta/responses/`) completa y `gate` pasando.
- **Checkpoint 4**: Wave 3 + `app lift` + 100% de tests en Rust pasando con `cargo test`.
