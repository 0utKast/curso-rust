#!/usr/bin/env python3
"""
Normaliza diapositivas de un episodio a 3840x2160 RGB PNG, genera hojas de contacto 2x2
para QA visual obligatorio y muestrea los colores nativos armónicos de cada lámina (PIL).
"""

from __future__ import annotations

import argparse
import colorsys
import json
import math
import pathlib
import sys
from collections import Counter

from PIL import Image, ImageDraw, ImageFont

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

W, H = 3840, 2160


def normalize_slides(raw_dir: pathlib.Path, out_dir: pathlib.Path, force: bool = False) -> list[pathlib.Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    candidates = sorted(
        [p for p in raw_dir.iterdir() if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg", ".webp")]
    )
    if not candidates:
        raise FileNotFoundError(f"No se encontraron imágenes en {raw_dir}")

    normalized: list[pathlib.Path] = []
    for src in candidates:
        dst = out_dir / f"{src.stem}.png"
        if not force and dst.exists() and dst.stat().st_size > 50_000:
            with Image.open(dst) as im:
                if im.size == (W, H):
                    normalized.append(dst)
                    continue
        with Image.open(src) as raw:
            im = raw.convert("RGB")
            if im.size != (W, H):
                im = im.resize((W, H), Image.Resampling.LANCZOS)
            im.save(dst, format="PNG", compress_level=1)
        normalized.append(dst)
        print(f"[NORMALIZED 4K] {dst.name}")
    return normalized


def build_qa_sheets(slides: list[pathlib.Path], qa_dir: pathlib.Path) -> list[pathlib.Path]:
    qa_dir.mkdir(parents=True, exist_ok=True)
    cw, ch = 1920, 1080
    try:
        font = ImageFont.truetype("C:/Windows/Fonts/consolab.ttf", 34)
    except OSError:
        font = ImageFont.load_default()

    sheets: list[pathlib.Path] = []
    per_sheet = 4
    total = math.ceil(len(slides) / per_sheet)
    for idx in range(total):
        batch = slides[idx * per_sheet : (idx + 1) * per_sheet]
        canvas = Image.new("RGB", (cw * 2, ch * 2), (10, 14, 22))
        for pos, slide_path in enumerate(batch):
            with Image.open(slide_path) as im:
                tile = im.convert("RGB").resize((cw, ch), Image.Resampling.LANCZOS)
            dr = ImageDraw.Draw(tile)
            dr.rectangle([0, 0, 920, 48], fill=(0, 0, 0))
            dr.text((14, 8), slide_path.name[:48], fill=(56, 189, 248), font=font)
            canvas.paste(tile, ((pos % 2) * cw, (pos // 2) * ch))
        out_sheet = qa_dir / f"qa_sheet_{idx + 1:02d}.jpg"
        canvas.save(out_sheet, quality=88)
        sheets.append(out_sheet)
        print(f"[QA 2x2] {out_sheet.name} ({len(batch)} láminas)")
    return sheets


def sample_harmonic_colors(slides: list[pathlib.Path], out_json: pathlib.Path) -> dict:
    """Muestrea los acentos cromáticos reales de cada diapositiva (evitando fondos oscuros o blancos puros)."""
    result: dict[str, dict] = {}
    for sp in slides:
        with Image.open(sp) as im:
            small = im.convert("RGB").resize((320, 180), Image.Resampling.BILINEAR)
            pixels = list(small.get_flattened_data() if hasattr(small, "get_flattened_data") else small.getdata())

        quantized: Counter[tuple[int, int, int]] = Counter()
        for r, g, b in pixels:
            h, s, v = colorsys.rgb_to_hsv(r / 255.0, g / 255.0, b / 255.0)
            # Filtrar fondos oscuros, blancos lavados y grises sin saturación para asegurar acentos legibles
            if v < 0.50 or s < 0.35:
                continue
            qr = min(230, max(20, (r // 16) * 16 + 8))
            qg = min(230, max(20, (g // 16) * 16 + 8))
            qb = min(230, max(20, (b // 16) * 16 + 8))
            quantized[(qr, qg, qb)] += 1

        top = quantized.most_common(6)
        palette = []
        for (r, g, b), cnt in top:
            # Limitar brillo máximo <= 0.90 para evitar colores chillones
            rgb01 = [round(min(0.90, r / 255.0), 6), round(min(0.90, g / 255.0), 6), round(min(0.90, b / 255.0), 6)]
            palette.append({"rgb255": [r, g, b], "rgb01": rgb01, "count": cnt})

        if not palette:
            palette = [{"rgb255": [56, 189, 248], "rgb01": [0.219608, 0.741176, 0.90], "count": 1}]

        result[sp.name] = {"colors": palette}

    out_json.write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"[COLORS JSON] {out_json} ({len(result)} diapositivas muestreadas)")
    return result


def main() -> None:
    parser = argparse.ArgumentParser(description="Normaliza slides 4K, crea hojas QA 2x2 y muestrea colores PIL.")
    parser.add_argument("--episode-dir", required=True, help="Carpeta del episodio (ej. episodios/ep049_...).")
    parser.add_argument("--raw-subdir", default="slides_raw", help="Subcarpeta con imágenes originales.")
    parser.add_argument("--out-subdir", default="slides_4k", help="Subcarpeta de salida normalizada 4K.")
    parser.add_argument("--qa-subdir", default="qa_sheets", help="Subcarpeta de hojas de contacto 2x2.")
    parser.add_argument("--force", action="store_true", help="Reprocesar todas las láminas.")
    args = parser.parse_args()

    ep_dir = pathlib.Path(args.episode_dir).resolve()
    slides = normalize_slides(ep_dir / args.raw_subdir, ep_dir / args.out_subdir, force=args.force)
    build_qa_sheets(slides, ep_dir / args.qa_subdir)
    sample_harmonic_colors(slides, ep_dir / "curated_slide_colors.json")


if __name__ == "__main__":
    main()
