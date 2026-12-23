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

---

## [RUST-EP-007] Calibracion 0.80 SVG y Zoom-Pan animado con proyeccion de callouts en Camtasia 10.0
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Windows / Camtasia 10.0 / Python 3.13 / CursoRust Ep 049`
- **Ocurrencias:** `2`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Los recuadros anim_drawnperfectrectangle.svg quedaban desplazados o encogidos ~10% respecto al target y no existia Zoom & Pan coordinado en placas de codigo ni desenrollado de dicts al auditar tras edicion manual.
- **Trampa Semántica (Hipótesis Descartadas):** Asumir que anim_drawnperfectrectangle.svg ocupa el 100% de sus 960x540 nominales y que todos los atributos JSON guardados por Camtasia tras edicion manual siguen siendo floats escalares.
- **Causa Raíz:** anim_drawnperfectrectangle.svg dibuja el trazado entre 10% y 90% del viewBox 100x100 (80% util), por lo que escalar por 960x540 encogia el borde hacia dentro. Ademas, Camtasia envuelve borderColor* y scale/translation editados en UI como dicts {defaultValue, interp:'eioe'}.
- **Solución Determinista:** Aplicar SVG_INNER_RATIO = 0.80 (dividiendo ancho/alto por 768.0 y 432.0 en make_rect_callout), animar Zoom & Pan en Track 2 con compute_safe_zoom_pan() y attach_zoom_pan_animations() (animationTracks.visual + keyframes interp='eioe'), proyectar Track 3 via transform_rect_for_zoom() sobre mesetas estables de zoom y usar _num() en auditar_tscproj_rust.py para desempaquetar defaultValue en parámetros editados manualmente en UI.
- **Evidencia de Verificación (Provenance):** Inspeccion directa de anim_drawnperfectrectangle.svg + BlendModePreview.tscproj + auditar_tscproj_rust.py (0 errores) + verify_immutability.py + 7 hojas ep049_zoom_proof_01..07.jpg verificadas visualmente. | Recurrencia #2 (2026-12-17): Validado en vivo en Camtasia por Jesús Conde (Ep 049): el uso de Zoom & Pan en placas de código hace el seguimiento mucho más claro; adoptado como estándar exitoso para futuros episodios.

---

## [RUST-EP-011] Calibración geométrica de tarjetas conceptuales Nano Banana 3 y limpieza de cabeceras en Ep. 050
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-18`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Windows 11, Rust 2024 Edition, Python 3.13, Camtasia 10.0 (3840x2160 @ 60 fps), Nano Banana 3 + Chromium DOM + ElevenLabs PVC + Scribe`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Los recuadros SVG de callouts en diapositivas conceptuales aparecen desplazados hacia arriba-izquierda o cortando textos respecto a las tarjetas reales en las hojas de prueba; y auditar_tscproj_rust.py rechaza metadatos_youtube_ep050.txt por '<' y '>' presentes en la cabecera del archivo.
- **Trampa Semántica (Hipótesis Descartadas):** Confiar en coordenadas aproximadas a ojo sobre hojas cuadrícula de diapositivas conceptuales Nano Banana 3 o incluir '<'/'<=' en líneas de comentario/cabecera dentro de metadatos_youtube_epNNN.txt asumiendo que solo cuenta en el título o descripción.
- **Causa Raíz:** La estimación visual de coordenadas sobre miniaturas con rejilla provoca desplazamientos de 40 a 100 px respecto a los bordes reales generados por Nano Banana 3 en 3840x2160; además, el auditor de metadatos de YouTube cuenta cualquier '<' o '>' incluso en cabeceras descriptivas (por ejemplo '<= 100').
- **Solución Determinista:** Medir programáticamente los paneles reales sobre los PNG 4K (perfil horizontal/vertical de luminancia frente al fondo local, añadiendo ~16-20 px de margen exterior) para calcular los rect_4k conceptuales de cada callout a escala 1.00, y generar hojas de prueba epNNN_zoom_proof_*.jpg combinando Zoom & Pan simulado + recuadros 0.80 proyectados antes de auditar el .tscproj con auditar_tscproj_rust.py. Asimismo, mantener los encabezados de metadatos_youtube_*.txt libres de '<', '>', '<=' o '->'.
- **Evidencia de Verificación (Provenance):** Episodio 050: cargo test (8 passed, 0 failed), cargo clippy --all-targets -- -D warnings (0 warnings), 26 slides 4K (12 código con code_overflow=0px y term_overflow=0px + 14 conceptuales con rectángulos medidos), locución 1632.24 s + Scribe 1639.94 s, 9 hojas ep050_zoom_proof_01..09.jpg verificadas visualmente sin recortes ni solapamientos, y python scripts/auditar_tscproj_rust.py con 0 errores tanto en 050_CursoRust_UtilityTraits_y_Operadores.tscproj como en metadatos_youtube_ep050.txt.

---

## [RUST-EP-012] Producción Ep. 051 rustgrep CLI: rangos contiguos en union_code_box, Zero Phantom Reference en tests y perfilado exacto de tarjetas
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-19`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Windows 11, Rust 2024 Edition, Python 3.13, Camtasia 10.0 (3840x2160 @ 60 fps), Nano Banana 3 + Chromium DOM + ElevenLabs PVC + Scribe`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Un callout naranja sobre slide_15 recortaba la parte derecha de la línea 158 intermedia y las tarjetas de slide_25 quedaban desplazadas ~60 px hacia arriba; además, se evitó un HTTP 429 temporal de Nano Banana 3 reintentando las 2 láminas afectadas tras el reset de 2–3 s.
- **Trampa Semántica (Hipótesis Descartadas):** Pasar solo la primera y última línea ([157, 164]) a union_code_box en lugar del rango completo, o asumir que la ventana superior de código de un test incluye todas las pruebas narradas cuando la salida de cargo test en terminal sí muestra las 8.
- **Causa Raíz:** Al pasar un subconjunto no contiguo de líneas a union_code_box (por ejemplo [157, 164] saltando la línea 158 más larga), el borde derecho corta líneas intermedias; y la detección de borde en tarjetas con subtítulo cercano a la fila 1 requiere perfil horizontal/vertical explícito para clavar y1/y2.
- **Solución Determinista:** Ejecutar primero el script de medición geométrica sobre los PNG 4K (perfil de luminancia frente al fondo local, afinando cualquier card cuyo título o brillo superior desplace el tope) y verificar todas las hojas ep051_zoom_proof_*.jpg; usar union_code_box sobre el rango completo de líneas resaltadas (157..164 en slide_15) y enfocar siempre el panel TERMINAL durante referencias a tests que no están en la ventana superior de código (slide_22).
- **Evidencia de Verificación (Provenance):** Episodio 051 (rustgrep Parte 1): cargo test (8 passed, 0 failed), cargo clippy --all-targets -- -D warnings (0 warnings), 4 demos CLI verificadas, capturas reales antipatron_expect (exit 101) y warning_must_use, locución 1761.35 s + Scribe 3626 palabras, 26 slides 4K (12 código con 0px overflow + 14 conceptuales QA ok), 9 hojas ep051_zoom_proof_01..09.jpg verificadas visualmente sin cortes ni phantom references, listo para auditoría y exportación MP4 en Camtasia.

---

## [RUST-EP-014] Produccion Ep. 052 rustgrep v2 (TDD, env::var, io::Write): lotes 5+5+4, precheck de tarjetas y 3 mesetas Zoom & Pan en codigo extenso
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-22`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Windows 11, PowerShell 5.1, Rust 2024 Edition, Camtasia 10.0 4K@60fps, ElevenLabs eleven_multilingual_v2 + Scribe`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Produccion completa del Episodio 052 (Proyecto CLI rustgrep Parte 2: TDD, variables de entorno, stderr y io::Write) con 26 laminas hibridas 4K, audio de 31:38 min y proyecto Camtasia 4K@60fps.
- **Trampa Semántica (Hipótesis Descartadas):** Usar env::set_var en tests paralelos o env::var().is_ok() para booleanos; confiar en el ROI automatico de find_border_box sin precheck visual en glow de tarjetas adyacentes (slide_03 b4/b5, slide_12 stderr_mid/result, slide_26 gh/portal); aceptar un diagrama conceptual de IA sin verificar la firma exacta de retorno.
- **Causa Raíz:** env::set_var paso a ser unsafe en Rust 2024 (error[E0133]), .is_ok() en env::var evalua '0'/'false' como true, lanzar 14 image-generator simultaneos provoca HTTP 429, y el diagrama IA de slide_19 simplifico Result<ResumenEjecucion, Box<dyn Error>> a Result<(), ...>.
- **Solución Determinista:** Batch de Nano Banana 3 en 5+5+4 (0 errores 429). Crate rustgrep v2 con Config::build_with_env(args, Option<&str>) (precedencia CLI -i/-s > RUSTGREP_IGNORE_CASE > false, 0 unsafe), interpretar_booleano_entorno (sin .is_ok()), y run_with_writers<WOut: Write, WErr: Write> con stdout/stderr separados y probados en memoria con Vec<u8>. Precheck visual 4K con ep052_card_precheck_*.jpg + ajuste de bordes simetricos antes del montaje, 3 mesetas Zoom & Pan (max_zoom 2.45) en slide_20, y validacion fonetica previa + auditoria Scribe (TOTAL_PHONETIC_VIOLATIONS=0).
- **Evidencia de Verificación (Provenance):** Ep. 052: cargo test 10 passed/0 failed (exit 0); cargo clippy --all-targets -- -D warnings (exit 0); tdd_paso1_rojo.rs exit 101 y error_e0133_set_var.rs E0133 capturados; validate_phonetics [PHONETICS OK] y Scribe TOTAL_PHONETIC_VIOLATIONS=0 (3859 palabras, 1898.01s); 12/12 code slides 0px overflow; qa_sheet_01..07 y ep052_zoom_proof_01..09 inspeccionados; auditar_tscproj_rust.py exit 0 (0 errores, 0 '<', 0 '>').

---

## [RUST-EP-018] RUST-EP-018 — Episodio 053 (rustgrep v3): clap v4 minimalista en Windows GNU y producción 4K60 verificada
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-23`
- **Ámbito:** `camtasia_y_publicacion`
- **Entorno / Herramientas:** `Windows 11, Rust 2024 Edition (x86_64-pc-windows-gnu), clap v4, thiserror v2, anyhow v1, Camtasia 10.0 4K@60fps, ElevenLabs eleven_multilingual_v2 + Scribe`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Al añadir clap = "4" con features por defecto en el target x86_64-pc-windows-gnu, cargo test falla con `error calling dlltool 'dlltool.exe': program not found` en windows-sys. Además, en el montaje del Episodio 053 (rustgrep v3) se consolida el flujo híbrido 4K completo con ritmo dinámico y sin bibliografía general repetida en vídeo.
- **Trampa Semántica (Hipótesis Descartadas):** No asumir que un fallo de `dlltool.exe` al compilar clap v4 requiere instalar MinGW completo ni cambiar a MSVC; basta ajustar `default-features = false` con las 6 features explícitas de CLI para mantener compilaciones rápidas y limpias. Tampoco usar índices globales para extractos múltiples: pasar `custom_line_labels` con numeración real de archivo.
- **Causa Raíz:** La feature por defecto `color` de clap v4 arrastra `anstyle-wincon` -> `windows-sys` en el target x86_64-pc-windows-gnu, que requiere `dlltool.exe` (no presente en este host). Desactivar las features por defecto elimina la dependencia innecesaria y acelera la compilación.
- **Solución Determinista:** Declarar en Cargo.toml: clap = { version = "4", default-features = false, features = ["std", "derive", "env", "help", "usage", "error-context"] }, junto a thiserror = "2" y anyhow = "1". Reutilizar este patrón en cualquier CLI futura bajo x86_64-pc-windows-gnu. En producción audiovisual Ep. 053: 32 láminas híbridas 4K (20 conceptuales variadas Pixar/cómic/split/diorama/pipeline + 12 de código determinista con custom_line_labels en slide_04 y slide_18), portada 22.78s, 0 láminas estáticas >48s, 17 láminas con Zoom & Pan interp='eioe', y sin bibliografía general repetida en vídeo.
- **Evidencia de Verificación (Provenance):** cargo test (12 passed; 0 failed, 0.51s), cargo clippy --all-targets -- -D warnings (0 warnings), extract_ep053_scribe.py (3152 words, 1526.30s, TOTAL_PHONETIC_VIOLATIONS=0), normalizar_y_qa_slides.py (32 PNG 4K + 8 QA sheets), construir_ep053_camtasia_orfebreria.py (Track2=32, Track3=69, 17/17 Zoom & Pan, 9 zoom proofs inspeccionados), auditar_tscproj_rust.py (0 errores, 0 '<', 0 '>'), parse_youtube_meta (title=88, desc=4028, tags=263 chars).
