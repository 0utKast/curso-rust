#!/usr/bin/env python3
"""
Constructor maestro de Camtasia 10.0 (3840x2160 @ 60 fps) para CursoRust.
Lee `timeline_manifest.json` del episodio, muestrea colores nativos PIL por slide,
aplica GradientWipe (0.50s), UTF-8 byte rangeEnd en rótulos y candado anti-sobrescritura.
"""

from __future__ import annotations

import argparse
import copy
import datetime
import json
import math
import pathlib
import shutil
import subprocess
import sys
from typing import Any

from PIL import Image, ImageDraw, ImageFont

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

EDIT_RATE = 705600000
FPS = 60
TICKS_PER_FRAME = EDIT_RATE // FPS  # 11760000
W, H = 3840, 2160

TRANS_WIPE_TICKS = int(round(0.50 * FPS)) * TICKS_PER_FRAME
DRAW_FADE_TICKS = int(round(0.85 * FPS)) * TICKS_PER_FRAME
FADE_OUT_TICKS = int(round(1.40 * FPS)) * TICKS_PER_FRAME
SVG_INNER_RATIO = 0.80  # anim_drawnperfectrectangle.svg: path M 10 10 L 10 90 L 90 90 L 90 10 Z
SVG_PATH = pathlib.Path(r"C:\Program Files\TechSmith\Camtasia\Media\Studio\Callouts\anim_drawnperfectrectangle.svg")


def s2t(seconds: float) -> int:
    return int(round(seconds * FPS)) * TICKS_PER_FRAME


def probe_audio(path: pathlib.Path) -> tuple[float, int, int]:
    out = subprocess.check_output(
        ["ffprobe", "-v", "error", "-print_format", "json", "-show_streams", "-show_format", str(path)],
        text=True,
    )
    data = json.loads(out)
    a = next(s for s in data["streams"] if s["codec_type"] == "audio")
    return float(data["format"]["duration"]), int(a["sample_rate"]), int(a["channels"])


class IdGen:
    def __init__(self, start: int = 1) -> None:
        self.val = start

    def next(self) -> int:
        v = self.val
        self.val += 1
        return v


def pick_harmonic_color(slide_colors: dict, fname: str, rank: int = 0) -> tuple[float, float, float]:
    entry = slide_colors.get(fname, {}).get("colors", [])
    if not entry:
        return (0.22, 0.74, 0.90)
    chosen = list(entry[rank % len(entry)]["rgb01"])
    m = max(chosen)
    if m > 0.90:
        factor = 0.88 / m
        chosen = [round(v * factor, 6) for v in chosen]
    return float(chosen[0]), float(chosen[1]), float(chosen[2])


def make_gradient_wipe(left_id: int | None = None, right_id: int | None = None, dur: int = TRANS_WIPE_TICKS) -> dict:
    tr: dict[str, Any] = {
        "name": "GradientWipe",
        "duration": dur,
        "attributes": {
            "Angle": 0.0,
            "Width": 0.2,
            "bypass": False,
            "reverse": False,
            "trivial": False,
            "useAudioPreRoll": True,
            "useVisualPreRoll": True,
        },
    }
    if left_id is not None:
        tr["leftMedia"] = left_id
    if right_id is not None:
        tr["rightMedia"] = right_id
    return tr


