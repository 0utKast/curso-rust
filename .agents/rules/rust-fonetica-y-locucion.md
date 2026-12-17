---
trigger: model_decision
description: "Reglas de locución en español con ElevenLabs (voz Jesús Conde PVC Ktc4t7ceezAxKSLnym7E, modelo eleven_multilingual_v2), diccionario fonético técnico de Rust y generación de marcas de tiempo palabra por palabra con Scribe."
---

# Reglas de Locución y Fonética Rust (`CursoRust`)

1. **Protección inviolable de voz y modelo obligatorio:**
   - Usar **siempre** la voz PVC de **Jesús Conde** (`voice_id: Ktc4t7ceezAxKSLnym7E`) con el modelo **`eleven_multilingual_v2`**.
   - **Prohibido** usar `eleven_v4` con esta voz. **Prohibido** borrar, renombrar o modificar esta voz.
2. **Segmentación segura y continuidad prosódica:**
   - Dividir el guion (`locucion_elevenlabs_*.txt`) en fragmentos `<= 2600` caracteres alineados a bloques narrativos, propagando `previous_text` (últimos 500 chars) y `next_text` (primeros 500 chars).
   - Ensamblar el máster con FFmpeg a `mp3 192 kbps @ 44.1 kHz mono` insertando pausa de `0.45 s` entre bloques, con caché por bloque (`> 10 KB`).
   - Ejecutar siempre `--dry-run` primero para validar conteo de caracteres antes de gastar créditos.
3. **Diccionario fonético para términos de Rust:**
   - Seguir siempre `planificacion/DICCIONARIO_FONETICO_RUST.md` al redactar `locucion_elevenlabs_*.txt`.
   - Siglas lexicalizadas como `CPU`, `GPU`, `RAM`, `API`, `CLI`, `FFI`, `HTTP`, `TCP`, `UTF-8` se escriben directamente; evitar deletreos artificiales salvo acrónimos que ElevenLabs deletree mal.
   - Escribir símbolos y operadores como palabras naturales en español cuando sea necesario para que la lectura sea fluida (por ejemplo, evitar signos sueltos `&mut` o `'a` sin contexto hablado claro; usar adaptaciones fonéticas probadas como `trait` / `creit` o `rustc` según el diccionario).
4. **Scribe palabra por palabra:**
   - Tras ensamblar el máster de locución, generar `es_*_scribe_words.json` con ElevenLabs Scribe para sincronizar diapositivas, placas de código y enmarcados al milisegundo.
5. **Referencias editoriales sin numeración interna de capítulos de libro:**
   - Se deben citar libros y autores O'Reilly como fuentes de autoridad, pero **prohibido mencionar en locución o diapositivas números de capítulo internos de un libro** (p. ej. *"en el capítulo 12"*) cuando la numeración de episodios del curso sea distinta (~Ep. 49/50). En cierres o avances de temas futuros, referirse siempre de forma genérica (*"en próximos episodios"*).
