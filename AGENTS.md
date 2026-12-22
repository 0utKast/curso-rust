# Constitución Operativa — `Curso de Rust (C/C++ a Produccion 2026)` (`AGENTS.md`)

Archivo de memoria procedimental preventiva (*Capa L0*). Mantener siempre compacto (`< 12.000 bytes`, lejos del límite duro de `24.000 bytes`).

## Leyes Universales del Proyecto
1. **Columna vertebral curricular y fuentes:** Seguir el orden fiel de *The Rust Programming Language, 3rd Edition (2026, Rust 2024 Edition)* a partir del Ep. 049 (cierre Cap. 10.3 + Caps. 12–21) y continuar con los bloques avanzados O'Reilly (*Programming Rust 3rd Ed.*, *Effective Rust*, *Rust for C++ Developers*, *Rust Atomics and Locks*, *Async Rust*, *Rust for Rustaceans*, *Beginning Axum*, *Refactoring to Rust*). Mantener **siempre** la bibliografía de autoridad con enlaces en la **descripción de YouTube**, pero **NO** leer ni dedicar una lámina recurrente en cada vídeo a repetir los mismos libros/autores ya presentados; en el vídeo solo citar un libro o autor cuando sea una **fuente nueva** o una **cita concreta** (nunca números de capítulo internos).
2. **Code-First Verification:** Todo código de episodio en `proyectos/epNNN_*/` debe compilar y pasar `cargo test` y `cargo clippy --all-targets -- -D warnings` (y `cargo miri` cuando haya `unsafe`) **antes** de redactar el guion definitivo o renderizar placas visuales.
3. **Producción Visual Híbrida 4K (`3840x2160`):**
   - **Ritmo Visual Dinámico y Portada Breve (obligatorio):** Portada `slide_01` máximo **`15–25 s` totales** (incl. intro musical de `8 s`); prohibido enumerar contenidos largos sobre una portada fija. Ninguna lámina conceptual estática puede exceder **`45 s`** sin cambio de escena o Zoom & Pan animado (`auditar_tscproj_rust.py` bloquea `> 25 s` en portada y `> 48 s` estáticas).
   - **Variedad Visual Anti-Fatiga PowerPoint (obligatorio):** Prohibido encadenar láminas conceptuales con el mismo patrón de cuadrícula oscura de tarjetas rectangulares. Rotar activamente entre: (a) **escenas 3D estilo Pixar** (Ferris, ingenieros, robots con iluminación cálida/variada), (b) **viñetas de cómic** (`2–3` paneles), (c) **split-screen editorial + personaje/objeto 3D**, (d) **diagramas técnicos** solo cuando la arquitectura lo exija, y (e) **placas deterministas de código**.
   - Usar **Nano Banana 3** únicamente para portada, escenas Pixar, viñetas, diagramas conceptuales y tarjetas de desafío (con QA obligatorio en hojas `2x2`); **prohibido** pedir código largo por difusión.
   - Todo código Rust y salida de `cargo` se renderiza de forma determinista desde los `.rs` verificados usando `scripts/render_code_slides_4k.py`.
4. **Voz Jesús Conde inviolable y fonética obligatoria:** Sintetizar siempre con el PVC `Ktc4t7ceezAxKSLnym7E` y el modelo `eleven_multilingual_v2` (nunca `eleven_v4`), más Scribe palabra a palabra. **Antes de generar cualquier audio**, leer y cumplir íntegramente `~/.gemini/config/rules/elevenlabs-fonetica-es-en.md` y `.agents/rules/rust-fonetica-y-locucion.md`, pasando `validate_phonetics` en verde en `scripts/automatizar_locucion_es.py` (`C plus plus`, `Web Ge Pe U`, `"erre a i i",`, `"punto erre ese",`, decimales con `punto`). Prohibido borrar, renombrar o modificar esa voz.
5. **Camtasia 10.0 (`3840x2160 @ 60 fps`):** 5 pistas estándar, transición `GradientWipe`, muestreo PIL de color nativo de la lámina para enmarcados, `rangeEnd = len(text.encode("utf-8"))`, y edición quirúrgica *in-place* con `.backup` tras la entrega inicial.
6. **YouTube Studio y Portal Central:** Verificar **`0` caracteres `<` y `>`** en títulos/descripciones de YouTube (sustituir `->` por `→` y evitar genéricos literales `<T>`). Incluir siempre `https://videotutoriales.com/`.

## Protocolo de Memoria Persistente (Capas L0–L3)
1. **Consulta previa obligatoria:** Antes de depurar fallos no triviales o modificar subsistemas críticos, consulta `memory_search` o abre el ámbito exacto desde [`memoria/MEMORIA_INDICE.md`](memoria/MEMORIA_INDICE.md).
2. **Compuerta Anti-Envenenamiento (`PROVISIONAL` -> `VERIFIED`):** Toda solución verificada con compilador/tests en verde (`exit_code == 0`) se consolida mediante `memory_record` con **Trampa Semántica** y **Provenance**.
3. **Ascenso modular ($N \ge 2$):** Las reglas recurrentes verificadas residen en `.agents/rules/` (`trigger: model_decision`):
   - `.agents/rules/rust-fonetica-y-locucion.md`
   - `.agents/rules/rust-estilo-visual-4k.md`
   - `.agents/rules/rust-camtasia-y-youtube.md`
