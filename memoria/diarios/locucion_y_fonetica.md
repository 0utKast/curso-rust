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
