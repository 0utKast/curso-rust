#!/usr/bin/env python3
"""
Auditor independiente de proyectos Camtasia 10.0 (.tscproj) y validador estricto
de metadatos YouTube Studio (0 ocurrencias de < y >, enlace obligatorio a videotutoriales.com).
"""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

EDIT_RATE = 705600000
FPS = 60
TICKS_PER_FRAME = EDIT_RATE // FPS
W, H = 3840, 2160
PORTAL_URL = "https://videotutoriales.com/"


def ffprobe_duration(path: pathlib.Path) -> float:
    out = subprocess.check_output(
        ["ffprobe", "-v", "error", "-print_format", "json", "-show_format", str(path)],
        text=True,
    )
    return float(json.loads(out)["format"]["duration"])


def audit_youtube_meta(meta_path: pathlib.Path) -> int:
    if not meta_path.exists():
        print(f"[YOUTUBE META FAIL] No existe: {meta_path}")
        return 1
    text = meta_path.read_text(encoding="utf-8")
    errors: list[str] = []
    lt_count = text.count("<")
    gt_count = text.count(">")
    if lt_count > 0 or gt_count > 0:
        errors.append(f"Se encontraron caracteres prohibidos por YouTube Studio: '<'={lt_count}, '>'={gt_count} (sustituir -> por → y evitar <T>).")
    if PORTAL_URL not in text:
        errors.append(f"Falta el enlace obligatorio al portal central: {PORTAL_URL}")
    if errors:
        print(f"[YOUTUBE META FAIL] {meta_path.name}:")
        for e in errors:
            print("  -", e)
        return 1
    print(f"[YOUTUBE META OK] {meta_path.name} | 0 '<', 0 '>', enlace {PORTAL_URL} presente.")
    return 0


def audit_tscproj(tscproj_path: pathlib.Path) -> int:
    if not tscproj_path.exists():
        print(f"[TSCPROJ FAIL] No existe: {tscproj_path}")
        return 1
    proj_dir = tscproj_path.parent
    data = json.loads(tscproj_path.read_text(encoding="utf-8"))
    errors: list[str] = []

    if str(data.get("version")) != "10.0":
        errors.append(f"version != 10.0 ({data.get('version')})")
    if data.get("editRate") != EDIT_RATE:
        errors.append(f"editRate != {EDIT_RATE}")
    if float(data.get("width", 0)) != float(W) or float(data.get("height", 0)) != float(H):
        errors.append(f"Canvas != {W}x{H}")
    if data.get("videoFormatFrameRate") != FPS:
        errors.append(f"FPS != {FPS}")

    dur_map: dict[int, float] = {}
    for entry in data.get("sourceBin", []):
        sid = entry["id"]
        src_rel = entry["src"]
        fpath = pathlib.Path(src_rel) if pathlib.Path(src_rel).is_absolute() else (proj_dir / src_rel)
        if not fpath.exists():
            errors.append(f"Falta medio en disco (id={sid}): {fpath}")
        elif fpath.suffix.lower() in (".mp3", ".mp4", ".wav", ".mkv", ".mov", ".m4a"):
            try:
                dur_map[sid] = ffprobe_duration(fpath)
            except Exception as exc:
                errors.append(f"ffprobe falló en {fpath.name}: {exc}")

    tracks = data["timeline"]["sceneTrack"]["scenes"][0]["csml"]["tracks"]
    if len(tracks) != 5:
        errors.append(f"Pistas != 5 ({len(tracks)})")

    for ti, tr in enumerate(tracks):
        ms = sorted(tr.get("medias", []), key=lambda m: m["start"])
        prev_end = -1
        for m in ms:
            st, du = m["start"], m["duration"]
            if st % TICKS_PER_FRAME != 0 or du % TICKS_PER_FRAME != 0:
                errors.append(f"Track {ti} id={m['id']} no múltiplo de frame")
            if st < prev_end:
                errors.append(f"Track {ti} solape en id={m['id']}")
            prev_end = st + du

    t2_medias = sorted(tracks[2].get("medias", []), key=lambda m: m["start"])
    t2_trans = {(t.get("leftMedia"), t.get("rightMedia")) for t in tracks[2].get("transitions", []) if t.get("name") == "GradientWipe"}
    for a, b in zip(t2_medias, t2_medias[1:]):
        if a["start"] + a["duration"] != b["start"]:
            errors.append(f"Hueco en Track 2 entre {a['id']} y {b['id']}")
        if (a.get("_type") == "IMFile" or b.get("_type") == "IMFile") and (a["id"], b["id"]) not in t2_trans:
            errors.append(f"Falta GradientWipe en Track 2 entre {a['id']} y {b['id']}")

    for ti in (3, 4):
        for m in tracks[ti].get("medias", []):
            d = m.get("def", {})
            if d.get("kind") == "TypeWinSVG":
                r, g, b = d.get("borderColorRed", 0.0), d.get("borderColorGreen", 0.0), d.get("borderColorBlue", 0.0)
                if max(r, g, b) > 0.94:
                    errors.append(f"Track {ti} id={m['id']} color demasiado chillón > 0.94")
            elif d.get("kind") == "remix":
                exp_len = len(d.get("text", "").encode("utf-8"))
                kfs = d.get("textAttributes", {}).get("keyframes", [])
                if kfs:
                    for attr in kfs[0].get("value", []):
                        if attr.get("rangeEnd") != exp_len:
                            errors.append(f"Track {ti} id={m['id']} rangeEnd={attr.get('rangeEnd')} != {exp_len}")

    if errors:
        print(f"[TSCPROJ FAIL] {len(errors)} errores:")
        for e in errors:
            print("  -", e)
        return 1
    print(f"[TSCPROJ OK] {tscproj_path.name} | 4K@60fps | 0 errores.")
    return 0


def main() -> None:
    parser = argparse.ArgumentParser(description="Audita .tscproj Camtasia 4K@60fps y metadatos de YouTube Studio.")
    parser.add_argument("--tscproj", default=None, help="Ruta al archivo .tscproj a auditar.")
    parser.add_argument("--youtube-meta", default=None, help="Ruta al archivo .txt/.md de metadatos YouTube.")
    args = parser.parse_args()

    if not args.tscproj and not args.youtube_meta:
        parser.print_help()
        sys.exit(0)

    rc = 0
    if args.tscproj:
        rc |= audit_tscproj(pathlib.Path(args.tscproj).resolve())
    if args.youtube_meta:
        rc |= audit_youtube_meta(pathlib.Path(args.youtube_meta).resolve())
    sys.exit(rc)


if __name__ == "__main__":
    main()
