# Diario Episódico — `estilo_visual_y_slides` (Curso de Rust (C/C++ a Produccion 2026))

Descubrimientos técnicos verificados y trampas semánticas del ámbito `estilo_visual_y_slides`.

---

## [RUST-EP-002] Sistema visual hibrido 4K: Nano Banana 3 conceptual + render_code_slides_4k.py determinista (Playwright Chrome/Edge 2x)
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `estilo_visual_y_slides`
- **Entorno / Herramientas:** `Windows 11, Playwright Python + Chrome/Edge local (sin binario Chromium separado de ms-playwright)`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Necesidad de placas 4K de codigo Rust y terminal Cargo sin erratas tipograficas y sin dependencias de descarga extra de Chromium.
- **Trampa Semántica (Hipótesis Descartadas):** Pedir codigo Rust o salidas de Cargo directamente a Nano Banana 3, asumir que Playwright trae su propio Chromium instalado o dejar ligaduras tipograficas activadas al ensenar sintaxis exacta.
- **Causa Raíz:** Los modelos de difusion alucinan letras en listados densos de codigo, los estilos Monokai de Pygments pintan fondo oscuro sobre comentarios y las ligaduras tipograficas de Cascadia Code alteran visualmente -> y >= en placas didacticas.
- **Solución Determinista:** Dividir el pipeline visual 4K en dos capas: Nano Banana 3 exclusivamente para portadas y diagramas conceptuales (con QA 2x2 obligatorio) y scripts/render_code_slides_4k.py (Pygments + Playwright Chrome/Edge a 1920x1080 @2x = 3840x2160) con fondo transparente en spans y font-variant-ligatures: none para renderizar .rs y salidas Cargo reales.
- **Evidencia de Verificación (Provenance):** Inspeccion visual de slide_18 de 011SistemasLiquidosModelosDecision (errata noul) y smoke test verificado de ep049_code_slide_smoke.png (3840x2160) leido con read_file.

---

## [RUST-EP-008] Extraccion DOM exacta (*_layout.json) y compuerta cero-overflow en placas de codigo 4K
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `estilo_visual_y_slides`
- **Entorno / Herramientas:** `Windows / Playwright Chromium 1920x1080@2x / Pygments / Ep 049`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Recuadros de codigo desalineados respecto a tokens reales y recorte de las lineas inferiores de terminal en slide_09 (E0597) y slide_25 (8 tests).
- **Trampa Semántica (Hipótesis Descartadas):** Confiar en estimacion visual 2x2 y altura fija de terminal sin medir overflow DOM real tras renderizar.
- **Causa Raíz:** Estimar a ojo coordenadas de codigo sobre hojas 2x2 introducia desviaciones de 40-170 px y altura fija .terminal-panel=255px cortaba salidas largas de rustc E0597 y 8/8 cargo test.
- **Solución Determinista:** Envoltorio .code-text sin sangria inicial y .term-row indexado en build_html_document; extraccion automatica Playwright de bounding boxes 4K y scrollHeight-clientHeight hacia <stem>_layout.json; ajuste dedicado de --terminal-height/--terminal-font-size en slide_09 (340/13), slide_25 (345/11) y slide_26 (185/15) hasta lograr 0px overflow en las 9 placas.
- **Evidencia de Verificación (Provenance):** rerender_code_slides_ep049.py: 9/9 placas con code_overflow=0px y term_overflow=0px + lectura visual de slide_09, slide_25 y slide_26 en 4K.

---

## [RUST-EP-009] Regla Zero Phantom Reference: correspondencia visual-narrativa estricta en codigo y terminal
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `estilo_visual_y_slides`
- **Entorno / Herramientas:** `CursoRust / Ep 049 slide_11 (12:07-12:29) / Camtasia 10.0 + rustc/clippy 1.100.1`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** En el minuto 12:13 (slide_11) la narracion citaba cargo clippy y needless_lifetimes mientras en pantalla el zoom y el recuadro seguian fijos sobre codigo limpio sin mostrar Clippy en ninguna parte.
- **Trampa Semántica (Hipótesis Descartadas):** Subrayar lineas del codigo limpio ya corregido cuando la narracion explica un warning del compilador o de Clippy esperando que el alumno lo imagine sin verlo en pantalla.
- **Causa Raíz:** Slide 11 solo mostraba src/lib.rs corregido (sin terminal ni diagnostico Clippy) y mantenia zoom y subrayado sobre el codigo limpio mientras el audio explicaba needless_lifetimes, causando desconcierto al espectador al buscar una advertencia ausente en pantalla.
- **Solución Determinista:** Aplicar la regla Zero Phantom Reference: siempre que la locucion mencione una salida de cargo/clippy o variante alternativa sobre codigo ya corregido, capturar la salida real en capturas_cargo/, incluir panel TERMINAL CARGO con term_overflow_px == 0 manteniendo fijas las coordenadas del codigo superior, y anadir un segundo keyframe de Zoom & Pan hacia la terminal con callouts proyectados sobre el diagnostico real.
- **Evidencia de Verificación (Provenance):** Captura real cargo clippy needless_lifetimes en temp crate, render slide_11 con code_overflow=0px y term_overflow=0px (coordenadas L36-L38 identicas [218,1164..1317,2011]), auditar_tscproj_rust.py (0 errores), verify_immutability_1213.py OK y verificacion visual de slide11_clippy_proof.jpg.

