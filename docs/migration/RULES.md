# Port rules

Behavior the port must keep exactly, learned from corrections. Every agent prompt rust-anything writes includes these rules. Edit them by hand, or add one with `rust-anything rules --add`.

- Preserve Java String.trim() (code points <= U+0020) and UTF-16 length checks in ValidationUtil ports
- Preserve Gson LOWER_CASE_WITH_UNDERSCORES field naming and skip null fields on serialization
- Always run Maven baseline commands with -Dmaven.compiler.proc=full on OpenJDK 25 for Lombok
