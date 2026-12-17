---
trigger: model_decision
description: "Biblia visual 4K (3840x2160) para CursoRust: división estricta entre Nano Banana 3 (diagramas conceptuales/arquitectura) y renderizado determinista de código Rust/terminal Cargo, más QA visual obligatorio en hojas 2x2."
---

# Reglas Visuales 4K Híbridas (`CursoRust`)

1. **Separación estricta entre Nano Banana 3 y código determinista:**
   - **Nano Banana 3 (`3840x2160`):** Usar EXCLUSIVAMENTE para portadas de episodio, diagramas conceptuales (*Ownership*, *Stack vs. Heap*, *Lifetimes*, árboles de módulos, máquinas de estado, *Tokio/Async*), comparativas C/C++ vs. Rust y tarjetas de desafío.
   - **Prohibición de código generado por difusión:** NUNCA pedir a Nano Banana 3 listados largos de código Rust ni salidas de compilador/terminal (los modelos de difusión introducen erratas como `noul` por `bool` o llaves corruptas).
   - **Placas de código y terminal (`scripts/render_code_slides_4k.py`):** Todo código fuente `.rs` y toda salida de `cargo run`, `cargo test`, `cargo clippy` y `cargo miri` debe renderizarse de forma **100% determinista en `3840x2160`** directamente desde los archivos verificados del proyecto del episodio, con estética VS Code Dark+ y terminal integrada.
2. **Paleta unificada `CursoRust`:**
   - Fondo base pizarra oscura (`#0F172A` / `#181F26`) con rejilla técnica sutil.
   - Acento principal **Naranja/Cobre Rust** (`#F74C00` / `#EA580C`).
   - Acento secundario **Cian Técnico** (`#38BDF8`) para garantías del compilador, *Borrow Checker* y flujos seguros.
   - Acento **Ámbar** (`#F59E0B`) para comparativas C/C++, alertas y desafíos.
3. **Compuerta obligatoria de QA visual:**
   - Normalizar todas las láminas a `3840x2160` PNG y generar hojas de contacto `2x2` (`scripts/normalizar_y_qa_slides.py`).
   - Inspeccionar visualmente todas las láminas con `read_file` antes de montar en Camtasia para descartar cualquier errata ortográfica o artefacto.
4. **Correspondencia Visual-Narrativa Estricta (*Zero Phantom Reference*):**
   - Nunca narrar ni subrayar una salida de herramienta, advertencia de compilador/Clippy, firma alternativa o símbolo si ese artefacto exacto no está **visiblemente renderizado en pantalla y dentro del encuadre activo de zoom** en ese instante.
   - Si la locución cita un diagnóstico o contraste (p. ej. `cargo clippy --needless_lifetimes` sobre código ya corregido), capturar la salida real mediante `cargo` / `rustc`, renderizar el panel `TERMINAL · CARGO` integrado en la propia placa sin recortes (`term_overflow_px == 0`) y hacer *pan* hacia él en Camtasia en el segundo exacto en que se nombra. El alumno jamás debe buscar en vano un elemento inexistente en las líneas subrayadas.
