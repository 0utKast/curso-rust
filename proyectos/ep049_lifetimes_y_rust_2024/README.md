# Episodio 049 — Lifetimes en Profundidad y Novedades de Rust 2024 Edition

Proyecto práctico oficial del **Episodio 049** del [Curso de Rust](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do) en [videotutoriales.com](https://videotutoriales.com/).

## Contenidos cubiertos
- Cierre del Capítulo 10 (Sección 10.3) de *The Rust Programming Language, 3rd Ed. (2026)*.
- Cómo previenen los *lifetimes* (`'a`) los *dangling pointers* de C/C++ en compilación.
- Las 3 reglas de elisión de lifetimes, structs con referencias (`Extracto<'a>`), lifetimes independientes (`'a`, `'b`) y `'static`.
- Combinación de genéricos, *trait bounds* y lifetimes.
- Novedad de **Rust 2024 Edition**: captura explícita en RPIT con `impl Iterator<Item = &'a str> + use<'a>`.
- **Desafío 049:** Parser *zero-copy* de logs estructurados (`DESAFIO_049.md`).

## Comandos de verificación
```powershell
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
```
