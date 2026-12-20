# Episodio 051 — Proyecto CLI Real `rustgrep` (Parte 1): `main.rs`, `lib.rs`, I/O y Errores

Proyecto verificado en **Rust 2024 Edition** correspondiente al **Episodio 51** del [Curso de Rust de Jesús Conde](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do).

- **Vídeo en YouTube (4K60):** [Episodio 51 — Proyecto CLI Real rustgrep (Parte 1)](https://youtu.be/uDYXHERn10c)
- **Portal Central:** [https://videotutoriales.com/](https://videotutoriales.com/)
- **Repositorio Principal:** [https://github.com/0utKast/curso-rust](https://github.com/0utKast/curso-rust)

## Contenidos Técnicos Cubiertos
1. Lectura de argumentos con `std::env::args()` frente a `argc`/`argv` de C y C++.
2. Lectura de archivos con `std::fs::read_to_string()` y propagación de `io::Error` frente a `FILE*`/`std::ifstream`.
3. Separación arquitectónica entre un binario delgado (`src/main.rs`) y una librería comprobable (`src/lib.rs`).
4. Por qué preferir `Config::build(&args) -> Result<Self, ErrorCli>` frente a `Config::new` con `panic!`.
5. Uso de `Result<(), Box<dyn Error>>` / `Result<usize, Box<dyn Error>>` y lectura del aviso real `#[must_use]`.
6. Búsqueda *zero-copy* con `Coincidencia<'a>`, soporte de flags (`-i`, `-n`, `-c`) y separador `--`.

## Ejecución y Pruebas
```powershell
cargo run -- -i -n error datos/servidor_demo.log
cargo run -- -c error datos/servidor_demo.log
cargo run -- -- -WARN datos/servidor_demo.log
cargo test
cargo clippy --all-targets -- -D warnings
```
