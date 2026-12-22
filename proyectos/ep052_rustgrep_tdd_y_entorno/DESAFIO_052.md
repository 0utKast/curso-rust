# Desafío Práctico 052 — Precedencia CLI > Entorno, Validación Booleana y Flujos Separados en `rustgrep`

En el **Episodio 052** llevamos **`rustgrep`** a nivel de ingeniería de producción aplicando **TDD (Rojo → Verde → Refactor)**, lectura segura de variables de entorno en **Rust 2024**, separación estricta entre **`stdout`** y **`stderr`**, e inyección de dependencias con **`std::io::Write`**.

## Reto Propuesto
Extiende tu versión de `rustgrep` del Episodio 051 cumpliendo estos requisitos:

1. **Soporte booleano estricto para `RUSTGREP_IGNORE_CASE`:**
   - Aceptar `1`, `true`, `yes`, `si` → `true` (ignorando espacios y mayúsculas).
   - Aceptar cadena vacía, `0`, `false`, `no` → `false`.
   - Cualquier otro valor debe devolver `ErrorCli::VariableEntornoInvalida` sin recurrir jamás al antipatrón `.is_ok()`.
2. **Precedencia explícita `CLI > entorno > false`:**
   - Añadir `-s` / `--case-sensitive` para forzar búsqueda sensible aunque `RUSTGREP_IGNORE_CASE=1` esté exportada.
   - Mantener `-i` / `--ignore-case` para activar la búsqueda insensible aunque el entorno indique `0`.
   - Implementar `Config::build_with_env(args, Option<&str>)` para probar todo sin tocar el entorno global ni usar `unsafe` (`env::set_var` es `unsafe` en Rust 2024).
3. **Separación `stdout` vs. `stderr` con `-m` / `--summary`:**
   - Emitir exclusivamente las coincidencias (o el conteo con `-c`) por `stdout`.
   - Emitir la línea estructurada `[rustgrep] archivo=... patron='...' modo=... lineas=... coincidencias=...` exclusivamente por `stderr` cuando se active `-m` / `--summary`.
4. **Testabilidad en memoria con `io::Write`:**
   - Implementar `run_with_writers<WOut: Write, WErr: Write>(config, stdout, stderr)` y hacer que `run` delegue en `io::stdout().lock()` y `io::stderr().lock()`.
   - Verificar ambos canales en los tests de integración pasando dos `Vec<u8>`.
5. **Batería de verificación:**
   - Los 10 tests de `tests/integration_tests.rs` en verde y cero avisos con `cargo clippy --all-targets -- -D warnings`.

## Solución Verificada
La implementación completa se encuentra en [`src/lib.rs`](src/lib.rs), [`src/main.rs`](src/main.rs) y [`tests/integration_tests.rs`](tests/integration_tests.rs).

```powershell
$env:RUSTGREP_IGNORE_CASE = "1"
cargo run -- -n -m error datos/servidor_demo.log
cargo run -- -s -m error datos/servidor_demo.log
Remove-Item Env:RUSTGREP_IGNORE_CASE
cargo test
cargo clippy --all-targets -- -D warnings
```
