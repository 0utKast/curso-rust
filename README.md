# Curso de Rust — De C/C++ a Producción (Edición Rust 2024)

Repositorio oficial de código fuente, prácticas, desafíos resueltos y materiales del **Curso de Rust** de **Jesús Conde**.

- 🌐 **Portal Central (noticias, lanzamientos y cursos):** [https://videotutoriales.com/](https://videotutoriales.com/)
- 📺 **Lista de reproducción completa en YouTube:** [Curso de Rust (`PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do`)](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do)
- 🧠 **NotebookLM del curso:** [https://tinyurl.com/enlacerust](https://tinyurl.com/enlacerust)
- 📁 **Archivo histórico en Google Drive (Episodios 001–048):** [Carpeta de prácticas](https://drive.google.com/drive/folders/15s9FXgzcrkMujqQQDNl3Pgizltwyv7C8)

---

## Filosofía del Curso
1. **Puente directo desde C y C++ (y accesible desde cero):** comparando gestión de memoria, RAII, *move semantics*, punteros vs. referencias, *templates* vs. *traits/generics* y concurrencia sin *data races*.
2. **Estructura coherente basada en obras de autoridad:** columna vertebral fiel a *The Rust Programming Language, 3rd Edition (2026, Rust 2024)* enriquecida con bibliografía de O'Reilly Learning (*Programming Rust 3rd Ed.*, *Effective Rust*, *Rust for C++ Developers*, *Rust Atomics and Locks*, *Async Rust*, *Rust for Rustaceans*, *Beginning Axum*, *Refactoring to Rust*).
3. **Código 100% verificable y desafíos con solución:** cada episodio a partir del 049 cuenta con un proyecto Cargo compilable, pruebas automatizadas (`cargo test`), auditoría estática (`cargo clippy --all-targets -- -D warnings`) y un desafío práctico resuelto.

---

## Estructura del Repositorio

- [`proyectos_historicos_001_048/`](proyectos_historicos_001_048/) — Código fuente y materiales prácticos importados de los primeros **48 episodios** del curso (Capítulos 1 a 11).
- [`proyectos/`](proyectos/) — Proyectos Cargo verificados en **Rust 2024 Edition** a partir del relanzamiento (Episodio **049** en adelante):
  - [`ep049_lifetimes_y_rust_2024/`](proyectos/ep049_lifetimes_y_rust_2024/) — Lifetimes en profundidad (`'a`, elisión, structs con referencias, `'static`), novedades Rust 2024 (`use<'a>`) y **Desafío 049: Parser *Zero-Copy* de Logs** ([Ver Episodio 49 en YouTube 4K60](https://youtu.be/dKnXTls9_hc)).
  - [`ep050_utility_traits_y_operadores/`](proyectos/ep050_utility_traits_y_operadores/) — Utility Traits (`where`, Blanket Impls, `Drop`, `Deref`, `From`/`Into`, `TryFrom`/`TryInto`, `AsRef`/`Borrow`) y Sobrecarga de Operadores (`std::ops` + `PartialEq`/`Eq` frente a C++) con **Desafío 050: Tipo Matemático `Vec2D` de 16 bytes en Pila** ([Ver Episodio 50 en YouTube 4K60](https://youtu.be/E4MbQ2-duRg)).
  - [`ep051_rustgrep_cli_arquitectura/`](proyectos/ep051_rustgrep_cli_arquitectura/) — Proyecto CLI real `rustgrep` (Parte 1): `std::env::args`, `std::fs::read_to_string`, arquitectura `main.rs`/`lib.rs`, `Config::build`, `ErrorCli`, `Box<dyn Error>`, `stderr` y **Desafío 051: Flags `-i`/`-n`/`-c`, separador `--` y búsqueda *zero-copy*** ([Ver Episodio 51 en YouTube 4K60](https://youtu.be/uDYXHERn10c)).
  - [`ep052_rustgrep_tdd_y_entorno/`](proyectos/ep052_rustgrep_tdd_y_entorno/) — Proyecto CLI real `rustgrep` (Parte 2): TDD (Rojo → Verde → Refactor), `std::env::var` (`RUSTGREP_IGNORE_CASE`), `env::set_var` `unsafe` en Rust 2024 (`error[E0133]`), precedencia CLI > entorno > `false`, separación `stdout`/`stderr`, testabilidad en memoria con `std::io::Write` (`run_with_writers`) y **Desafío 052 (10/10 tests, 0 avisos Clippy, 0 `unsafe`)** ([Ver Episodio 52 en YouTube 4K60](https://youtu.be/MpfRY1cSOew)).
  - [`ep053_rustgrep_produccion_clap_streaming/`](proyectos/ep053_rustgrep_produccion_clap_streaming/) — Proyecto CLI real `rustgrep` (Parte 3 — cierre de trilogía): `clap` v4 declarativo (`default-features = false` + `derive`/`env`/`help`/`usage`), `thiserror` v2 (`ErrorRustgrep`), `anyhow` v1 (`with_context`), streaming `O(1)` RAM con `BufReader`/`BufRead` (`stdin`, `'-'` y multi-archivo), doble red de pruebas (`io::Cursor` + `CARGO_BIN_EXE_rustgrep`) y **Desafío 053 (12/12 tests, 0 avisos Clippy, 0 `unsafe`)** ([Ver Episodio 53 en YouTube 4K60](https://youtu.be/L2UvqB35obg)).
- [`planificacion/`](planificacion/) — Hoja de ruta maestra (`Ep. 049 → 093`), Biblia Visual 4K y Diccionario Fonético.
- [`scripts/`](scripts/) — Herramientas reutilizables de producción 4K (`render_code_slides_4k.py`, `normalizar_y_qa_slides.py`, `automatizar_locucion_es.py`, `build_camtasia_rust.py`, `auditar_tscproj_rust.py`, `subir_youtube_rust.py`).
- [`memoria/`](memoria/MEMORIA_INDICE.md) — Memoria técnica persistente del proyecto (arquitectura de 4 capas L0–L3).

---

## Hoja de Ruta Curricular (Resumen)
- **Episodios 001–048 (Publicados):** Fundamentos, Cargo, Ownership, Borrowing/NLL, Structs, Enums/`Option`/`match`, Módulos, Colecciones (`Vec`, `String`, `HashMap`), Errores, Traits/Genéricos y Testing.
- **Etapa I — Episodios 049–080 (*TRPL 3rd Ed. 2026*):**
  - `049–050`: Lifetimes + Rust 2024 + Utility Traits & Operator Overloading
  - `051–053`: Proyecto CLI `rustgrep` (Cap. 12 + `clap` + `thiserror`/`anyhow`)
  - `054–056`: Closures, Iteradores y *Zero-Cost Abstractions* (Cap. 13)
  - `057–058`: Cargo Workspaces, `rustdoc` y Crates.io (Cap. 14)
  - `059–062`: Smart Pointers (`Box`, `Deref`, `Drop`, `Rc`, `RefCell`, `Weak`) (Cap. 15)
  - `063–066`: Concurrencia sin miedo (`thread`, `mpsc`, `Mutex`/`Arc`, `Send`/`Sync`, `rayon`) (Cap. 16)
  - `067–070`: Programación Asíncrona moderna (`Future`, `async/await`, `Pin`, Tokio) (Cap. 17)
  - `071–073`: `dyn Trait`, *Typestate Pattern* y Pattern Matching avanzado (Caps. 18–19)
  - `074–077`: `unsafe` + Miri, FFI Rust ↔ C/C++, Tipos Avanzados y Macros (Cap. 20)
  - `078–080`: Servidor Web HTTP multihilo desde cero + Graceful Shutdown (Cap. 21)
- **Etapa II — Episodios 081–093 (Maestría O'Reilly en Producción):**
  - `081–083`: Atómicos, *Memory Ordering* y Locks desde cero (*Rust Atomics and Locks*)
  - `084–086`: Rust idiomático, diseño de librerías, `tracing` y `criterion` (*Effective Rust* / *Rust for Rustaceans*)
  - `087–090`: Servicios Web en producción con **Axum + Tokio + SQLx**
  - `091–093`: Migración gradual C/C++ → Rust y **WebAssembly (`wasm-bindgen`)**

---

## Cómo ejecutar y probar un proyecto
```powershell
cd proyectos/ep049_lifetimes_y_rust_2024
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
```
