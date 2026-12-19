# Diccionario Fonético y Prosódico de Rust para ElevenLabs (`CursoRust`)

**Voz obligatoria:** Jesús Conde PVC (`Ktc4t7ceezAxKSLnym7E`) · **Modelo obligatorio:** `eleven_multilingual_v2` (nunca `eleven_v4`).

Este diccionario evita pronunciaciones literales erróneas en español, sinalefas en siglas deletreadas o lectura antinatural de símbolos de código en los archivos `locucion_elevenlabs_*.txt`. Se alinea con la norma maestra global `~/.gemini/config/rules/elevenlabs-fonetica-es-en.md` y se valida automáticamente en `scripts/automatizar_locucion_es.py`.

---

## 1. Reglas Generales Obligatorias de Redacción para Voz
1. **Aislamiento obligatorio (`"...",`):** Toda sigla o extensión deletreada (`"punto erre ese",`, `"erre a i i",`) **DEBE** ir entre comillas dobles seguidas de coma (o punto si cierra oración) para impedir sinalefas.
2. **Letra `H` siempre sin `h` inicial:** escribir **`ache`** (nunca `hache`, que ElevenLabs aspira como *"jache"*).
3. **Trato directo en singular (`tú`):** prohibido *«fijaos»*, *«observad»*, *«ved»*, *«tenéis»*, *«venís»*, *«podéis»*, *«vuestro»*.
4. **Prohibidas muletillas:** cero *«el famoso»* / *«la famosa»*.
5. **Prohibidos nombres de archivo internos `snake_case`:** describir su papel en español natural (*«nuestro archivo de diagnóstico»*, *«nuestra batería de pruebas de integración»*, *«nuestro archivo de registro de muestra»*).
6. **Decimales y versiones siempre con `punto`** (nunca *«coma»*): `cero punto cero cero`, `cero punto cero seis`.
7. **Siglas universalmente lexicalizadas:** `CPU`, `GPU`, `RAM`, `API`, `CLI`, `HTTP`, `TCP`, `FFI`, `HTML`, `JSON`, `CSV`, `UTF-8`, `TDD`, `AST` se escriben tal cual en mayúsculas (no deletrear `G-E-P-E-U` ni escribir `UTF ocho`).
8. **No leer puntuación de código literal:** sustituir `->` por *"devuelve"* o *"hacia"*, `::` por *"de"* o espacio natural, y verbalizar `&'a mut T` claramente.
9. **Longitud de segmentos:** máximo **`2600` caracteres** por fragmento alineado a bloques del guion, manteniendo puntuación pausada y docente.

---

## 2. Tabla Fonética Obligatoria de Términos de Rust

| Término en Código / Texto | Escritura Obligatoria en `locucion_elevenlabs_*.txt` | Nota Didáctica / Trampa Evitada |
| :--- | :--- | :--- |
| **`C++`** | **`C plus plus`** | **PROHIBIDO** `C más más`, `C mas mas` y `C++` literal |
| **`WebGPU`** | **`Web Ge Pe U`** | Sin transcribir, ElevenLabs pronuncia *"Web Ye pe u"* |
| **`wgpu` / `WGSL` / `W3C`** | **`"uve doble ge pe u",`** / **`"uve doble ge ese ele",`** / **`"uve doble tres ce",`** | Aislamiento obligatorio con comillas dobles y coma |
| **`RAII`** | **`"erre a i i",`** | Sin deletrear, ElevenLabs pronuncia *"Ray"* |
| **`.rs`** | **`"punto erre ese",`** (o `"punto erre ese".`) | Prohibido `punto rs`; comillas + coma evitan sinalefas |
| `Rust` / `rustc` | `Rust` / **`el compilador de Rust`** (o `rast-cé` con guion) | Prohibido `rast cé` sin guion |
| `UTF-8` | **`UTF-8`** | Prohibido `UTF ocho` |
| `0.00` / `0.06` | **`cero punto cero cero`** / **`cero punto cero seis`** | Prohibido *«coma»* en decimales |
| `Cargo` / `Cargo.toml` | `Cargo` / `el archivo Cargo` (o `Cargo "punto toml",`) | Evitar extensiones crudas |
| `crate` / `crates.io` | `crate` / `crates punto i o` (si suena literal, usar `creit`) | Natural en contexto español |
| `trait` / `traits` | **`treit` / `treits`** | En `047` el autor dice claramente *"treit"* |
| `lifetime` / `'a` / `'static` | `lifetime` (o `tiempo de vida`), `comilla a`, `comilla static` | Explicar y verbalizar con claridad |
| `Borrow Checker` | `Borrow Checker` (o `verificador de préstamos`) | Alternar término técnico y traducción |
| `&T` / `&mut T` | `referencia inmutable` / `referencia mutable`, `ampersand mut` | Evitar `&` suelto |
| `impl` / `fn` / `let mut` | `impl`, `función`, `let mut` | Preferir lenguaje natural |
| `usize` / `isize` | **`u-size`** / **`i-size`** | Prohibido `u size` sin guion (evita *usise*) |
| `i32` / `u8` | `i treinta y dos`, `u ocho` | Lectura fluida |
| `str` / `&str` / `String` | `slice de texto`, `"es-te-erre",`, `String` | Claro para alumnos de C y C plus plus |
| `Vec<T>` / `Box<T>` | `vector genérico`, `Vec`, `Box` | Nunca dejar `<T>` literal |
| `Option` / `Result` | `Option` (`Some`/`None`), `Result` (`Ok`/`Err`) | Natural y breve |
| `#[must_use]` | **`must-use`** (o `el atributo must-use`) | Evita que suene *"más use"* |
| `zero copy` | **`zero-copy`** (o *«sin copias»*) | Con guion mejora la entonación inglesa |
| `Rc` / `RefCell` / `Arc` / `Mutex` | `R-C`, `RefCell`, `Arc`, `Mutex` | Claridad máxima |
| `Deref` / `Drop` / `Copy` / `Clone` | `Deref`, `Drop`, `Copy`, `Clone` | Claros y concisos |
| `async` / `await` / `Future` | `async`, `await`, `Future` | Estándar técnico |
| `Tokio` / `Axum` / `Serde` / `Miri` / `Clippy` | `Tokio`, `Axum`, `Serde`, `Miri`, `Clippy` | Naturales en español |
| `unsafe` / `UB` | `unsafe`, `comportamiento indefinido` | Evitar siglas confusas |
| `#[test]` / `#[derive(...)]` | `el atributo test`, `el atributo derive` | Evitar leer `#` o corchetes |
| `println!` / `eprintln!` / `dbg!` | `la macro println`, `la macro eprintln`, `la macro dbg` | Evitar `!` pegado |