---

## [RUST-EP-015] Leyes obligatorias de Portada Breve (<=25s), Ritmo Dinamico (<=45s) y Variedad Visual Pixar/Viñetas + Rediseno Ep. 052 (40 golpes)
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-22`
- **Ámbito:** `estilo_visual_y_slides`
- **Entorno / Herramientas:** `Windows 11, CursoRust (Rust 2024), Nano Banana 3, Camtasia 10.0 4K@60fps`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Feedback de Jesus sobre Ep. 052: portada fija de 90.8s enumerando contenidos y repeticion monotona de cuadriculas oscuras de tarjetas tipo PowerPoint en lugar de variedad con escenas Pixar, viñetas y split-screen (como Ep. 42-48).
- **Trampa Semántica (Hipótesis Descartadas):** Dejar la portada fija durante toda la introduccion hablada (90.8s) enumerando bloques futuros; encadenar plantillas oscuras identicas tipo PowerPoint generando fatiga visual; no incluir umbrales automaticos de ritmo en auditar_tscproj_rust.py.
- **Causa Raíz:** Falta de limites duros de permanencia por lamina en portada y en auditoria automatica, y abuso de un unico arquetipo de cuadricula oscura de tarjetas rectangulares en laminas conceptuales.
- **Solución Determinista:** Elevadas dos leyes obligatorias en AGENTS.md, .agents/rules/rust-estilo-visual-4k.md, planificacion/BIBLIA_VISUAL_RUST_4K.md y bloqueos automaticos en scripts/auditar_tscproj_rust.py (portada >25.0s y estaticas >48.0s). Rehacer Ep. 052 con 40 golpes visuales: portada recortada a 21.78s + 4 escenas iniciales (Pixar puente v1->v2, viñeta TDD/Rust 2024, lab stdout/stderr/io::Write, split robot 10/10), 18 nuevas escenas Pixar/viñetas/split-screen en lotes 5+5+4+4, biblioteca calida con pan, 12 placas deterministas de codigo, 17/17 animaciones Zoom & Pan y 0 errores de auditoria.
- **Evidencia de Verificación (Provenance):** Antes: auditar_tscproj_rust.py fallo con 15 errores (portada 90.8s y 14 laminas estaticas >48s). Despues: 40 PNGs 4K (qa_sheet_01..10 inspeccionados), Track2=40, Track3=79, 17/17 Zoom & Pan (ep052_zoom_proof_01..09 inspeccionados), y auditar_tscproj_rust.py exit 0 (0 errores, 0 '<', 0 '>').

---

## [RUST-EP-017] Numeracion real en laminas de codigo multi-extracto mediante custom_line_labels (fix in-place slide_21 Ep. 052)
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-22`
- **Ámbito:** `estilo_visual_y_slides`
- **Entorno / Herramientas:** `Windows 11, CursoRust (Ep. 052), Playwright + Pygments, Camtasia 10.0 4K@60fps`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** En el minuto 25:27 del Ep. 052 (slide_21_codigo_resumen_stderr.png), la locucion cita las lineas 163-171 y 222-237 de lib.rs, pero el margen izquierdo mostraba 1..47.
- **Trampa Semántica (Hipótesis Descartadas):** Usar code_override con extractos discontinuos o multi-archivo en render_code_slides_4k.py sin custom_line_labels; o reconstruir el .tscproj desde cero para corregir una PNG cuando basta reemplazarla in-place conservando la misma geometria de 47 filas.
- **Causa Raíz:** En slide_21 se combino code_override con dos extractos no contiguos de src/lib.rs (L163-171 y L222-237) mas src/main.rs (L1-19) pasando start_line=1, por lo que render_code_slides_4k.py renumero el margen como 1..47 en vez de la numeracion real de cada archivo.
- **Solución Determinista:** Anadido parametro opcional custom_line_labels: list[str] | None = None a build_html_document() en scripts/render_code_slides_4k.py manteniendo data-line intacto para geometria de zoom/callouts. Regenerada in-place slide_21_codigo_resumen_stderr.png con etiquetas reales (163..171, …, 222..237, '', '', 1..19) y pestana 'src/lib.rs (L163-171, L222-237) + src/main.rs (L1-19)' sin tocar un solo byte del .tscproj guardado por Jesus (SHA-256 identico).
- **Evidencia de Verificación (Provenance):** slide_21 renderizada con code_overflow=0px, 3840x2160 RGB PNG; ep052_slide21_fix_proof.jpg inspeccionado con los 3 callouts y Zoom & Pan reales del .tscproj guardado; SHA-256 antes y despues identico (5BBC39F15066D0CE4ABB10B5CB4E1F9987EB67DAAC68F3C97F1C0EA504CE4FA0); auditar_tscproj_rust.py exit 0 (0 errores). Verificados slide_22 (L37-82) y slide_23 (L1-12) exactos.
