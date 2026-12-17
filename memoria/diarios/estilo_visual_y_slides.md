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
