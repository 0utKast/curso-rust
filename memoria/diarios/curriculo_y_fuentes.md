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