def make_rect_callout(
    ids: IdGen,
    svg_xml: str,
    label: str,
    start_s: float,
    end_s: float,
    rect_4k: list[int],
    rgb01: tuple[float, float, float],
    border_w: float = 11.5,
) -> dict:
    x1, y1, x2, y2 = rect_4k
    assert 0 <= x1 < x2 <= W and 0 <= y1 < y2 <= H, f"Callout fuera de 4K ({label}): {rect_4k}"
    st, en = s2t(start_s), s2t(end_s)
    dur = en - st
    assert dur >= 15 * TICKS_PER_FRAME, f"Callout muy corto ({label})"
    tx = (x1 + x2) / 2.0 - 1920.0
    ty = 1080.0 - (y1 + y2) / 2.0
    # Compensar el margen interno 10%..90% del SVG (80% util) para encajar exacto en rect_4k
    sx = (x2 - x1) / (960.0 * SVG_INNER_RATIO)
    sy = (y2 - y1) / (540.0 * SVG_INNER_RATIO)
    r, g, b = rgb01
    return {
        "id": ids.next(),
        "_type": "Callout",
        "def": {
            "kind": "TypeWinSVG",
            "shape": "",
            "style": "",
            "DrawTime": 1.0,
            "borderColorBlue": round(b, 6),
            "borderColorGreen": round(g, 6),
            "borderColorRed": round(r, 6),
            "borderWidth": border_w,
            "corner-radius": 6.0,
            "enable-ligatures": 0.0,
            "flipOnXAxis": 0.0,
            "flipOnYAxis": 0.0,
            "height": 540.0,
            "width": 960.0,
            "filename": str(SVG_PATH),
            "name": "",
            "resize-behavior": "resizeCallout",
            "xmlContent": svg_xml,
        },
        "attributes": {"ident": label, "autoRotateText": True},
        "parameters": {"translation0": round(tx, 6), "translation1": round(ty, 6), "scale0": round(sx, 6), "scale1": round(sy, 6), "geometryCrop0": 0.0, "geometryCrop1": 0.0, "geometryCrop2": 0.0, "geometryCrop3": 0.0},
        "leftEdgeMods": [{"group": "DrawPercentageFade", "duration": DRAW_FADE_TICKS, "parameters": [{"name": "DrawTime", "func": "FadeInFunc"}]}],
        "effects": [],
        "start": st,
        "duration": dur,
        "mediaStart": 0,
        "mediaDuration": dur,
        "scalar": 1,
        "metadata": {},
        "animationTracks": {},
    }


def transform_rect_for_zoom(rect_4k: list[int], zoom_state: tuple[float, float, float]) -> list[int]:
    """Proyecta un rectángulo 4K [x1,y1,x2,y2] a coordenadas de pantalla bajo (Z, tx, ty)."""
    z, tx, ty = zoom_state
    x1, y1, x2, y2 = rect_4k
    sx1 = int(round(1920.0 + tx + z * (x1 - 1920.0)))
    sx2 = int(round(1920.0 + tx + z * (x2 - 1920.0)))
    sy1 = int(round(1080.0 - ty + z * (y1 - 1080.0)))
    sy2 = int(round(1080.0 - ty + z * (y2 - 1080.0)))
    return [sx1, sy1, sx2, sy2]


def compute_safe_zoom_pan(
    target_rect_4k: list[int],
    margin_x: int = 110,
    margin_y: int = 90,
    max_zoom: float = 2.15,
) -> tuple[float, float, float]:
    """Calcula (Z, tx, ty) asegurando cero recortes del bloque objetivo y cero bordes negros."""
    bx1, by1, bx2, by2 = target_rect_4k
    bw = max(1.0, float(bx2 - bx1))
    bh = max(1.0, float(by2 - by1))
    z = min(max_zoom, (W - 2.0 * margin_x) / bw, (H - 2.0 * margin_y) / bh)
    if z < 1.08:
        return (1.0, 0.0, 0.0)

    cx = (bx1 + bx2) / 2.0
    cy = (by1 + by2) / 2.0
    safe_pad = 40.0
    for _ in range(16):
        max_tx = 1920.0 * (z - 1.0)
        max_ty = 1080.0 * (z - 1.0)
        tx = max(-max_tx, min(max_tx, (1920.0 - cx) * z))
        ty = max(-max_ty, min(max_ty, (cy - 1080.0) * z))
        sx1, sy1, sx2, sy2 = transform_rect_for_zoom([bx1, by1, bx2, by2], (z, tx, ty))
        if sx1 >= safe_pad and sy1 >= safe_pad and sx2 <= W - safe_pad and sy2 <= H - safe_pad:
            return (round(z, 6), round(tx, 6), round(ty, 6))
        z *= 0.94
        if z < 1.08:
            return (1.0, 0.0, 0.0)
    return (1.0, 0.0, 0.0)


