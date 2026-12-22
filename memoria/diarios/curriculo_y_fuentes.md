# Diario Episódico — `curriculo_y_fuentes` (Curso de Rust (C/C++ a Produccion 2026))

Descubrimientos técnicos verificados y trampas semánticas del ámbito `curriculo_y_fuentes`.

---

## [RUST-EP-003] Auditoria curricular 001-048 y hoja de ruta Rust 2024 (TRPL 3rd Ed. + O'Reilly) desde Ep. 049
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `curriculo_y_fuentes`
- **Entorno / Herramientas:** `Playlist YouTube PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do + catalogo O'Reilly MCP 2026`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Necesidad de retomar el Curso de Rust con coherencia curricular tras 1 ano de pausa en el Ep. 048.
- **Trampa Semántica (Hipótesis Descartadas):** Saltar directamente del Ep. 048 (Testing) al Cap. 12 (minigrep) asumiendo que el Cap. 10 estaba completo tras el Ep. 047, o basar los episodios futuros en la 2a edicion (2018/2021) en lugar de la 3a edicion (Rust 2024).
- **Causa Raíz:** El corte en el Ep. 048 (Cap. 11 Testing) dejo sin cubrir la Seccion 10.3 (Lifetimes), indispensable antes de minigrep, iteradores, smart pointers, concurrencia y async.
- **Solución Determinista:** Mapear 1:1 la playlist 001-048 (50 videos: 48 numerados + 2 especiales) a Caps. 1-11 de The Rust Programming Language, detectar que Ep. 047 cubrio 10.1-10.2 sin 10.3 (Lifetimes), y fijar Ep. 049 como cierre de Cap. 10.3 + novedades Rust 2024 Edition (use<'a>) seguido de Caps. 12-21 de TRPL 3rd Ed. (2026) y bloques avanzados O'Reilly hasta Ep. 093.
- **Evidencia de Verificación (Provenance):** Auditoria yt-dlp de los 50 videos, transcripciones VTT y busqueda MCP O'Reilly confirmando TRPL 3rd Ed. (mar 2026) y Programming Rust 3rd Ed. (oct 2026).

---

## [RUST-EP-016] No repetir bibliografia general en cada video: mantenerla en la descripcion de YouTube y citar en video solo fuentes nuevas o citas concretas
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-22`
- **Ámbito:** `curriculo_y_fuentes`
- **Entorno / Herramientas:** `CursoRust y produccion general de cursos en YouTube / Camtasia`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** En cursos de varios episodios, repetir la lista general de libros y autores de referencia tanto en locucion como en lamina fija resulta monotono y redundante.
- **Trampa Semántica (Hipótesis Descartadas):** Incluir en todos los episodios una lamina y parrafo de bibliografia general repitiendo los mismos libros O'Reilly ya presentados en episodios anteriores; o por el contrario omitir las fuentes en la descripcion de YouTube o en citas concretas.
- **Causa Raíz:** Tratar un video como un libro leyendo la misma lista de libros y autores en cada episodio produce repeticion monotona y perdida de ritmo.
- **Solución Determinista:** Guardada la norma editorial en AGENTS.md, .agents/rules/rust-estilo-visual-4k.md, planificacion/BIBLIA_VISUAL_RUST_4K.md y ~/.gemini/config/rules/camtasia-produccion.md: mantener siempre fuentes de autoridad con enlaces en la descripcion de YouTube, pero NO leer ni dedicar lamina recurrente a repetir la misma bibliografia general en cada episodio. En el video solo citar un libro/autor si es una fuente nueva o una cita concreta (sin numeros de capitulo internos). Ep. 052 se mantiene sin cambios por indicacion expresa del usuario.
- **Evidencia de Verificación (Provenance):** Regla aprobada explicitamente por Jesus tras revisar Ep. 052 (40 golpes visuales). Persistida en archivos L0/L1 del proyecto y regla global camtasia-produccion.md; Ep. 052 queda intacto listo para exportar en 4K.
