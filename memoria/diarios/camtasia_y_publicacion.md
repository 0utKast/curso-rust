# Diario Episódico — `camtasia_y_publicacion` (Curso de Rust (C/C++ a Produccion 2026))

Descubrimientos técnicos verificados y trampas semánticas del ámbito `camtasia_y_publicacion`.

---

## [RUST-EP-004] Importacion segura Google Drive -> GitHub con backoff por minuto y limpieza de binarios target/
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Windows PowerShell 5.1, gdrive CLI autenticado (educaleft@gmail.com), 7-Zip instalado`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Importacion masiva de materiales historicos desde Google Drive a GitHub sin hitting rate limits ni subir artefactos target/.
- **Trampa Semántica (Hipótesis Descartadas):** Invocar gdrive readonly tree en carpetas profundas o usar $ErrorActionPreference='Stop' sin capturar stderr, o subir archivos .rar/.zip con target/ directamente a GitHub.
- **Causa Raíz:** gdrive readonly tree agota la cuota por minuto del proyecto Drive API (403) y $ErrorActionPreference='Stop' aborta el script antes de ejecutar los reintentos por NativeCommandError de stderr; ademas Drive bloquea zips con .exe antiguos (cannotDownloadAbusiveFile).
- **Solución Determinista:** Usar bucle secuencial en PowerShell invocando bare gdrive con $ErrorActionPreference='Continue' alrededor de & gdrive y reintentos escalonados (10s, 25s, 65s) ante HTTP 403 Quota exceeded, omitir carpetas target/ al recorrer, extraer .zip/.rar con Expand-Archive/7z y purgar binarios/target/ antes de hacer commit. Documentar archivos bloqueados por scanner de Drive (Rust017/funciones.zip cannotDownloadAbusiveFile).
- **Evidencia de Verificación (Provenance):** Importacion completada de 45/46 carpetas historicas Rust002-Rust048 desde Google Drive (234 archivos fuente limpios, 135.33 KB tras extraer 5 .rar y 26 .zip y purgar target/).