def attach_zoom_pan_animations(
    media: dict,
    steps: list[dict[str, Any]],
    anim_s: float = 0.55,
) -> None:
    """Añade keyframes animados de Zoom & Pan (scale0/scale1/translation0/translation1 + visual track).

    Cada paso en `steps` es {"at_s": float_segundos_locales_clip, "zoom": (z, tx, ty), opcional "anim_s": float}.
    """
    clip_dur = int(media["duration"])
    if not steps:
        media["parameters"] = {}
        media["animationTracks"] = {}
        return

    visual_segs: list[dict[str, Any]] = []
    kf_map: dict[str, list[dict[str, Any]]] = {k: [] for k in ("scale0", "scale1", "translation0", "translation1")}
    prev_end = -1
    for st in sorted(steps, key=lambda x: x["at_s"]):
        t0 = max(prev_end + TICKS_PER_FRAME if prev_end >= 0 else 0, s2t(float(st["at_s"])))
        ad = max(12 * TICKS_PER_FRAME, s2t(float(st.get("anim_s", anim_s))))
        t1 = t0 + ad
        if t1 > clip_dur:
            continue
        z, tx, ty = st["zoom"]
        vals = {"scale0": round(z, 6), "scale1": round(z, 6), "translation0": round(tx, 6), "translation1": round(ty, 6)}
        for k, v in vals.items():
            kf_map[k].append({"endTime": t1, "time": t0, "value": v, "interp": "eioe", "duration": ad})
        visual_segs.append({"endTime": t1, "duration": ad, "range": [t0, ad], "interp": "eioe"})
        prev_end = t1

    if not visual_segs:
        media["parameters"] = {}
        media["animationTracks"] = {}
        return

    defaults = {"scale0": 1.0, "scale1": 1.0, "translation0": 0.0, "translation1": 0.0}
    media["parameters"] = {
        k: {"type": "double", "defaultValue": defaults[k], "keyframes": kf_map[k]}
        for k in ("translation0", "translation1", "scale0", "scale1")
    }
    media["animationTracks"] = {"visual": visual_segs}


def make_text_badge(ids: IdGen, label: str, text: str, start_s: float, end_s: float, x_4k: float = 0.0, y_4k: float = -880.0) -> dict:
    """Crea un rótulo de texto garantizando rangeEnd = len(text.encode('utf-8'))."""
    st, en = s2t(start_s), s2t(end_s)
    dur = en - st
    n_utf8 = len(text.encode("utf-8"))
    return {
        "id": ids.next(),
        "_type": "Callout",
        "def": {
            "kind": "remix",
            "shape": "text",
            "text": text,
            "width": 2200.0,
            "height": 220.0,
            "word-wrap": 1.0,
            "horizontal-alignment": "center",
            "vertical-alignment": "center",
            "textAttributes": {
                "type": "textAttributeList",
                "keyframes": [
                    {
                        "time": 0,
                        "value": [
                            {"name": "fgColor", "rangeStart": 0, "rangeEnd": n_utf8, "value": [56, 189, 248, 255], "valueType": "color"},
                            {"name": "fontSize", "rangeStart": 0, "rangeEnd": n_utf8, "value": 50.0, "valueType": "double"},
                            {"name": "fontName", "rangeStart": 0, "rangeEnd": n_utf8, "value": "Montserrat", "valueType": "string"},
                            {"name": "fontWeight", "rangeStart": 0, "rangeEnd": n_utf8, "value": 700, "valueType": "int"},
                            {"name": "strokeColor", "rangeStart": 0, "rangeEnd": n_utf8, "value": [15, 23, 42, 255], "valueType": "color"},
                            {"name": "strokeWidth", "rangeStart": 0, "rangeEnd": n_utf8, "value": 6.0, "valueType": "double"},
                        ],
                    }
                ],
            },
        },
        "attributes": {"ident": label, "autoRotateText": True},
        "parameters": {"translation0": x_4k, "translation1": y_4k, "scale0": 1.0, "scale1": 1.0},
        "effects": [],
        "start": st,
        "duration": dur,
        "mediaStart": 0,
        "mediaDuration": dur,
        "scalar": 1,
        "metadata": {},
        "animationTracks": {},
    }


