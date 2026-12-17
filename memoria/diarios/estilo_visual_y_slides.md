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
