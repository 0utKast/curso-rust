---
trigger: model_decision
description: "Reglas de locución en español con ElevenLabs (voz Jesús Conde PVC Ktc4t7ceezAxKSLnym7E, modelo eleven_multilingual_v2), diccionario fonético técnico de Rust y generación de marcas de tiempo palabra por palabra con Scribe."
---

# Reglas de Locución y Fonética Rust (`CursoRust`)

1. **Protección inviolable de voz y modelo obligatorio:**
   - Usar **siempre** la voz PVC de **Jesús Conde** (`voice_id: Ktc4t7ceezAxKSLnym7E`) con el modelo **`eleven_multilingual_v2`**.
   - **Prohibido** usar `eleven_v4` con esta voz. **Prohibido** borrar, renombrar o modificar esta voz.
2. **Normas maestras obligatorias (`elevenlabs-fonetica-es-en.md`, globales + validador en `scripts/automatizar_locucion_es.py`):**
   - **`C++` siempre escrito `C plus plus`:** **PROHIBIDO** escribir `C más más`, `C mas mas` o `C++` literal en `locucion_elevenlabs_*.txt`.
   - **`WebGPU` siempre escrito `Web Ge Pe U`** (evita que ElevenLabs pronuncie *"Web Ye pe u"*), y para los términos asociados: **`wgpu`** → `"uve doble ge pe u",`, **`WGSL`** → `"uve doble ge ese ele",` y **`W3C`** → `"uve doble tres ce",`.
   - **Comillas dobles + coma obligatoria (`"...",`) en toda sigla o extensión deletreada** (evita sinalefas y fusiones con la palabra siguiente): `.rs` -> **`"punto erre ese",`** (o `"punto erre ese".` al final de oración), `RAII` -> **`"erre a i i",`** (evita que pronuncie *"Ray"*).
   - **Letra `H` siempre escrita `ache`** (nunca `hache`).
   - **Decimales y versiones siempre con `punto`** (nunca *«coma»*): `cero punto cero cero`, `cero punto cero seis`.
   - **Siglas lexicalizadas directas:** `CPU`, `GPU`, `RAM`, `API`, `CLI`, `FFI`, `HTTP`, `TCP`, `UTF-8` (nunca `UTF ocho`).
   - **Términos Rust críticos:** `u-size` (con guion, nunca `u size`), `i-size`, `el compilador de Rust` (o `rast-cé` con guion, nunca `rast cé`), `must-use`, `zero-copy`, `treit` / `treits`.
   - **Trato en singular (`tú`):** Prohibido *«fijaos»*, *«observad»*, *«ved»*, *«tenéis»*, *«venís»*, *«podéis»*, *«vuestro»*.
   - **Prohibido `el famoso` / `la famosa`.**
   - **Prohibido pronunciar nombres de archivo internos `snake_case` o extensiones `.log`/`.rs` crudas con barras:** describir su función natural (*«nuestro archivo de diagnóstico»*, *«nuestra batería de pruebas de integración»*, *«nuestro archivo de registro de muestra»*).
3. **Segmentación segura y continuidad prosódica:**
   - Dividir el guion (`locucion_elevenlabs_*.txt`) en fragmentos `<= 2600` caracteres alineados a bloques narrativos, propagando `previous_text` (últimos 500 chars) y `next_text` (primeros 500 chars).
   - Ensamblar el máster con FFmpeg a `mp3 192 kbps @ 44.1 kHz mono` insertando pausa de `0.45 s` entre bloques, con caché por bloque (`> 10 KB`).
   - Ejecutar siempre `--dry-run` primero: `automatizar_locucion_es.py` ejecuta automáticamente el **validador fonético bloqueante (`validate_phonetics`)** antes de consumir créditos.
4. **Scribe palabra por palabra:**
   - Tras ensamblar el máster de locución, generar `es_*_scribe_words.json` con ElevenLabs Scribe para sincronizar diapositivas, placas de código y enmarcados al milisegundo.
5. **Referencias editoriales sin numeración interna de capítulos de libro:**
   - Se deben citar libros y autores O'Reilly como fuentes de autoridad, pero **prohibido mencionar en locución o diapositivas números de capítulo internos de un libro** (p. ej. *"en el capítulo 12"*) cuando la numeración de episodios del curso sea distinta (~Ep. 49/50/51). En cierres o avances de temas futuros, referirse siempre de forma genérica (*"en próximos episodios"*).
