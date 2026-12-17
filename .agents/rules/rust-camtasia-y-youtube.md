---
trigger: model_decision
description: "Reglas de montaje en Camtasia 10.0 (4K @ 60 fps), muestreo nativo de color para enmarcados, rangeEnd en bytes UTF-8, edición quirúrgica in-place y validación estricta de metadatos de YouTube Studio (0 ocurrencias de < y >)."
---

# Reglas de Camtasia 10.0 y Publicación YouTube (`CursoRust`)

1. **Parámetros maestros de Camtasia 10.0:**
   - Lienzo `3840x2160 @ 60 fps` (`editRate = 705600000`, `1 frame = 11760000` ticks). Todos los tiempos deben ser múltiplos exactos de `11760000`.
   - 5 pistas estándar: `Track 0` (Música fondo `Nuclear Baby.mp3` con intro limpia y fade-out `1.40 s`), `Track 1` (Locución Jesús Conde con `WinCompression` + `Emphasize 0.98`), `Track 2` (Slides 4K + Placas de código 4K + capturas, con `GradientWipe` `0.50 s` entre uniones `IMFile`), `Track 3` (Enmarcados `anim_drawnperfectrectangle.svg` sincronizados con Scribe), `Track 4` (Rótulos de libros/autores O'Reilly y detalles).
2. **Armonía cromática de enmarcados (`Callout`):**
   - Muestrear con `PIL.Image` un color de acento **que ya exista en la propia diapositiva** activa en ese instante con contraste suficiente sobre el fondo local (prohibido usar colores neón arbitrarios desconectados de la lámina).
3. **Integridad de rótulos UTF-8:**
   - Calcular siempre `rangeEnd = len(text.encode("utf-8"))` en todos los `textAttributes` de Camtasia (nunca `len(text)`), para evitar letras finales cortadas cuando haya acentos, `ñ` o rayas `—`.
4. **Edición quirúrgica *in-place* (prohibido regenerar tras entrega):**
   - Una vez entregado el `.tscproj` inicial al usuario, está prohibido ejecutar `build_camtasia_rust.py` desde cero (`--force-reset-from-scratch`). Cualquier ajuste posterior se hace mediante parche JSON quirúrgico tras crear copia `.backup_YYYYMMDD_HHMMSS.tscproj`.
5. **Precisión espacial de `anim_drawnperfectrectangle.svg` (`SVG_INNER_RATIO = 0.80`):**
   - `anim_drawnperfectrectangle.svg` tiene `viewBox` `100x100` con trazado interno en `M 10 10 L 10 90 L 90 90 L 90 10 Z` (`80%` útil; `10%` de margen por lado). Dividir siempre `(x2 - x1)` por `960.0 * 0.80` (`768.0`) y `(y2 - y1)` por `540.0 * 0.80` (`432.0`) en `make_rect_callout` para evitar que el recuadro se encoja hacia dentro.
6. **DOM Layout (`*_layout.json`), Zoom & Pan en código y alineación por frase Scribe:**
   - Todo render con `scripts/render_code_slides_4k.py` exporta `<stem>_layout.json` con coordenadas 4K exactas de DOM (`.code-text`, `.code-row`, `.term-row`) y exige `code_overflow_px <= 0` y `term_overflow_px <= 0`.
   - En placas de código en `Track 2`, animar Zoom & Pan (`scale0`, `scale1`, `translation0`, `translation1` + `animationTracks["visual"]` con `"interp": "eioe"`) usando `compute_safe_zoom_pan()` (cero recortes de texto y cero bordes negros: `|tx| <= 1920*(Z-1)`, `|ty| <= 1080*(Z-1)`).
   - Proyectar cada `Callout` de `Track 3` con `transform_rect_for_zoom()` sobre mesetas estables de zoom (nunca a mitad de transición) y verificar visualmente hojas simuladas `epNNN_zoom_proof_*.jpg` antes de entregar.
   - **Regla pedagógica *Zero Phantom Reference*:** Todo `Callout` durante una mención a un error, `warning` de `cargo clippy` o firma contrastada debe apuntar al elemento real visible dentro del *viewport* del zoom activo en ese segundo (si es una salida de Clippy o compilador, panear al panel `TERMINAL · CARGO` correspondiente en lugar de dejar el foco en código ya corregido).
7. **Metadatos de YouTube Studio (`0` `<` y `0` `>`):**
   - En Rust abundan genéricos (`Option<T>`, `Vec<T>`, `Result<T, E>`) y flechas (`->`). YouTube Studio rechaza guardar títulos o descripciones con `<` o `>`.
   - Sustituir siempre `->` por `→`, `<-` por `←`, y reescribir genéricos en prosa o usar paréntesis/corchetes seguros donde proceda. Validar siempre con `scripts/auditar_tscproj_rust.py --youtube-meta <archivo>`.
   - Incluir siempre `https://videotutoriales.com/` (enlace plano sin `<` ni `>`) y el enlace al repositorio GitHub y lista del curso.
