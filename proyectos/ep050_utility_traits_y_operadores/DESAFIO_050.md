# Desafío Práctico 050 — Tipo Matemático `Vec2D` con `std::ops` y Conversiones Idiomáticas

- **Portal Central:** [https://videotutoriales.com/](https://videotutoriales.com/)
- **Repositorio Oficial:** [https://github.com/0utKast/curso-rust](https://github.com/0utKast/curso-rust)

## Enunciado
Diseña en `src/lib.rs` un tipo de pila (`Copy`) llamado `Vec2D { pub x: f64, pub y: f64 }` que combine el poder de los *Utility Traits* de Rust sin coste en tiempo de ejecución:

1. **Propiedad y semántica IEEE 754:**
   - Deriva `Debug, Clone, Copy, Default, PartialEq` (explicando por qué `Eq` no es válido cuando hay `f64`).
2. **Sobrecarga de operadores (`std::ops`):**
   - `Add` (`a + b`) y `Sub` (`a - b`) por valor (`Copy`).
   - Multiplicación escalar conmutativa: `Mul<f64> for Vec2D` (`v * k`) **y** `Mul<Vec2D> for f64` (`k * v`).
   - `Neg` (`-v`), `AddAssign` (`a += b`) e `Index<usize>` (`v[0]` -> `x`, `v[1]` -> `y`, `panic!` si el índice `>= 2`).
3. **Conversiones idiomáticas y formato:**
   - `From<(f64, f64)>` y `From<[f64; 2]>`.
   - `TryFrom<&str>` para parsear `"x, y"` devolviendo `Result<Vec2D, ErrorVec2D>`.
   - `fmt::Display` mostrando `"(x.xx, y.yy)"` (y heredando automáticamente el blanket `ResumenTecnico`).
   - Función genérica `integrar_movimiento<V: Into<Vec2D>>(posicion: V, velocidad: V, dt: f64) -> Vec2D`.

## Verificación
```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```
