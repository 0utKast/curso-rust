# Plan Maestro — Curso de Rust (De C/C++ a Producción, Edición Rust 2024)

- **Portal Central:** [https://videotutoriales.com/](https://videotutoriales.com/)
- **Lista de reproducción YouTube:** [Curso de Rust (`PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do`)](https://www.youtube.com/playlist?list=PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do)
- **NotebookLM del curso:** [https://tinyurl.com/enlacerust](https://tinyurl.com/enlacerust)
- **Repositorio GitHub oficial:** [https://github.com/0utKast/curso-rust](https://github.com/0utKast/curso-rust)
- **Formato objetivo (Ep. 049+):** ~30 minutos por episodio (margen flexible ~22–38 min primando coherencia temática sobre rigidez temporal), `4K UHD (3840x2160 @ 60 fps)`, código 100% compilado y verificado con `cargo test` + `cargo clippy`, y **desafío práctico con solución verificada** en cada entrega.

---

## 1. Filosofía y ADN Didáctico del Curso
1. **Puente directo desde C y C++ (accesible también desde cero):** cada mecanismo de Rust se explica tanto en su semántica propia como en contraste directo con C/C++ (RAII, *move semantics*, punteros vs. referencias, *templates* vs. *traits/generics*, `virtual` vs. `dyn Trait`, seguridad en compilación sin *garbage collector*).
2. **Coherencia estructural fiel a un libro maestro:** igual que en el curso de C++ (256 vídeos), el orden curricular respeta la progresión de una obra de referencia de primer nivel (*The Rust Programming Language, 3rd Edition, Rust 2024 Edition*), enriquecida con bibliografía moderna de O'Reilly Learning y documentación oficial.
3. **Código ejecutable real y desafíos con solución:** ningún concepto se queda en teoría pura. Cada vídeo trabaja un crate Cargo real (`src/`, `tests/`, `README.md`, `DESAFIO_*.md`) y propone un reto práctico verificado.
4. **Conexión con la industria:** episodios especiales intercalados cuando hay hitos técnicos relevantes (Rust en el kernel de Linux, Windows 11, Rust 2024 Edition, WebAssembly, inferencia/IA en Rust).

---

## 2. Ecosistema Bibliográfico de Autoridad (O'Reilly MCP + Web Oficial)

| Rol en el Curso | Obra / Fuente | Autores / Editorial | URL O'Reilly Learning |
| :--- | :--- | :--- | :--- |
| **Columna vertebral (Ep. 001–080)** | *The Rust Programming Language, 3rd Edition* (Mar 2026, Rust 2024) | Steve Klabnik, Carol Nichols, Chris Krycho (No Starch Press) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/0642572230241/?orm_source=mcp) |
| **Rigor de sistemas y memoria (Ep. 049–093)** | *Programming Rust, 3rd Edition* (Oct 2026, Rust 2024) | Jim Blandy, Jason Orendorff, Leonora F. S. Tindall (O'Reilly Media) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781098176228/?orm_source=mcp) |
| **Puente C++ → Rust** | *Rust for C++ Developers* (Mar 2026) | Dan Olson (Packt Publishing) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781836206514/?orm_source=mcp) |
| **Idiomatismo y diseño de APIs** | *Effective Rust* (Abr 2024) | David Drysdale (O'Reilly Media) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781098151393/?orm_source=mcp) |
| **Rust avanzado y profundo** | *Rust for Rustaceans* (Dic 2021) | Jon Gjengset (No Starch Press) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781098129828/?orm_source=mcp) |
| **Concurrencia de bajo nivel** | *Rust Atomics and Locks* (Ene 2023) | Mara Bos (O'Reilly Media) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781098119430/?orm_source=mcp) |
| **Programación asíncrona / Tokio** | *Async Rust* (Nov 2024) | Maxwell Flitton, Caroline Morton (O'Reilly Media) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781098149086/?orm_source=mcp) |
| **Proyectos CLI profesionales** | *Command-Line Rust* (Ene 2022) | Ken Youens-Clark (O'Reilly Media) | [Ver en O'Reilly](https://learning.oreilly.com/library/view/-/9781098109424/?orm_source=mcp) |
| **Servicios Web modernos** | *Beginning Axum* (Jun 2026) · *Rust Web Programming 3rd Ed.* (Ene 2026) | Indo Yoon (Apress) · Maxwell Flitton (Packt) | [Axum](https://learning.oreilly.com/library/view/-/9798868826313/?orm_source=mcp) · [Web 3rd](https://learning.oreilly.com/library/view/-/9781835887769/?orm_source=mcp) |
| **Migración C/C++ y Patrones** | *Refactoring to Rust* (Jul 2025) · *Design Patterns and Best Practices in Rust* (Abr 2026) | Lily Mara, Joel Holmes (Manning) · Evan Williams (Packt) | [Refactoring](https://learning.oreilly.com/library/view/-/9781617299018/?orm_source=mcp) · [Patterns](https://learning.oreilly.com/library/view/-/9781836209478/?orm_source=mcp) |

**Fuentes web de autoridad complementarias:** [The Rust Reference](https://doc.rust-lang.org/reference/), [The Rustonomicon](https://doc.rust-lang.org/nomicon/), [Rust 2024 Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/), [The Cargo Book](https://doc.rust-lang.org/cargo/), [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/), documentación oficial de `tokio`, `axum`, `serde` y `clap`.

---

## 3. Auditoría de la Etapa Publicada (Vídeos 001–048 + 2 Especiales = 50 vídeos)

| Rango en Playlist | Capítulos Base (*TRPL*) | Estado de Cobertura |
| :--- | :--- | :--- |
| `001–005` | Cap. 1: Introducción, entorno, estructura y Cargo | Completo (001 `24:04`, 002 `10:49`, 003 `07:46`, 004 `09:34`, 005 `10:40`) |
| `006–010` | Cap. 2: Minijuego *Guessing Game*, I/O, `rand`, conversiones | Completo (`006–010`, 8–15 min/u) |
| `011–019` | Cap. 3: Variables, enteros, escalares, tuplas, arrays, funciones, `if`, bucles | Completo (nota: título `014` repetido en Tuplas y Arrays) |
| `020–026` | Cap. 4: Ownership, `String`, Move/Copy/Clone, referencias, NLL, Slices | Completo (nota: título `021` repetido en String y Move/Copy/Clone) |
| `Especial 1` | Industria: *Rust and C together in the Linux kernel* (`vYGUV4CH9sE`, `27:00`) | Publicado entre 026 y 027 |
| `027–031` | Cap. 5: Structs, update/tuple/unit structs, `dbg!`, métodos e `impl` | Completo |
| `032–034` | Cap. 6: Enums, `Option`, `match`, patrones y bindings | Completo |
| `035–040` | Cap. 7: Paquetes, crates, módulos, privacidad (`pub`), rutas, dependencias externas | Completo |
| `041–044` | Cap. 8: Colecciones, `Vec`, `String` UTF-8 (`27:50`), `HashMap` y SipHash (`23:26`) | Completo |
| `045–046` | Cap. 9: Errores irrecuperables (`panic!`) y recuperables (`Result`, `?`) | Completo |
| `047` | Cap. 10 (10.1–10.2): Traits, Genéricos y Trait Bounds (`11:20`) | **Pendiente Cap. 10.3: Lifetimes** |
| `Especial 2` | Industria: *Key parts of Windows 11 are refactored to Rust* (`7lwySUMPKYk`, `10:11`) | Publicado entre 047 y 048 |
| `048` | Cap. 11: Testing en Rust (`cargo test`, unitarios, integración, `#[should_panic]`, `tests/common/mod.rs`) | Completo (`13:05`, 17/09/2025) |

---

## 4. Hoja de Ruta Detallada para Retomar el Curso (Ep. 049 → Ep. 093)

### ETAPA I — Completar *The Rust Programming Language, 3rd Ed. (2026, Rust 2024)*

| Ep. | Bloque / Capítulo | Contenidos Clave (Teoría + C/C++ + Práctica) | Duración Obj. | Desafío con Solución |
| :---: | :--- | :--- | :---: | :--- |
| **049** | **Cierre Cap. 10.3 + Rust 2024** | *Lifetimes* (`'a`), prevención de *dangling references*, 3 reglas de elisión, structs con referencias, `'static`, contraste con punteros colgantes C++ y novedades clave de **Rust 2024 Edition** (`use<'a>` en RPIT, `let` chains/ergonomics). | ~30 min | Parser de logs *zero-copy* que devuelve slices `&'a str` sin asignaciones en heap. |
| **050** | **Cap. 10/13 Profundización** | Cláusulas `where`, *blanket implementations*, *Utility Traits* (`Drop`, `Deref`, `From`/`Into`, `AsRef`, `Borrow`) y sobrecarga de operadores (`std::ops::Add`, `PartialEq`) frente a C++. | ~28 min | Tipo `Vec2D` matemático con sobrecarga de operadores y conversiones idiomáticas. |
| **051** | **Cap. 12 (Parte 1) — CLI I/O** | Proyecto real `rustgrep`: separación `main.rs` / `lib.rs`, argumentos de línea de comandos, manejo de errores limpio y lectura de archivos. | ~28 min | Añadir soporte de múltiples flags y validación de argumentos. |
| **052** | **Cap. 12 (Parte 2) — TDD y Entorno** | Desarrollo guiado por tests (TDD) en Rust, `stderr` vs `stdout`, variables de entorno (`env::var`). | ~26 min | Modo insensible a mayúsculas con conteo de líneas y exportación de resumen a `stderr`. |
| **053** | **Cap. 12+ (*Command-Line Rust*)** | CLI de nivel producción: `clap` v4 (derive), `thiserror`/`anyhow`, `BufReader` por streaming y tests de integración CLI. | ~32 min | Extender `rustgrep` con `--count`, `--line-number` y lectura desde `stdin`. |
| **054** | **Cap. 13 (Parte 1) — Closures** | Closures, captura de entorno (`Fn`, `FnMut`, `FnOnce`), `move` y comparación con lambdas de C++. | ~28 min | Sistema de caché/memoización genérico (`Cacher`) con `FnMut` y `HashMap`. |
| **055** | **Cap. 13 (Parte 2) — Iteradores** | Iteradores perezosos, `Iterator` trait, adaptadores (`map`, `filter`, `fold`, `flat_map`, `zip`) e iteradores propios. | ~30 min | Iterador personalizado sobre ventanas deslizantes de telemetría. |
| **056** | **Cap. 13 (Parte 3) — Zero-Cost** | Abstracciones de coste cero (*Zero-Cost Abstractions*), desmontaje comparativo frente a bucles manuales y refactor de `rustgrep` con iteradores. | ~26 min | Pipeline *zero-copy* de análisis CSV con medición de rendimiento. |
| **057** | **Cap. 14 (Parte 1) — Cargo y Docs** | Perfiles `dev`/`release`, LTO, `codegen-units`, `rustdoc`, *doctests* ejecutables y diseño de API pública con `pub use`. | ~26 min | Documentar una librería completa con doctests verificados por `cargo test`. |
| **058** | **Cap. 14 (Parte 2) — Workspaces** | **Cargo Workspaces** multicrate, *feature flags*, publicación segura en `crates.io`, `cargo clippy`, `cargo audit` y `cargo deny`. | ~30 min | Refactorizar un proyecto en Workspace (core + cli + utils) con features opcionales. |
| **059** | **Cap. 15 (Parte 1) — `Box<T>` y `Deref`** | Heap explícito con `Box<T>`, tipos recursivos (`Cons` list), traits `Deref`/`DerefMut` y *Deref Coercion* vs. `std::unique_ptr`. | ~28 min | Árbol binario de expresiones evaluables con `Box<Expr>`. |
| **060** | **Cap. 15 (Parte 2) — `Drop` y RAII** | Limpieza determinista con `Drop`, `std::mem::drop`, orden inverso de destrucción y comparación con destructores C++. | ~25 min | Guarda RAII personalizada para cronometrar ámbitos y liberar recursos simulados. |
| **061** | **Cap. 15 (Parte 3) — `Rc` y `RefCell`** | Propiedad compartida (`Rc<T>`), mutabilidad interior (`RefCell<T>`, `Cell<T>`) y préstamo dinámico en ejecución. | ~30 min | Grafo observable / patrón *Mock Messenger* con `RefCell` y tests de préstamo. |
| **062** | **Cap. 15 (Parte 4) — Ciclos y `Weak<T>`** | Fugas de memoria seguras por ciclos de `Rc`, ruptura de ciclos con `Weak<T>` y contadores `strong_count`/`weak_count`. | ~28 min | Árbol padre-hijos bidireccional sin fugas verificado en test con `Drop`. |
| **063** | **Cap. 16 (Parte 1) — Hilos y `move`** | `std::thread::spawn`, `JoinHandle`, *scoped threads* (`std::thread::scope`) y prevención de *data races* frente a `std::thread` de C++. | ~28 min | Procesador paralelo por lotes usando `std::thread::scope` sin `Arc`. |
| **064** | **Cap. 16 (Parte 2) — Canales (`mpsc`)** | Concurrencia por paso de mensajes (`std::sync::mpsc`), múltiples productores, propiedad transferida por canal y cierre limpio. | ~28 min | Cola de trabajos (*worker pool*) básica con múltiples productores. |
| **065** | **Cap. 16 (Parte 3) — `Mutex`, `Arc`, `Send`, `Sync`** | Estado compartido con `Mutex<T>`, `RwLock<T>`, `Arc<T>`, *poisoning* y anatomía de los traits `Send` y `Sync`. | ~32 min | Caché concurrente de lectura intensiva comparando `Mutex` vs `RwLock`. |
| **066** | **Cap. 16 (Parte 4) — Paralelismo con `rayon`** | Paralelismo de datos (*work-stealing*), prevención de *deadlocks* y comparativa de tiempos `rayon` vs hilos manuales. | ~28 min | Transformación paralela de matriz de píxeles / corpus de texto con benchmark. |
| **067** | **Cap. 17 (Parte 1) — Async/Await (TRPL 3rd)** | Fundamentos asíncronos en Rust 2024: `Future`, `async`/`await`, máquinas de estado generadas por el compilador vs corrutinas C++20. | ~32 min | Simulador de tareas cooperativas y primer runtime mínimo educativo. |
| **068** | **Cap. 17 (Parte 2) — `join!`, `select!`, `Pin`** | Concurrencia estructurada async, `join!`, `select!`, carreras y el porqué de `Pin<T>` / `Unpin` en futuros autoreferenciados. | ~32 min | Orquestador de múltiples consultas con timeout y cancelación por primera respuesta. |
| **069** | **Cap. 17 (Parte 3) — `Streams` y `Tokio`** | `Waker`, *streams* asíncronos, `AsyncRead`/`AsyncWrite` y arquitectura del runtime **Tokio**. | ~30 min | Servidor/cliente TCP de eco asíncrono con Tokio y framing por líneas. |
| **070** | **Cap. 17 (Parte 4) — Async en Producción** | *Backpressure*, canales `tokio::sync`, `spawn_blocking`, cancelación segura (*cancellation safety*) y *graceful shutdown*. | ~32 min | Descargador/agregador concurrente con límite de semáforo y apagado limpio. |
| **071** | **Cap. 18 (Parte 1) — `dyn Trait` vs `impl Trait`** | Polimorfismo dinámico (*fat pointers* y *vtables*), *dyn-compatibility* vs despacho estático (monomorfización) y `virtual` en C++. | ~28 min | Sistema de plugins heterogéneos de exportación con `Vec<Box<dyn Exportador>>`. |
| **072** | **Cap. 18 (Parte 2) — Patrones OO y *Typestate*** | *State Pattern* clásico frente a **Typestate Pattern** aprovechando el sistema de tipos para hacer estados inválidos incompilables. | ~30 min | Flujo de publicación de documento / conexión de red en *Typestate*. |
| **073** | **Cap. 19 — Pattern Matching Avanzado** | Desestructuración profunda, guardas `if`, enlaces `@`, rangos, `let-else`, `if let`/`while let` e irrefutabilidad. | ~28 min | Evaluador de AST / intérprete de comandos con pattern matching exhaustivo. |
| **074** | **Cap. 20 (Parte 1) — `unsafe` y Miri** | Los 5 superpoderes `unsafe`, punteros crudos (`*const`/`*mut`), invariantes de seguridad y detección de *Undefined Behavior* con **Miri**. | ~32 min | Buffer circular / `split_at_mut` seguro encapsulando `unsafe` verificado bajo Miri. |
| **075** | **Cap. 20 (Parte 2) — FFI Rust ↔ C/C++** | `extern "C"`, `#[repr(C)]`, `CStr`/`CString`, `bindgen`, `cbindgen` y puente seguro C++ con `cxx`. | ~34 min | Librería en Rust consumida desde C/C++ sin fugas de memoria. |
| **076** | **Cap. 20 (Parte 3) — Traits y Tipos Avanzados** | Tipos asociados vs genéricos, patrón *newtype*, *Never type* (`!`), `?Sized` y punteros a función `fn`. | ~28 min | Wrappers *newtype* de unidades físicas seguras en compilación. |
| **077** | **Cap. 20 (Parte 4) — Macros** | Macros declarativas (`macro_rules!`), higiene e introducción práctica a macros procedimentales (`#[derive(...)]` con `syn`/`quote`). | ~32 min | Macro `hashmap!` declarativa + macro `#[derive(Describe)]` funcional. |
| **078** | **Cap. 21 (Parte 1) — Servidor HTTP TCP** | Proyecto Final del libro: lectura HTTP/1.1 sobre `TcpListener`, parseo de petición y respuesta HTML segura. | ~28 min | Enrutador de rutas estáticas con códigos 200/404 y MIME básicos. |
| **079** | **Cap. 21 (Parte 2) — ThreadPool Propio** | Construcción de `ThreadPool`, `Worker`, `Arc<Mutex<mpsc::Receiver<Job>>>` y `Box<dyn FnOnce() + Send + 'static>`. | ~32 min | Añadir cola acotada y métricas de tareas atendidas por worker. |
| **080** | **Cap. 21 (Parte 3) — Graceful Shutdown y Async** | Cierre ordenado con `Drop`, `Option<Sender>` y comparativa directa migrando el mismo servidor a **Tokio**. | ~30 min | Suite de tests de integración concurrente verificando apagado limpio sin pérdidas. |

### ETAPA II — Especialización e Ingeniería de Producción (*Maestría O'Reilly*)

| Ep. | Bloque Avanzado | Libro O'Reilly Principal | Contenidos y Proyecto Práctico |
| :---: | :--- | :--- | :--- |
| **081–083** | **A. Atómicos, Locks y Memoria a Bajo Nivel** | *Rust Atomics and Locks* (Mara Bos) + *Programming Rust 3rd Ed.* | **081:** `Atomic*`, `Ordering::Relaxed`/`Acquire`/`Release`/`SeqCst`. **082:** Construir un `SpinLock` seguro y un `Channel` one-shot desde cero. **083:** Construir nuestro propio `Arc<T>` + caché L1/L2 (*false sharing*). |
| **084–086** | **B. Rust Profesional e Idiomático** | *Effective Rust* + *Rust for Rustaceans* + *Design Patterns in Rust* | **084:** Diseño de librerías (SemVer, `sealed traits`, *Builder/Typestate*). **085:** Varianza, *PhantomData* y *zero-copy* con `serde`. **086:** Observabilidad con `tracing` y benchmarking científico con `criterion`. |
| **087–090** | **C. Servicios Web Modernos en Producción** | *Beginning Axum* (2026) + *Rust Web Programming 3rd Ed.* (2026) | **087:** Arquitectura de API REST con **Axum** y extractores tipados. **088:** Persistencia asíncrona verificada en compilación con **SQLx** (SQLite/Postgres). **089:** Autenticación, middlewares y manejo global de errores HTTP. **090:** Tests de integración end-to-end y despliegue en contenedor. |
| **091–093** | **D. Migración C/C++ y WebAssembly** | *Refactoring to Rust* (2025) + *Rust for C++ Developers* (2026) | **091:** Estrategias de migración incremental C/C++ → Rust sin reescritura big-bang. **092:** Rust en navegador con **WebAssembly (`wasm-bindgen`)**. **093:** Proyecto integrador final y cierre del curso. |

*(Entre bloques se intercalarán episodios especiales de actualidad cuando haya hitos relevantes del ecosistema Rust).*
