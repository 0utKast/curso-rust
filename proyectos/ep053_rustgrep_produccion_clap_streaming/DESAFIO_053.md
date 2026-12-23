# Desafío Práctico 053 — Llevar `rustgrep` a Producción con `clap`, `thiserror`, `anyhow` y `BufReader`

En el **Episodio 053** cerramos la trilogía de **`rustgrep`** sustituyendo el parseo manual y la lectura completa en memoria por las herramientas estándar de la industria en **Rust 2024 Edition**.

## Reto Propuesto
Extiende tu versión de `rustgrep` del Episodio 052 cumpliendo estos cinco requisitos:

1. **Parseo declarativo con `clap` v4 (`derive` + `env`):**
   - Definir `struct Cli` con `#[derive(Parser)]`, `-i`/`--ignore-case` leyendo `RUSTGREP_IGNORE_CASE`, `-s`/`--case-sensitive` con prioridad sobre `-i` y entorno, `-n`/`--line-number`, `-c`/`--count`, `-m`/`--summary`, `patron` y `archivos: Vec<PathBuf>`.
2. **Errores de librería con `thiserror` y contexto de aplicación con `anyhow`:**
   - Modelar `ErrorRustgrep` (`PatronVacio`, `AbrirArchivo`, `LeerFlujo`, `EscribirSalida`) en `src/lib.rs`.
   - Mantener `src/main.rs` como un adaptador mínimo que devuelve `anyhow::Result<()>` y encadena contexto con `.with_context(...)`.
3. **Búsqueda en streaming con `BufReader` y `BufRead` ($O(1)$ en RAM):**
   - Implementar `buscar_en_lector<R: BufRead, WOut: Write>` reutilizando un único buffer `String` (`buffer.clear()` + `read_line`).
4. **Múltiples archivos y lectura desde `stdin`:**
   - Si no se pasan archivos (o se usa `-`), leer de `stdin`.
   - Si se pasan varios archivos, prefijar cada línea coincidente (o el conteo con `-c`) con `ruta:`.
5. **Doble red de verificación (`12/12` tests + Clippy 0 avisos):**
   - Tests rápidos en memoria con `io::Cursor` + `Vec<u8>` y tests de extremo a extremo ejecutando el binario compilado con `CARGO_BIN_EXE_rustgrep`.

## Solución Verificada
La implementación completa se encuentra en [`src/lib.rs`](src/lib.rs), [`src/main.rs`](src/main.rs) y [`tests/integration_tests.rs`](tests/integration_tests.rs).

```powershell
"INFO ok`nERROR timeout`nerror red" | cargo run --quiet -- -i -n -m error
cargo run --quiet -- -i -n -m error datos/servidor_demo.log datos/api_demo.log
cargo run --quiet -- error datos/no_existe.log
cargo test
cargo clippy --all-targets -- -D warnings
```
