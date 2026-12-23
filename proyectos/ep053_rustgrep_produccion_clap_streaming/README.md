# Episodio 053 — CLI de Producción con `clap`, `thiserror`, `anyhow` y `BufReader` (`rustgrep v3`)

Proyecto verificado en **Rust 2024 Edition** correspondiente al **Episodio 53** del [Curso de Rust de Jesús Conde](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do).

- **Portal Central:** [https://videotutoriales.com/](https://videotutoriales.com/)
- **Repositorio Principal:** [https://github.com/0utKast/curso-rust](https://github.com/0utKast/curso-rust)

## Contenidos Técnicos Cubiertos
1. Parseo declarativo de argumentos con **`clap` v4** (`derive` + `env`), `--help`/`--version` automáticos y override `-s` sobre `RUSTGREP_IGNORE_CASE`.
2. Separación profesional de errores: **`thiserror` v2** para errores tipados en `src/lib.rs` (`ErrorRustgrep`) frente a **`anyhow` v1** con `.with_context(...)` en `src/main.rs`.
3. Streaming real de memoria constante $O(1)$ con **`BufReader` / `BufRead`**, reutilizando un único `String` (`buffer.clear()` + `read_line`).
4. Soporte de **`stdin` por tubería** (sin archivos o con `-`) y **búsqueda multi-archivo** prefijando cada línea con su origen (`datos/servidor_demo.log` y `datos/api_demo.log`).
5. Doble estrategia de pruebas: tests instantáneos en memoria (`io::Cursor` + `Vec<u8>`) y tests reales sobre el binario compilado con `std::process::Command::new(env!("CARGO_BIN_EXE_rustgrep"))`.

## Ejecución y Pruebas
```powershell
cargo run --quiet -- --help
"INFO ok`nERROR timeout`nerror red" | cargo run --quiet -- -i -n -m error
cargo run --quiet -- -i -n -m error datos/servidor_demo.log datos/api_demo.log
cargo run --quiet -- error datos/no_existe.log
cargo test
cargo clippy --all-targets -- -D warnings
```
