# Diario Episódico — `locucion_y_fonetica` (Curso de Rust (C/C++ a Produccion 2026))

Descubrimientos técnicos verificados y trampas semánticas del ámbito `locucion_y_fonetica`.

---

## [RUST-EP-005] Produccion VT 049 ElevenLabs (eleven_multilingual_v2) + mapeo Scribe con normalizacion numerica
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `locucion_y_fonetica`
- **Entorno / Herramientas:** `Windows 11, ElevenLabs API (eleven_multilingual_v2 + scribe_v1), FFmpeg 44.1 kHz 192 kbps mono`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Necesidad de locucion fluida en espanol tecnico de Rust y alineacion exacta con Scribe palabra a palabra.
- **Trampa Semántica (Hipótesis Descartadas):** Dejar sintaxis literal de Rust en el texto TTS o buscar palabras numericas literales al mapear anclas en Scribe sin contemplar digitos.
- **Causa Raíz:** La lectura literal de simbolos Rust (<'a>, ->, #[...]) degrada la prosodia TTS, y buscar numeros escritos en letra ('cuarenta y ocho') sobre la transcripcion Scribe falla si no se normalizan a digitos ('48').
- **Solución Determinista:** Escribir terminos tecnicos en locucion_elevenlabs_*.txt segun DICCIONARIO_FONETICO_RUST.md ('comilla a', 'comilla static', 'treit', 'u-size', 'lib punto erre ese', 'ampersand'), alinear parrafos a bloques [00:MM:SS] <= 2600 chars con previous_text/next_text, sintetizar con PVC Ktc4t7ceezAxKSLnym7E + eleven_multilingual_v2 y extraer marcas palabra por palabra con Scribe (scribe_v1) para anclar transiciones. Nota: Scribe transcribe numeros como digitos (48, 47, 99, 50) y terminos ingleses entre comillas guillemet («The Rust Programming Language»).
- **Evidencia de Verificación (Provenance):** Sintesis completa de VT 049 (12 bloques, 22.388 chars -> 1640.42 s = 27m20s) + Scribe (3.577 palabras indexadas al 100%) en episodios/ep049_lifetimes_y_rust_2024/audio_es/.

---

## [RUST-EP-010] Evitar numeros de capitulo de libros en locucion/slides y empalmar cola sin drift
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `locucion_y_fonetica`
- **Entorno / Herramientas:** `CursoRust Ep 049 / ElevenLabs + FFmpeg + Pillow + Camtasia 10.0`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Mencion verbal y escrita 'en el capitulo doce' / 'Cap. 12' al cierre del episodio 49, confundiendo al alumno respecto a un video anterior del curso.
- **Trampa Semántica (Hipótesis Descartadas):** Trasladar la numeracion de capitulos del libro de referencia ('en el capitulo 12') a guiones o diapositivas de episodios con numeracion propia (~Ep. 49-50).
- **Causa Raíz:** El guion y slide_28 citaban el numero de capitulo 12 del libro guia TRPL en el episodio 49 del curso, generando confusion numerica para el espectador.
- **Solución Determinista:** Citar libros y autores de autoridad en guiones/diapositivas, pero prohibir menciones a numeros de capitulo internos del libro (usar expresiones genericas como 'en proximos episodios'). Para parches puntuales en cierres ya montados, sintetizar solo la frase final con ElevenLabs eleven_multilingual_v2 (Ktc4t7ceezAxKSLnym7E) igualando volumen RMS, empalmar con FFmpeg en la pausa previa para mantener drift cero y actualizar la diapositiva 4K + duracion de Track 1/sourceBin.
- **Evidencia de Verificación (Provenance):** Parche Ep 049 aplicado (new_dur=1640.813s, delta=+0.389s), slide_28 editada sin costuras (verificada con read_file), auditar_tscproj_rust.py (0 errores) y Tracks 0/2/3/4 intactos byte a byte.

---

## [RUST-EP-013] Promocion global de elevenlabs-fonetica-es-en.md, validador bloqueante y regeneracion fonetica Ep. 051
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-19`
- **Ámbito:** `locucion_y_fonetica`
- **Entorno / Herramientas:** `Windows 11, ElevenLabs PVC Ktc4t7ceezAxKSLnym7E (eleven_multilingual_v2 + scribe_v1), Python 3.13, Camtasia 10.0 4K@60fps`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** En el audio inicial de Ep. 051 ElevenLabs dijo 'C más más' en los primeros segundos (y 5 veces en total), 'Ray' por RAII, 'más use' por must_use, 'punto rs' sin comillas/coma, nombres internos de archivo y decimales con 'coma' en lugar de 'punto'.
- **Trampa Semántica (Hipótesis Descartadas):** Confiar en que las reglas de otro repositorio se cargaran automaticamente en CursoRust o revisar a ojo un guion de 23.000 caracteres sin una compuerta programatica en el script de ElevenLabs.
- **Causa Raíz:** La regla maestra elevenlabs-fonetica-es-en.md solo existia en los workspaces hermanos DesarrolloCursos y Proyectos_Unreal, no en ~/.gemini/config/rules/ ni completa en CursoRust; ademas, automatizar_locucion_es.py carecia de un validador automatico previo a la sintesis.
- **Solución Determinista:** 1) Promover la norma maestra global ~/.gemini/config/rules/elevenlabs-fonetica-es-en.md (trigger: model_decision) incorporando las reglas de Rust (C plus plus, 'erre a i i', 'punto erre ese', UTF-8, u-size, punto en decimales, ache, tu singular, cero snake_case hablado). 2) Actualizar .agents/rules/rust-fonetica-y-locucion.md y planificacion/DICCIONARIO_FONETICO_RUST.md. 3) Implementar validate_phonetics() bloqueante en scripts/automatizar_locucion_es.py que aborta antes de consumir creditos ante cualquier incumplimiento. 4) Corregir los 26 parrafos de locucion_elevenlabs_ep051.txt, regenerar audio + Scribe (--force --scribe) y resincronizar el .tscproj y metadatos de YouTube.
- **Evidencia de Verificación (Provenance):** Unit test del validador: 5/5 errores sinteticos detectados al instante. Ep. 051 corregido: [PHONETICS OK] y [DRY-RUN OK] (23535 chars, 12 bloques). Nuevo audio (1762.14s) + Scribe (3724 palabras): 0 'C más más', 6/6 'C++' limpios, 0 'Ray' (2/2 'RAII' limpios), 0 'más use' (1/1 'must use'), 0 comas decimales (2/2 'cero punto'). Reconstruccion 051_CursoRust_Rustgrep_CLI_Arquitectura.tscproj con auditar_tscproj_rust.py (0 errores en .tscproj y metadatos YouTube) y ep051_zoom_proof_01/09 verificadas visualmente.
