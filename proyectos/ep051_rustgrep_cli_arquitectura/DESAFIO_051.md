# Desafío Práctico 051 — Endurecer la CLI `rustgrep` (Flags, Separador `--` y Formato de Salida)

En el **Episodio 051** construimos la primera versión profesional de **`rustgrep`** separando un `main.rs` delgado de la lógica comprobable en `lib.rs`, evitando `expect`/`unwrap` en errores esperables y devolviendo errores tipados (`ErrorCli`) o `Box<dyn Error>`.

## Reto Propuesto
Extiende la herramienta base (`rustgrep`) para soportar de forma segura y testeable:

1. **Flags cortos y largos en cualquier orden antes de los posicionales:**
   - `-i` / `--ignore-case`: búsqueda insensible a mayúsculas.
   - `-n` / `--line-number`: prefijar cada coincidencia con `numero:`.
   - `-c` / `--count`: mostrar únicamente el número total de coincidencias.
2. **Separador explícito `--`:**
   - Permitir buscar patrones que comiencen por guion (por ejemplo: `rustgrep -- -WARN datos/servidor_demo.log`) sin confundirlos con flags desconocidos.
3. **Validación estricta con `ErrorCli`:**
   - Diferenciar `FaltanArgumentos`, `FlagDesconocido(String)`, `ArgumentosSobrantes(Vec<String>)` y `PatronVacio`.
4. **Arquitectura *zero-copy*:**
   - Devolver `Vec<Coincidencia<'a>>` prestando directamente los slices del texto cargado en memoria.
5. **Batería de verificación:**
   - Todos los tests de integración (`tests/integration_tests.rs`) en verde y cero avisos con `cargo clippy --all-targets -- -D warnings`.

## Solución Verificada
La implementación completa se encuentra en [`src/lib.rs`](src/lib.rs), [`src/main.rs`](src/main.rs) y [`tests/integration_tests.rs`](tests/integration_tests.rs).

```powershell
cargo run -- -i -n error datos/servidor_demo.log
cargo run -- -c error datos/servidor_demo.log
cargo run -- -- -WARN datos/servidor_demo.log
cargo test
cargo clippy --all-targets -- -D warnings
```