def build_project(manifest_path: pathlib.Path, out_tscproj: pathlib.Path, force_reset: bool) -> None:
    if out_tscproj.exists():
        if not force_reset:
            raise SystemExit(
                f"[ABORTADO] Ya existe {out_tscproj}. Tras la entrega inicial está prohibido regenerar desde cero; "
                "usa parche JSON quirúrgico o pasa --force-reset-from-scratch (creará backup)."
            )
        ts = datetime.datetime.now().strftime("%Y%m%d_%H%M%S")
        backup = out_tscproj.with_name(f"{out_tscproj.stem}.backup_{ts}.tscproj")
        shutil.copy2(out_tscproj, backup)
        print(f"[BACKUP] {backup.name}")

    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    ep_dir = manifest_path.parent
    proj_dir = out_tscproj.parent
    proj_dir.mkdir(parents=True, exist_ok=True)

    slides_dir = ep_dir / manifest.get("slides_subdir", "slides_4k")
    colors_json = ep_dir / "curated_slide_colors.json"
    slide_colors = json.loads(colors_json.read_text(encoding="utf-8")) if colors_json.exists() else {}
    svg_xml = SVG_PATH.read_text(encoding="utf-8")

    ids = IdGen(1)
    source_bin: list[dict] = []
    meta_map: dict[str, dict] = {}

    vo_src = ep_dir / manifest["voiceover_path"]
    vo_name = vo_src.name
    shutil.copy2(vo_src, proj_dir / vo_name)
    vo_dur, vo_sr, vo_ch = probe_audio(proj_dir / vo_name)
    vo_id = ids.next()
    now_mod = datetime.datetime.now().strftime("%Y%m%dT%H%M%S")
    source_bin.append(
        {
            "id": vo_id,
            "src": vo_name,
            "rect": [0, 0, 0, 0],
            "lastMod": now_mod,
            "loudnessNormalization": True,
            "sourceTracks": [{
                "range": [0, int(math.floor(vo_dur * 10000000))],
                "type": 2,
                "editRate": 10000000,
                "trackRect": [0, 0, 0, 0],
                "sampleRate": vo_sr,
                "bitDepth": 0,
                "numChannels": vo_ch,
                "integratedLUFS": -19.5,
                "peakLevel": 0.88,
                "tag": 0,
                "metaData": f"{vo_name};",
                "parameters": {},
            }],
            "metadata": {"timeAdded": f"{now_mod}.000000"},
        }
    )
    meta_map[vo_name] = {"id": vo_id, "duration": vo_dur, "channels": vo_ch}

    bg_music_rel = manifest.get("bg_music_path")
    if bg_music_rel:
        bg_src = pathlib.Path(bg_music_rel) if pathlib.Path(bg_music_rel).is_absolute() else (ep_dir / bg_music_rel)
        shutil.copy2(bg_src, proj_dir / bg_src.name)
        bg_dur, bg_sr, bg_ch = probe_audio(proj_dir / bg_src.name)
        bg_id = ids.next()
        source_bin.append(
            {
                "id": bg_id,
                "src": bg_src.name,
                "rect": [0, 0, 0, 0],
                "lastMod": now_mod,
                "loudnessNormalization": True,
                "sourceTracks": [{
                    "range": [0, int(math.floor(bg_dur * 10000000))],
                    "type": 2,
                    "editRate": 10000000,
                    "trackRect": [0, 0, 0, 0],
                    "sampleRate": bg_sr,
                    "bitDepth": 0,
                    "numChannels": bg_ch,
                    "integratedLUFS": -19.5,
                    "peakLevel": 0.88,
                    "tag": 0,
                    "metaData": f"{bg_src.name};",
                    "parameters": {},
                }],
                "metadata": {"timeAdded": f"{now_mod}.000000"},
            }
        )
        meta_map[bg_src.name] = {"id": bg_id, "duration": bg_dur, "channels": bg_ch, "fname": bg_src.name}

    for slot in manifest["timeline_slots"]:
        fname = slot["slide"]
        if fname in meta_map:
            continue
        src_img = slides_dir / fname
        with Image.open(src_img) as im:
            assert im.size == (W, H), f"Slide no 4K: {fname} ({im.size})"
        shutil.copy2(src_img, proj_dir / fname)
        sid = ids.next()
        source_bin.append(
            {
                "id": sid,
                "src": fname,
                "rect": [0, 0, W, H],
                "lastMod": now_mod,
                "loudnessNormalization": True,
                "sourceTracks": [{
                    "range": [0, 1],
                    "type": 1,
                    "editRate": 10000000,
                    "trackRect": [0, 0, W, H],
                    "sampleRate": 0,
                    "bitDepth": 24,
                    "numChannels": 0,
                    "integratedLUFS": 100.0,
                    "peakLevel": -1.0,
                    "tag": 0,
                    "metaData": f"{fname};",
                    "parameters": {},
                }],
                "metadata": {"timeAdded": f"{now_mod}.000000"},
            }
        )
        meta_map[fname] = {"id": sid}

    intro_s = float(manifest.get("intro_s", 2.0))
    video_end_s = float(manifest["video_end_s"])
    video_end_ticks = s2t(video_end_s)

    t0_medias: list[dict] = []
    if bg_music_rel:
        bg_m = meta_map[pathlib.Path(bg_music_rel).name]
        bg_ticks = int(math.floor(bg_m["duration"] * FPS)) * TICKS_PER_FRAME
        cur_t = 0
        while cur_t < video_end_ticks:
            seg = min(bg_ticks, video_end_ticks - cur_t)
            is_last = (cur_t + seg) >= video_end_ticks
            params: dict[str, Any] = {}
            if is_last:
                fade_t = min(FADE_OUT_TICKS, max(TICKS_PER_FRAME, seg // 3))
                params = {"volume": {"type": "double", "keyframes": [{"endTime": 0, "time": 0, "value": 1.0, "duration": 0}, {"endTime": seg - fade_t, "time": seg - fade_t, "value": 1.0, "duration": 0}, {"endTime": seg, "time": seg, "value": 0.0, "duration": 0}]}}
            t0_medias.append({"id": ids.next(), "_type": "AMFile", "src": bg_m["id"], "trackNumber": 0, "attributes": {"ident": pathlib.Path(bg_m["fname"]).stem, "gain": 1.0}, "channelNumber": "0" if bg_m["channels"] == 1 else "0,1", "parameters": params, "effects": [], "start": cur_t, "duration": seg, "mediaStart": 0, "mediaDuration": seg, "scalar": 1})
            cur_t += seg

    vo_ticks = int(math.floor(vo_dur * FPS)) * TICKS_PER_FRAME
    t1_medias = [
        {
            "id": ids.next(),
            "_type": "AMFile",
            "src": vo_id,
            "trackNumber": 0,
            "attributes": {"ident": pathlib.Path(vo_name).stem, "gain": 1.0},
            "channelNumber": "0" if vo_ch == 1 else "0,1",
            "parameters": {},
            "effects": [
                {"effectName": "WinCompression", "bypassed": False, "category": "categoryAudioEffects", "parameters": {"ratio": 10.0, "threshold": -20.0, "gain": 9.0, "attack": 0.0, "release": 3500.0, "preset": 1}},
                {"effectName": "Emphasize", "bypassed": False, "category": "categoryAudioEffects", "parameters": {"emphasizeAmount": 0.98, "emphasizeRampPosition": 0, "emphasizeRampInTime": 705600000, "emphasizeRampOutTime": 705600000}},
            ],
            "start": s2t(intro_s),
            "duration": vo_ticks,
            "mediaStart": 0,
            "mediaDuration": vo_ticks,
            "scalar": 1,
        }
    ]

    t2_medias: list[dict] = []
    t2_trans: list[dict] = []
    for slot in manifest["timeline_slots"]:
        st, en = s2t(slot["start_s"]), s2t(slot["end_s"])
        t2_medias.append({"id": ids.next(), "_type": "IMFile", "src": meta_map[slot["slide"]]["id"], "trackNumber": 0, "attributes": {"ident": pathlib.Path(slot["slide"]).stem}, "parameters": {}, "effects": [], "start": st, "duration": en - st, "mediaStart": 0, "mediaDuration": 1, "scalar": 1})
    for l_m, r_m in zip(t2_medias, t2_medias[1:]):
        t2_trans.append(make_gradient_wipe(l_m["id"], r_m["id"]))

    t3_medias = [
        make_rect_callout(
            ids,
            svg_xml,
            c["label"],
            c["start_s"],
            c["end_s"],
            c["rect_4k"],
            pick_harmonic_color(slide_colors, c["slide"], c.get("color_rank", 0)),
        )
        for c in manifest.get("callouts", [])
    ]

    t4_medias: list[dict] = []
    t4_trans: list[dict] = []
    for b in manifest.get("badges", []):
        bm = make_text_badge(ids, b["label"], b["text"], b["start_s"], b["end_s"])
        t4_medias.append(bm)
        t4_trans.append(make_gradient_wipe(right_id=bm["id"], dur=EDIT_RATE))
        t4_trans.append(make_gradient_wipe(left_id=bm["id"], dur=EDIT_RATE))

    tracks = [
        {"trackIndex": 0, "medias": t0_medias, "parameters": {}},
        {"trackIndex": 1, "medias": t1_medias, "parameters": {}},
        {"trackIndex": 2, "medias": t2_medias, "transitions": t2_trans, "parameters": {}},
        {"trackIndex": 3, "medias": t3_medias, "parameters": {}},
        {"trackIndex": 4, "medias": t4_medias, "transitions": t4_trans, "parameters": {}},
    ]

    project = {
        "title": manifest.get("title", out_tscproj.stem),
        "description": "",
        "author": "Jesús Conde",
        "targetLoudness": -18.0,
        "shouldApplyLoudnessNormalization": True,
        "videoFormatFrameRate": FPS,
        "audioFormatSampleRate": 44100,
        "allowSubFrameEditing": False,
        "width": float(W),
        "height": float(H),
        "version": "10.0",
        "editRate": EDIT_RATE,
        "authoringClientName": {"name": "Camtasia", "platform": "Windows", "version": "2027.0.1"},
        "sourceBin": source_bin,
        "timeline": {
            "id": ids.next(),
            "sceneTrack": {"scenes": [{"csml": {"tracks": tracks}}]},
            "trackAttributes": [{"ident": "", "audioMuted": False, "videoHidden": False, "magnetic": False, "matte": 0, "solo": False} for _ in range(5)],
            "captionAttributes": {
                "enabled": True,
                "fontName": "Arial",
                "fontSize": 64,
                "backgroundColor": [0, 0, 0, 191],
                "foregroundColor": [255, 255, 255, 255],
                "lang": "es",
                "alignment": 0,
                "defaultFontSize": True,
                "opacity": 0.5,
                "backgroundEnabled": True,
                "backgroundOnlyAroundText": True,
            },
            "gain": 1.0,
            "parameters": {"volume": 1.0},
            "markers": [],
            "stitchable": False,
        },
        "metadata": {"Title": manifest.get("title", out_tscproj.stem), "AutoSaveFile": ""},
    }

    out_tscproj.write_text(json.dumps(project, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"[CAMTASIA BUILD OK] {out_tscproj} | Track2={len(t2_medias)} | Track3={len(t3_medias)} | Track4={len(t4_medias)}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Construir proyecto Camtasia 10.0 4K@60fps para CursoRust.")
    parser.add_argument("--manifest", required=True, help="Ruta a timeline_manifest.json.")
    parser.add_argument("--output", required=True, help="Ruta del .tscproj de salida.")
    parser.add_argument("--force-reset-from-scratch", action="store_true", help="Requerido si ya existe .tscproj.")
    args = parser.parse_args()
    build_project(pathlib.Path(args.manifest).resolve(), pathlib.Path(args.output).resolve(), args.force_reset_from_scratch)


if __name__ == "__main__":
    main()
