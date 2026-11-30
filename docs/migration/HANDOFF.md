# Handoff — Checkpoint 4 (Waves 0–3 Completas, Listo para Cutover)

- **Estado**: Las **4 oleadas (19 piezas / 21 unidades)** están portadas a Rust en [`rust/app`](file:///Users/martin/Desktop/projects/github/transbank-sdk-java/rust/app/Cargo.toml) (`transbank-rust-sdk`).
- **Validación**:
  - `rust/string-utils-rs`: `rust-anything gate` pasó (211/211).
  - `rust/validation-rs`: `rust-anything gate` pasó (659/659).
  - `rust/app`: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features` (**20/20 tests OK**) y `cargo doc --no-deps` sin warnings.
- **Siguiente paso (Cutover opcional)**:
  1. Promover `rust/app` a la raíz del repositorio (`Cargo.toml`, `src/`, `tests/`) y retirar el código Java de referencia (`src/main/java`, `pom.xml`) y los crates JNI temporales (`rust/string-utils-rs`, `rust/validation-rs`) si ya no se necesitan.
  2. Actualizar `README.md` para Rust (`transbank-rust-sdk`), hacer commit en `main` y push a `git@github.com:martin-araya/transbank-rust-sdk.git`.
- **Archivos clave**: [MAP.md](MAP.md), [DECISIONS.md](DECISIONS.md), [GLOSSARY.md](GLOSSARY.md), [RULES.md](RULES.md), [PORT_MAP.md](PORT_MAP.md).
