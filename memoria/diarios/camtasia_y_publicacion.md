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

---

## [RUST-EP-006] Calibracion PIL HSV (v>=0.50, s>=0.35) y auditoria completa de Camtasia 4K + YouTube en VT 049
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Camtasia 10.0 (3840x2160 @ 60 fps), Pillow, FFmpeg, Windows 11`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Acentos secundarios demasiado oscuros en enmarcados Track 3 y desalineacion menor antes de calibrar proof sheets.
- **Trampa Semántica (Hipótesis Descartadas):** Aceptar colores muestreados de fondo oscuro sin filtrar por valor/saturacion, o asumir coordenadas de enmarcados sin verificarlas en hojas de prueba visual.
- **Causa Raíz:** Un umbral de muestreo PIL bajo (v >= 0.30) selecciona azules pizarra oscuros del fondo como segundo color de acento, reduciendo la visibilidad de los enmarcados Track 3 sobre laminas oscuras.
- **Solución Determinista:** Usar umbral HSV (v >= 0.50 and s >= 0.35) en normalizar_y_qa_slides.py para muestrear acentos PIL legibles de cada slide, calibrar las cajas 4K mediante hojas de prueba visual (ep049_callout_proof_*.jpg), aplicar GradientWipe + rangeEnd UTF-8 + WinCompression/Emphasize 0.98 en build_camtasia_rust.py y validar metadatos YouTube (0 '<', 0 '>', https://videotutoriales.com/) con auditar_tscproj_rust.py.
- **Evidencia de Verificación (Provenance):** 049_CursoRust_Lifetimes_y_Rust2024.tscproj auditado con 0 errores (Track2=28, Track3=46, Track4=4, 1652.00s) + 5 hojas de prueba inspeccionadas + metadatos_youtube_ep049.txt validado (0 '<', 0 '>').
