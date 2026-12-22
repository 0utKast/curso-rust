# Episodio 052 — Proyecto CLI `rustgrep` (Parte 2): TDD, Variables de Entorno y `stderr` frente a C++

Proyecto verificado en **Rust 2024 Edition** correspondiente al **Episodio 52** del [Curso de Rust de Jesús Conde](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do).

- **Vídeo en YouTube (4K60):** [Episodio 52 — Proyecto CLI rustgrep (Parte 2)](https://youtu.be/MpfRY1cSOew)
- **Portal Central:** [https://videotutoriales.com/](https://videotutoriales.com/)
- **Repositorio Principal:** [https://github.com/0utKast/curso-rust](https://github.com/0utKast/curso-rust)

## Contenidos Técnicos Cubiertos
1. Ciclo **TDD (Rojo → Verde → Refactor)** aplicando la búsqueda sensible e insensible *zero-copy* con `buscar<'a>`.
2. Lectura segura de variables de entorno (`RUSTGREP_IGNORE_CASE`) con `std::env::var` y por qué `std::env::set_var` exige `unsafe` en **Rust 2024** (`error[E0133]`).
3. La trampa clásica de usar `.is_ok()` en variables booleanas y cómo resolverla con `interpretar_booleano_entorno`.
4. Precedencia profesional **CLI (`-i`/`-s`) > variable de entorno > valor por defecto (`false`)** mediante `Config::build_with_env`.
5. Separación estricta de **`stdout`** (datos) y **`stderr`** (diagnósticos con `-m`/`--summary`) para no romper tuberías (*pipes*) ni redirecciones.
6. Inyección de dependencias con **`std::io::Write`** (`run_with_writers`) para comprobar ambos flujos en memoria con `Vec<u8>`.

## Ejecución y Pruebas
```powershell
$env:RUSTGREP_IGNORE_CASE = "1"
cargo run -- -n -m error datos/servidor_demo.log
cargo run -- -s -m error datos/servidor_demo.log
Remove-Item Env:RUSTGREP_IGNORE_CASE
cargo test
cargo clippy --all-targets -- -D warnings
```
