# Episodio 050 — Utility Traits y Sobrecarga de Operadores `std::ops` frente a C++

Proyecto verificado en **Rust 2024 Edition** correspondiente al **Episodio 50** del [Curso de Rust de Jesús Conde](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do).

- **Vídeo en YouTube (4K60):** [Episodio 50 — Utility Traits y Operadores std::ops](https://youtu.be/E4MbQ2-duRg)
- **Portal Central:** [https://videotutoriales.com/](https://videotutoriales.com/)
- **Repositorio Principal:** [https://github.com/0utKast/curso-rust](https://github.com/0utKast/curso-rust)

## Contenidos Técnicos Cubiertos
1. Cláusulas `where` y *Blanket Implementations* (`ResumenTecnico` para todo `T: Display + Debug`).
2. `Drop` y RAII determinista en orden LIFO frente a destructores C++ (`~T()`), más `std::mem::drop` y error `E0040`.
3. `Deref<Target = str>` y *Deref Coercion* automática en argumentos de función.
4. `From`/`Into` y `TryFrom`/`TryInto` frente a constructores implícitos de C++.
5. `AsRef<T>` frente a `Borrow<T>` (consultas *zero-allocation* en `HashMap`).
6. Sobrecarga de operadores (`std::ops::Add`, `Sub`, `Mul`, `Neg`, `AddAssign`, `Index`) y por qué `f64` solo implementa `PartialEq` y no `Eq`.

## Ejecución y Pruebas
```powershell
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
```
