# Diccionario Fonético y Prosódico de Rust para ElevenLabs (`CursoRust`)

**Voz obligatoria:** Jesús Conde PVC (`Ktc4t7ceezAxKSLnym7E`) · **Modelo obligatorio:** `eleven_multilingual_v2` (nunca `eleven_v4`).

Este diccionario evita pronunciaciones literales erróneas en español, sílabas parásitas en siglas o lectura antinatural de símbolos de código en los archivos `locucion_elevenlabs_*.txt`.

---

## 1. Reglas Generales de Redacción para Voz
1. **No leer puntuación de código literal salvo cuando aporte valor didáctico:** en locución, sustituir `->` por *"devuelve"* o *"hacia"*, `::` por *"doble dos puntos"* o simplemente *"de"* (*"String from"*), y evitar cadenas de símbolos como `&'a mut T` sin verbalizarlos.
2. **Siglas universalmente lexicalizadas:** `CPU`, `GPU`, `RAM`, `API`, `CLI`, `HTTP`, `TCP`, `FFI`, `HTML`, `JSON`, `CSV`, `UTF-8`, `RAII`, `TDD`, `AST` se escriben tal cual en mayúsculas (no deletrear `G-E-P-E-U`).
3. **Longitud de segmentos:** máximo **`2600` caracteres** por fragmento alineado a bloques del guion, manteniendo puntuación natural (comas y puntos cortos) para una prosodia pausada y docente.

---

## 2. Tabla Fonética de Términos de Rust

| Término en Código / Texto | Escritura Recomendada en `locucion_elevenlabs_*.txt` | Nota Didáctica / Prosódica |
| :--- | :--- | :--- |
| `Rust` / `rustc` | `Rust` / `rast-cé` (o `el compilador de Rust`) | `eleven_multilingual_v2` pronuncia bien `Rust` en contexto español |
| `Cargo` / `Cargo.toml` | `Cargo` / `Cargo punto toml` | Natural en español |
| `crate` / `crates.io` | `crate` / `crates punto i o` (probar en preview; si suena literal *crate*, usar `creit`) | Verificar primera aparición en Ep. 049 |
| `trait` / `traits` | `trait` / `traits` (si ElevenLabs lo lee demasiado castellano, usar `treit` / `treits`) | En `047` el autor dice claramente *"treit"* |
| `lifetime` / `'a` / `'static` | `lifetime` (o `tiempo de vida`), `comilla a`, `comilla static` | Explicar *"tiempo de vida"* y nombrar la etiqueta como *"comilla a"* |
| `Borrow Checker` | `Borrow Checker` (o `verificador de préstamos`) | Alternar término técnico y traducción española |
| `&T` / `&mut T` | `referencia inmutable` / `referencia mutable`, `ampersand mut` | Evitar `&` suelto ante palabra |
| `impl` / `fn` / `let mut` | `impl`, `ef-ene` o `función`, `let mut` | Preferir *"el bloque impl"*, *"la palabra clave mut"* |
| `usize` / `isize` / `i32` / `u8` | `u-size`, `i-size`, `i treinta y dos`, `u ocho` | Evita que lea *usise* |
| `str` / `&str` / `String` | `slice de texto`, `es-te-erre`, `String` | Claro para alumnos de C/C++ |
| `Vec<T>` / `Box<T>` | `vector genérico`, `Vec`, `Box` | Nunca dejar `<T>` literal en texto hablado ni YouTube |
| `Option` / `Some` / `None` | `Option`, `Some`, `None` | Pronunciación estándar |
| `Result` / `Ok` / `Err` | `Result`, `Ok`, `Err` | Natural y breve |
| `Rc` / `RefCell` / `Arc` / `Mutex` | `R-C`, `RefCell`, `Arc`, `Mutex` | Claridad máxima en concurrencia |
| `Deref` / `Drop` / `Copy` / `Clone` | `Deref`, `Drop`, `Copy`, `Clone` | Claros y concisos |
| `async` / `await` / `Future` | `async`, `await`, `Future` | Estándar técnico |
| `Tokio` / `Axum` / `Serde` / `Miri` / `Clippy` | `Tokio`, `Axum`, `Serde`, `Miri`, `Clippy` | Se pronuncian de forma natural en español |
| `unsafe` / `UB` | `unsafe`, `comportamiento indefinido` | Evitar siglas confusas para `UB` |
| `#[test]` / `#[derive(...)]` | `el atributo test`, `el atributo derive` | Evitar leer `#` o corchetes |
| `println!` / `dbg!` | `la macro println`, `la macro dbg` | No dejar `!` pegado si altera la entonación |
