#!/usr/bin/env python3
"""
Subida automatizada a YouTube Data API v3 para CursoRust.
- Valida MP4 con ffprobe (video + audio) y audita metadatos (0 '<', 0 '>', videotutoriales.com).
- Copia categoryId / idioma de referencia del último episodio de la playlist del curso.
- Sube en modo unlisted/private/public con chunking reanudable (8 MB), miniatura <= 2 MB
  y asignación automática a la lista de reproducción del curso.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys
import tempfile

from PIL import Image
from google.auth.transport.requests import Request
from google.oauth2.credentials import Credentials
from googleapiclient.discovery import build
from googleapiclient.http import MediaFileUpload

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

DEFAULT_PLAYLIST_ID = "PLEtcGQaT56cjyWtocSmiJk81Fibbsj1Do"
DEFAULT_TOKEN_PATH = pathlib.Path(r"C:\Users\educa\.gemini\secrets\youtube_token.json")
PORTAL_URL = "https://videotutoriales.com/"


def parse_youtube_meta(meta_path: pathlib.Path) -> tuple[str, str, list[str]]:
    raw = meta_path.read_text(encoding="utf-8")
    if "TÍTULO:" not in raw or "DESCRIPCIÓN:" not in raw:
        raise ValueError(f"Formato inválido en {meta_path}: faltan cabeceras TÍTULO: / DESCRIPCIÓN:")
    after_title = raw.split("TÍTULO:", 1)[1]
    title_block, desc_block = after_title.split("DESCRIPCIÓN:", 1)
    title = " ".join(ln.strip() for ln in title_block.splitlines() if ln.strip())

    default_tags = [
        "Rust",
        "Rust 2024",
        "Curso de Rust",
        "Programación",
        "C++",
        "Jesús Conde",
        "videotutoriales.com",
    ]
    if "ETIQUETAS:" in desc_block:
        desc_part, tags_part = desc_block.split("ETIQUETAS:", 1)
        description = desc_part.strip()
        tags = [t.strip() for t in tags_part.replace("\n", ",").split(",") if t.strip()]
        if not tags:
            tags = default_tags
    else:
        description = desc_block.strip()
        tags = default_tags

    if len(title) > 100:
        raise ValueError(f"El título supera 100 caracteres ({len(title)}): {title}")
    for field_name, text in (("título", title), ("descripción", description)):
        lt, gt = text.count("<"), text.count(">")
        if lt > 0 or gt > 0:
            raise ValueError(f"Prohibido '<' o '>' en {field_name} para YouTube Studio (<={lt}, >={gt}).")
    if PORTAL_URL not in description:
        raise ValueError(f"Falta el enlace obligatorio al portal central {PORTAL_URL} en la descripción.")
    return title, description, tags


def probe_mp4(video_path: pathlib.Path) -> dict:
    out = subprocess.check_output(
        ["ffprobe", "-v", "error", "-print_format", "json", "-show_streams", "-show_format", str(video_path)],
        text=True,
    )
    info = json.loads(out)
    v_streams = [s for s in info.get("streams", []) if s.get("codec_type") == "video"]
    a_streams = [s for s in info.get("streams", []) if s.get("codec_type") == "audio"]
    if not v_streams or not a_streams:
        raise RuntimeError(f"El MP4 debe contener pistas de vídeo y audio: {video_path}")
    return {
        "width": int(v_streams[0].get("width", 0)),
        "height": int(v_streams[0].get("height", 0)),
        "fps": v_streams[0].get("r_frame_rate"),
        "duration_s": float(info["format"]["duration"]),
        "size_bytes": int(info["format"]["size"]),
    }


def prepare_thumbnail(thumb_path: pathlib.Path) -> tuple[pathlib.Path, bool]:
    """Asegura JPEG 16:9 <= 2 MB para thumbnails().set."""
    raw_bytes = thumb_path.stat().st_size
    with Image.open(thumb_path) as im:
        w, h = im.size
        if thumb_path.suffix.lower() in (".jpg", ".jpeg") and raw_bytes < 1_900_000 and w <= 3840:
            return thumb_path, False
        tmp = pathlib.Path(tempfile.gettempdir()) / f"yt_thumb_{thumb_path.stem}.jpg"
        out_im = im.convert("RGB")
        if w > 1920:
            out_im = out_im.resize((1920, 1080), Image.Resampling.LANCZOS)
        out_im.save(tmp, format="JPEG", quality=92)
        return tmp, True


def fetch_playlist_defaults(youtube, playlist_id: str) -> dict[str, str]:
    defaults = {"categoryId": "27", "defaultLanguage": "es", "defaultAudioLanguage": "es"}
    try:
        res = youtube.playlistItems().list(part="snippet", playlistId=playlist_id, maxResults=50).execute()
        items = res.get("items", [])
        if not items:
            return defaults
        ref_vid = items[-1]["snippet"]["resourceId"]["videoId"]
        vinfo = youtube.videos().list(part="snippet", id=ref_vid).execute().get("items", [])
        if vinfo:
            sn = vinfo[0]["snippet"]
            if sn.get("categoryId"):
                defaults["categoryId"] = sn["categoryId"]
            if sn.get("defaultLanguage"):
                defaults["defaultLanguage"] = sn["defaultLanguage"]
            if sn.get("defaultAudioLanguage"):
                defaults["defaultAudioLanguage"] = sn["defaultAudioLanguage"]
    except Exception as exc:
        print(f"[WARN] No se pudo leer categoría de referencia de playlist ({exc}); usando defaults {defaults}")
    return defaults


def main() -> None:
    parser = argparse.ArgumentParser(description="Sube un episodio MP4 de CursoRust a YouTube Data API v3.")
    parser.add_argument("--video", required=True, help="Ruta al archivo .mp4 exportado.")
    parser.add_argument("--meta", required=True, help="Ruta a metadatos_youtube_epNNN.txt.")
    parser.add_argument("--thumbnail", default=None, help="Ruta opcional a miniatura (.jpg/.png <= 2 MB tras ajuste).")
    parser.add_argument("--playlist", default=DEFAULT_PLAYLIST_ID, help="ID de lista de reproducción del curso.")
    parser.add_argument("--privacy", default="unlisted", choices=["unlisted", "private", "public"], help="Privacidad inicial.")
    parser.add_argument("--token", default=str(DEFAULT_TOKEN_PATH), help="Ruta al token OAuth de YouTube.")
    parser.add_argument("--output-json", default=None, help="Ruta donde guardar el resultado verificado de la subida.")
    args = parser.parse_args()

    video_path = pathlib.Path(args.video).resolve()
    meta_path = pathlib.Path(args.meta).resolve()
    token_path = pathlib.Path(args.token).resolve()
    if not video_path.exists():
        raise FileNotFoundError(f"No existe el vídeo: {video_path}")
    if not token_path.exists():
        raise FileNotFoundError(f"No existe token YouTube OAuth: {token_path}")

    title, description, tags = parse_youtube_meta(meta_path)
    vstats = probe_mp4(video_path)
    print(
        f"[MP4 OK] {video_path.name} | {vstats['width']}x{vstats['height']} @ {vstats['fps']} | "
        f"{vstats['duration_s']:.2f}s | {vstats['size_bytes'] / (1024*1024):.1f} MB"
    )
    print(f"[TITLE] {title} ({len(title)} chars)")

    creds = Credentials.from_authorized_user_file(str(token_path))
    if creds.expired or not creds.valid:
        creds.refresh(Request())
        token_path.write_text(creds.to_json(), encoding="utf-8")

    youtube = build("youtube", "v3", credentials=creds)
    ch_defaults = fetch_playlist_defaults(youtube, args.playlist) if args.playlist else {"categoryId": "27", "defaultLanguage": "es", "defaultAudioLanguage": "es"}

    body = {
        "snippet": {
            "title": title,
            "description": description,
            "tags": tags,
            "categoryId": ch_defaults["categoryId"],
            "defaultLanguage": ch_defaults["defaultLanguage"],
            "defaultAudioLanguage": ch_defaults["defaultAudioLanguage"],
        },
        "status": {
            "privacyStatus": args.privacy,
            "selfDeclaredMadeForKids": False,
        },
    }

    media = MediaFileUpload(str(video_path), mimetype="video/mp4", chunksize=8 * 1024 * 1024, resumable=True)
    req = youtube.videos().insert(part="snippet,status", body=body, media_body=media)
    response = None
    last_pct = -1
    while response is None:
        status, response = req.next_chunk()
        if status:
            pct = int(status.progress() * 100)
            if pct >= last_pct + 10 or pct == 100:
                print(f"[UPLOAD] {pct}%")
                last_pct = pct

    video_id = response["id"]
    print(f"[VIDEO UPLOADED] id={video_id} | https://youtu.be/{video_id}")

    thumb_uploaded = False
    if args.thumbnail:
        t_src = pathlib.Path(args.thumbnail).resolve()
        t_ready, is_tmp = prepare_thumbnail(t_src)
        try:
            youtube.thumbnails().set(videoId=video_id, media_body=MediaFileUpload(str(t_ready), mimetype="image/jpeg")).execute()
            thumb_uploaded = True
            print(f"[THUMBNAIL OK] {t_src.name} -> video_id={video_id}")
        finally:
            if is_tmp and t_ready.exists():
                t_ready.unlink(missing_ok=True)

    playlist_item_id = None
    if args.playlist:
        pl_res = youtube.playlistItems().insert(
            part="snippet",
            body={
                "snippet": {
                    "playlistId": args.playlist,
                    "resourceId": {"kind": "youtube#video", "videoId": video_id},
                }
            },
        ).execute()
        playlist_item_id = pl_res.get("id")
        print(f"[PLAYLIST OK] added to {args.playlist} (item_id={playlist_item_id})")

    verify_res = youtube.videos().list(part="snippet,status", id=video_id).execute()
    v_item = verify_res["items"][0]
    result = {
        "video_id": video_id,
        "watch_url": f"https://youtu.be/{video_id}",
        "studio_url": f"https://studio.youtube.com/video/{video_id}/edit",
        "title": v_item["snippet"]["title"],
        "privacyStatus": v_item["status"]["privacyStatus"],
        "categoryId": v_item["snippet"].get("categoryId"),
        "thumbnail_uploaded": thumb_uploaded,
        "playlist_id": args.playlist,
        "playlist_item_id": playlist_item_id,
        "mp4_stats": vstats,
    }
    print(json.dumps(result, ensure_ascii=False, indent=2))
    if args.output_json:
        out_p = pathlib.Path(args.output_json).resolve()
        out_p.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
