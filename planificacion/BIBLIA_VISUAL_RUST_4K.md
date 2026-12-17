# Biblia Visual 4K (`CursoRust` — `3840x2160 @ 60 fps`)

## 1. Principio Rector: Sistema Visual Híbrido
La auditoría de las producciones anteriores demostró dos verdades complementarias:
1. Los vídeos clásicos `001–048` destacaban por la claridad del **código real en VS Code + terminal Cargo** y esquemas oscuros sobrios.
2. En producciones recientes con **Nano Banana 3** (`011SistemasLiquidosModelosDecision`), las láminas conceptuales en 4K logran un acabado editorial muy superior, **pero los modelos de difusión cometen erratas tipográficas si se les pide texto técnico denso o código fuente**.

Por ello, `CursoRust` adopta una división estricta en dos capas:
- **Capa A — Nano Banana 3 (Conceptual y Arquitectura):** portadas, modelos mentales de memoria (*Stack vs. Heap*, *Ownership*, *Lifetimes*), comparativas C/C++ vs. Rust, árboles de módulos, máquinas de estado y tarjetas de desafío.
- **Capa B — Renderizador Determinista `render_code_slides_4k.py` (Código y Terminal):** todo fragmento de Rust (`.rs`) y toda salida de `cargo run` / `cargo test` / `cargo clippy` / `cargo miri` se genera directamente desde los archivos verificados con **Pygments + Playwright (`3840x2160`)**, replicando la estética **VS Code Dark+ + Terminal integrada** con `0%` de erratas.

---

## 2. Paleta Oficial `CursoRust`

| Rol Cromático | Hex | Uso Principal |
| :--- | :--- | :--- |
| **Fondo Pizarra Profundo** | `#0F172A` / `#181F26` | Lienzo general con rejilla técnica sutil |
| **Superficie Código / Tarjetas** | `#1E1E1E` / `#1E293B` | Paneles VS Code Dark+ y tarjetas conceptuales |
| **Naranja / Cobre Rust (Acento 1)** | `#F74C00` / `#EA580C` | Emblemas Rust, cabeceras de concepto principal, *ownership* |
| **Cian Técnico (Acento 2)** | `#38BDF8` | *Borrow Checker*, lifetimes seguros, flujos verificados |
| **Ámbar Alerta / C++ (Acento 3)** | `#F59E0B` | Contrastes con C/C++, advertencias de compilación, tarjetas de desafío |
| **Verde Compilación OK** | `#4ADE80` | Resultados de `cargo test` / `cargo clippy` en verde |
| **Texto Principal / Secundario** | `#F8FAFC` / `#94A3B8` | Títulos limpios y anotaciones secundarias |

---

## 3. Reglas de Prompting para Nano Banana 3
1. Especificar siempre formato panorámico **16:9**, estética de **infografía técnica editorial oscura en español**, fondo `#0F172A` con rejilla sutil y paleta Rust (`#F74C00`), cian (`#38BDF8`) y ámbar (`#F59E0B`).
2. Limitar el texto dentro de la imagen a **etiquetas cortas y claras en español** (título, 2–4 nodos cortos, flechas de flujo). **Nunca** incluir bloques de código largos ni firmas genéricas complejas dentro del prompt de Nano Banana 3.
3. Dejar aire suficiente alrededor de tarjetas y nodos para poder aplicar enmarcados animados (`Track 3` de Camtasia) sincronizados con Scribe.

---

## 4. Compuerta Obligatoria de QA Visual
1. Ejecutar `python scripts/normalizar_y_qa_slides.py --episode-dir <ruta_episodio>` para normalizar cada imagen a exactamente `3840x2160` RGB PNG y generar hojas de contacto **`2x2`** (`1920x1080` por lámina).
2. Revisar cada lámina con `read_file` antes de montar en Camtasia:
   - Ortografía en español sin caracteres corruptos ni palabras inventadas.
   - Coherencia visual con la narración del bloque.
   - Contraste suficiente para que el muestreo automático `PIL` de Camtasia encuentre un color de acento nativo legible.
