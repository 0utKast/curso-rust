# Desafío 049 — Parser *Zero-Copy* de Logs Estructurados

## Enunciado
En C y C++, un parser de logs de alto rendimiento suele devolver punteros o `std::string_view` apuntando al búfer original de entrada para evitar miles de `malloc`/`std::string` en el *heap*. El riesgo clásico en C/C++ es que si alguien libera el búfer mientras el objeto `RegistroLog` sigue vivo, se produce un *Use-After-Free* silencioso.

Tu reto en Rust consiste en implementar dos funciones **100% zero-copy** (sin reservar `String` en *heap*):

1. `parsear_log_zero_copy<'a>(linea: &'a str) -> Option<RegistroLog<'a>>`
   - Entrada esperada: `[TIMESTAMP] NIVEL modulo: mensaje` (teniendo en cuenta que el propio mensaje puede contener `:`).
   - Debe devolver `None` si el formato es inválido o cualquiera de los 4 campos queda vacío.
2. `filtrar_errores_zero_copy<'a>(logs_crudos: &'a str, nivel_objetivo: &str) -> Vec<RegistroLog<'a>>`
   - Demuestra **lifetimes independientes**: aunque `nivel_objetivo` sea un `String` temporal que se destruye justo después de filtrar, el `Vec<RegistroLog<'a>>` resultante debe seguir siendo válido mientras viva `logs_crudos` (`'a`).

## Pistas
- Usa `strip_prefix('[')` y `split_once(']')` / `split_once(':')`.
- Observa por qué `RegistroLog<'a>` exige la etiqueta `'a` en su definición de `struct`.
- Verifica tu solución ejecutando `cargo test` y `cargo clippy --all-targets -- -D warnings`.

## Solución Verificada
La solución completa y comentada se encuentra en [`src/lib.rs`](src/lib.rs) y sus pruebas automatizadas en [`tests/integration_tests.rs`](tests/integration_tests.rs).
