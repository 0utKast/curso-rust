#!/usr/bin/env python3
"""
Automatización de locución en Español con ElevenLabs (Voz profesional Jesús Conde)
y transcripción palabra por palabra con Scribe para CursoRust.

Invariantes obligatorios:
  - Voice ID inviolable: Ktc4t7ceezAxKSLnym7E (Jesús Conde PVC).
  - Modelo obligatorio: eleven_multilingual_v2 (prohibido eleven_v4).
  - Fragmentación <= 2600 chars con previous_text / next_text y caché por bloque.
  - Ensamblado FFmpeg: MP3 192 kbps @ 44.1 kHz mono con pausa de 0.45 s.
  - Exportación de marcas palabra a palabra (Scribe) cuando se pasa --scribe.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
import uuid
from pathlib import Path
from typing import List, Optional, Tuple

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

JESUS_CONDE_VOICE_ID = "Ktc4t7ceezAxKSLnym7E"
DEFAULT_TTS_MODEL = "eleven_multilingual_v2"
DEFAULT_OUTPUT_FORMAT = "mp3_44100_192"
FALLBACK_OUTPUT_FORMAT = "mp3_44100_128"
MAX_CHARS_PER_CHUNK = 2600


def load_elevenlabs_api_key() -> str:
    """Carga ELEVENLABS_API_KEY sin exponer su valor."""
    if os.environ.get("ELEVENLABS_API_KEY"):
        return os.environ["ELEVENLABS_API_KEY"].strip()

    script_dir = Path(__file__).resolve()
    repo_root = script_dir.parents[1]
    candidates = [
        repo_root / ".env",
        Path.cwd() / ".env",
        Path(r"C:\Users\educa\Documents\Mods_cyberpunk2077\.env"),
        Path(r"c:\proyectos_python\Mods_Fallout\.env"),
        Path.home() / ".env",
    ]
    for env_path in candidates:
        if env_path.exists():
            for raw_line in env_path.read_text(encoding="utf-8", errors="ignore").splitlines():
                line = raw_line.strip()
                if not line or line.startswith("#") or "=" not in line:
                    continue
                k, v = line.split("=", 1)
                if k.strip() == "ELEVENLABS_API_KEY":
                    key = v.strip().strip('"').strip("'")
                    if key:
                        return key
    raise RuntimeError("No se encontró ELEVENLABS_API_KEY en variables de entorno ni archivos .env conocidos.")


def parse_paragraphs(voiceover_path: Path) -> List[str]:
    text = voiceover_path.read_text(encoding="utf-8").strip()
    paragraphs = [p.strip() for p in re.split(r"\n\s*\n", text) if p.strip()]
    if not paragraphs:
        raise ValueError(f"El archivo {voiceover_path} no contiene párrafos.")
    return paragraphs


def detect_block_sizes(episode_dir: Path, total_paragraphs: int) -> Optional[List[int]]:
    candidates = sorted(episode_dir.glob("guion_narrativo_*.txt"))
    if not candidates:
        return None
    lines = candidates[0].read_text(encoding="utf-8").splitlines()
    block_sizes: List[int] = []
    current_count = 0
    in_block = False
    for raw in lines:
        ln = raw.strip()
        if not ln:
            continue
        if re.match(r"^\[\d{2}:\d{2}:\d{2}\]", ln):
            if in_block and current_count > 0:
                block_sizes.append(current_count)
            in_block = True
            current_count = 0
            continue
        if not in_block:
            continue
        if ln.startswith("=") or ln.startswith("-") or ln.startswith("[") or ln.startswith("•") or ln.endswith("]"):
            continue
        current_count += 1
    if in_block and current_count > 0:
        block_sizes.append(current_count)
    if sum(block_sizes) == total_paragraphs and block_sizes:
        return block_sizes
    return None


def build_safe_chunks(paragraphs: List[str], episode_dir: Path, max_chars: int = MAX_CHARS_PER_CHUNK) -> List[Tuple[str, str, List[int]]]:
    block_sizes = detect_block_sizes(episode_dir, len(paragraphs))
    raw_groups: List[Tuple[str, List[Tuple[int, str]]]] = []
    indexed = list(enumerate(paragraphs, 1))
    if block_sizes:
        idx = 0
        for b_num, count in enumerate(block_sizes, 1):
            raw_groups.append((f"bloque_{b_num:02d}", indexed[idx : idx + count]))
            idx += count
    else:
        raw_groups.append(("parte", indexed))

    final_chunks: List[Tuple[str, str, List[int]]] = []
    for base_label, item_list in raw_groups:
        sub_chunks: List[Tuple[str, List[int]]] = []
        buf: List[str] = []
        buf_ids: List[int] = []
        buf_len = 0
        for p_idx, p in item_list:
            added_len = len(p) + (2 if buf else 0)
            if buf and (buf_len + added_len > max_chars):
                sub_chunks.append(("\n\n".join(buf), buf_ids))
                buf = [p]
                buf_ids = [p_idx]
                buf_len = len(p)
            else:
                buf.append(p)
                buf_ids.append(p_idx)
                buf_len += added_len
        if buf:
            sub_chunks.append(("\n\n".join(buf), buf_ids))

        if len(sub_chunks) == 1:
            lbl = base_label if base_label != "parte" else "parte_01"
            final_chunks.append((lbl, sub_chunks[0][0], sub_chunks[0][1]))
        else:
            for s_idx, (sc, ids) in enumerate(sub_chunks, 1):
                lbl = f"{base_label}_p{s_idx}" if base_label != "parte" else f"parte_{s_idx:02d}"
                final_chunks.append((lbl, sc, ids))
    return final_chunks


def http_post_with_retry(req_builder, retries: int = 3) -> bytes:
    last_err: Optional[Exception] = None
    for attempt in range(1, retries + 1):
        try:
            req = req_builder()
            with urllib.request.urlopen(req, timeout=240) as resp:
                return resp.read()
        except urllib.error.HTTPError as e:
            err_body = e.read().decode("utf-8", errors="replace")
            last_err = RuntimeError(f"HTTP {e.code}: {err_body}")
            if e.code in (429, 500, 502, 503, 504) and attempt < retries:
                time.sleep(4 * attempt)
                continue
            raise last_err
        except Exception as e:
            last_err = e
            if attempt < retries:
                time.sleep(4 * attempt)
                continue
            raise
    assert last_err is not None
    raise last_err


def tts_synthesize(api_key: str, text: str, prev_text: Optional[str], next_text: Optional[str], voice_id: str) -> bytes:
    payload = {
        "text": text,
        "model_id": DEFAULT_TTS_MODEL,
        "voice_settings": {
            "stability": 0.66,
            "similarity_boost": 0.85,
            "style": 0.0,
            "use_speaker_boost": True,
            "speed": 1.0,
        },
    }
    if prev_text:
        payload["previous_text"] = prev_text[-500:]
    if next_text:
        payload["next_text"] = next_text[:500]
    body_bytes = json.dumps(payload).encode("utf-8")

    for fmt in (DEFAULT_OUTPUT_FORMAT, FALLBACK_OUTPUT_FORMAT):
        url = f"https://api.elevenlabs.io/v1/text-to-speech/{voice_id}?output_format={fmt}"
        try:
            return http_post_with_retry(
                lambda u=url: urllib.request.Request(
                    u,
                    data=body_bytes,
                    headers={"xi-api-key": api_key, "Content-Type": "application/json", "Accept": "audio/mpeg"},
                    method="POST",
                )
            )
        except RuntimeError as err:
            if fmt != FALLBACK_OUTPUT_FORMAT and "output_format" in str(err).lower():
                continue
            raise
    raise RuntimeError("No se pudo sintetizar audio en ElevenLabs.")


def probe_duration_seconds(mp3_path: Path) -> float:
    res = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(mp3_path)],
        capture_output=True,
        text=True,
        check=True,
    )
    return float(res.stdout.strip())


def concat_mp3_with_pause(chunk_files: List[Path], output_master: Path, pause_sec: float) -> float:
    inputs: List[str] = []
    filter_parts: List[str] = []
    idx_counter = 0
    for i, fpath in enumerate(chunk_files):
        inputs.extend(["-i", str(fpath)])
        filter_parts.append(f"[{idx_counter}:a]")
        idx_counter += 1
        if i < len(chunk_files) - 1 and pause_sec > 0:
            inputs.extend(["-f", "lavfi", "-t", f"{pause_sec:.2f}", "-i", "anullsrc=r=44100:cl=mono"])
            filter_parts.append(f"[{idx_counter}:a]")
            idx_counter += 1
    concat_filter = "".join(filter_parts) + f"concat=n={idx_counter}:v=0:a=1[outa]"
    subprocess.run(
        [
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
            *inputs, "-filter_complex", concat_filter, "-map", "[outa]",
            "-ar", "44100", "-ac", "1", "-b:a", "192k", str(output_master),
        ],
        check=True,
    )
    return probe_duration_seconds(output_master)


def transcribe_scribe_words(api_key: str, mp3_path: Path, out_json: Path) -> None:
    """Obtiene marcas de tiempo palabra por palabra usando ElevenLabs Scribe."""
    boundary = f"----CursoRustBoundary{uuid.uuid4().hex}"
    fields = {"model_id": "scribe_v1", "language_code": "spa", "timestamps_granularity": "word"}
    parts: List[bytes] = []
    for k, v in fields.items():
        parts.append(f"--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n".encode("utf-8"))
    parts.append(
        f"--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{mp3_path.name}\"\r\n"
        f"Content-Type: audio/mpeg\r\n\r\n".encode("utf-8")
    )
    parts.append(mp3_path.read_bytes())
    parts.append(f"\r\n--{boundary}--\r\n".encode("utf-8"))
    body = b"".join(parts)

    req = urllib.request.Request(
        "https://api.elevenlabs.io/v1/speech-to-text",
        data=body,
        headers={"xi-api-key": api_key, "Content-Type": f"multipart/form-data; boundary={boundary}", "Accept": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=300) as resp:
        data = resp.read().decode("utf-8")
    out_json.write_text(data, encoding="utf-8")
    print(f"[SCRIBE OK] {out_json.name}")


PHONETIC_RULES = [
    (re.compile(r"\bc\s+m[aá]s\s+m[aá]s\b", re.I), "Sustituir 'C más más' por 'C plus plus'"),
    (re.compile(r"c\+\+", re.I), "Sustituir 'C++' literal por 'C plus plus'"),
    (re.compile(r"\bwebgpu\b", re.I), "Sustituir 'WebGPU' por 'Web Ge Pe U' (evita pronunciación 'Web Ye pe u')"),
    (re.compile(r"\bwgpu\b", re.I), "Sustituir 'wgpu' por '\"uve doble ge pe u\",'"),
    (re.compile(r"\bwgsl\b", re.I), "Sustituir 'WGSL' por '\"uve doble ge ese ele\",'"),
    (re.compile(r"\bw3c\b", re.I), "Sustituir 'W3C' por '\"uve doble tres ce\",'"),
    (re.compile(r"\bpunto\s+(?:rs|py|log|toml|esp|esm|esl|psc|pex|ba2|bgsm|dds|md|json|txt)\b", re.I), "Extensión sin deletreo aislado (ej. '\"punto erre ese\",' o describir naturalmente)"),
    (re.compile(r"\bhache\b", re.I), "Escribir 'ache' sin h inicial"),
    (re.compile(r"\b(?:cero|uno|dos|tres|cuatro|cinco|seis|siete|ocho|nueve|diez)\s+coma\s+(?:cero|uno|dos|tres|cuatro|cinco|seis|siete|ocho|nueve)\b", re.I), "Usar 'punto' en decimales, nunca 'coma'"),
    (re.compile(r"\b(?:fijaos|observad|ved|ten[eé]is|ven[ií]s|pod[eé]is|vuestr[oa]s?)\b", re.I), "Trato directo en singular ('tú'), prohibido plural 'vosotros'"),
    (re.compile(r"\b(?:el\s+famoso|la\s+famosa)\b", re.I), "Evitar muletilla 'el famoso / la famosa'"),
    (re.compile(r"\braii\b", re.I), "Sustituir 'RAII' por '\"erre a i i\",' (evita pronunciación 'Ray')"),
    (re.compile(r"\butf\s+ocho\b", re.I), "Escribir 'UTF-8' directamente"),
    (re.compile(r"\bu\s+size\b", re.I), "Escribir 'u-size' con guion"),
    (re.compile(r"\brast\s+c[eé]\b", re.I), "Escribir 'el compilador de Rust' o 'rast-cé' con guion"),
    (re.compile(r"\b[a-z][a-z0-9]*_[a-z0-9_]+\b"), "Evitar identificadores snake_case literales en locución"),
]


def validate_phonetics(text: str) -> List[str]:
    """Valida reglas maestras fonéticas y editoriales antes de sintetizar audio."""
    issues: List[str] = []
    for line_no, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            continue
        for pat, msg in PHONETIC_RULES:
            for m in pat.finditer(line):
                issues.append(f"L{line_no}: '{m.group(0)}' -> {msg}")
    return issues


def main() -> None:
    parser = argparse.ArgumentParser(description="Síntesis ElevenLabs Jesús Conde (eleven_multilingual_v2) + Scribe.")
    parser.add_argument("--input", required=True, help="Ruta a locucion_elevenlabs_*.txt")
    parser.add_argument("--voice-id", default=JESUS_CONDE_VOICE_ID, help="Voice ID (default Jesús Conde).")
    parser.add_argument("--pause-sec", type=float, default=0.45, help="Pausa entre bloques en segundos.")
    parser.add_argument("--force", action="store_true", help="Regenerar bloques ya cacheados.")
    parser.add_argument("--dry-run", action="store_true", help="Simula cortes y caracteres sin llamar a la API.")
    parser.add_argument("--scribe", action="store_true", help="Genera marcas palabra por palabra con ElevenLabs Scribe.")
    parser.add_argument("--skip-phonetic-check", action="store_true", help="Omite validación fonética automática (solo emergencias).")
    args = parser.parse_args()

    input_path = Path(args.input).resolve()
    if not input_path.exists():
        raise FileNotFoundError(f"No existe {input_path}")

    raw_text = input_path.read_text(encoding="utf-8")
    if not args.skip_phonetic_check:
        issues = validate_phonetics(raw_text)
        if issues:
            report = "\n".join(f"  - {it}" for it in issues)
            raise ValueError(f"[PHONETICS FAIL] Se encontraron {len(issues)} incumplimientos en {input_path.name}:\n{report}")
        print(f"[PHONETICS OK] {input_path.name} cumple todas las reglas fonéticas y editoriales.")

    ep_dir = input_path.parent
    paragraphs = parse_paragraphs(input_path)
    chunks = build_safe_chunks(paragraphs, ep_dir)
    total_chars = sum(len(c[1]) for c in chunks)

    print(f"Archivo: {input_path.name} | {len(paragraphs)} párrafos | {len(chunks)} bloques | {total_chars:,} chars")
    if args.dry_run:
        for i, (lbl, txt, pids) in enumerate(chunks, 1):
            print(f"  [{i:02d}] {lbl:<14} P{pids} -> {len(txt):4,} chars")
        print("[DRY-RUN OK] Sin consumo de créditos.")
        return

    out_dir = ep_dir / "audio_es"
    out_dir.mkdir(parents=True, exist_ok=True)
    api_key = load_elevenlabs_api_key()

    chunk_files: List[Path] = []
    manifest_chunks = []
    cursor_s = 0.0
    for idx, (lbl, txt, pids) in enumerate(chunks):
        prev_t = chunks[idx - 1][1] if idx > 0 else None
        next_t = chunks[idx + 1][1] if idx + 1 < len(chunks) else None
        cpath = out_dir / f"{idx + 1:02d}_{lbl}_jesus_conde.mp3"
        if cpath.exists() and cpath.stat().st_size > 10_000 and not args.force:
            dur = probe_duration_seconds(cpath)
            print(f"[CACHE] {cpath.name} ({dur:.2f}s)")
        else:
            audio = tts_synthesize(api_key, txt, prev_t, next_t, args.voice_id)
            cpath.write_bytes(audio)
            dur = probe_duration_seconds(cpath)
            print(f"[TTS OK] {cpath.name} ({dur:.2f}s)")
        manifest_chunks.append({"index": idx + 1, "label": lbl, "paragraph_indices": pids, "start_s": round(cursor_s, 3), "end_s": round(cursor_s + dur, 3)})
        cursor_s += dur + args.pause_sec
        chunk_files.append(cpath)

    stem_clean = input_path.stem.replace("locucion_elevenlabs_", "")
    master_mp3 = out_dir / f"locucion_{stem_clean}_jesus_conde_completa.mp3"
    dur_master = concat_mp3_with_pause(chunk_files, master_mp3, args.pause_sec)
    (out_dir / "chunks_manifest.json").write_text(json.dumps({"chunks": manifest_chunks}, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"[MASTER OK] {master_mp3.name} ({dur_master:.2f}s)")

    if args.scribe:
        transcribe_scribe_words(api_key, master_mp3, out_dir / f"es_{stem_clean}_scribe_words.json")


if __name__ == "__main__":
    main()
