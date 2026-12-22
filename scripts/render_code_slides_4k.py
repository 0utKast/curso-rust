#!/usr/bin/env python3
"""
Generador determinista 4K (3840x2160) de placas de código Rust y salida de terminal Cargo.
Usa Pygments (resaltado sintáctico exacto) + Playwright (Chrome/Edge local a 1920x1080 @2x = 3840x2160).
Cero alucinaciones tipográficas: renderiza directamente los .rs compilados y salidas reales de Cargo.
"""

from __future__ import annotations

import argparse
import html
import json
import pathlib
import sys
from typing import Iterable

from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexers import RustLexer
from playwright.sync_api import sync_playwright

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")


def parse_line_ranges(spec: str | None) -> set[int]:
    lines: set[int] = set()
    if not spec:
        return lines
    for part in spec.split(","):
        part = part.strip()
        if not part:
            continue
        if "-" in part:
            a, b = part.split("-", 1)
            lines.update(range(int(a), int(b) + 1))
        else:
            lines.add(int(part))
    return lines


def colorize_cargo_output(raw: str) -> str:
    """Colorea líneas clave de terminal Cargo/rustc en HTML limpio por fila medible."""
    out_lines: list[str] = []
    for idx, line in enumerate(raw.splitlines()):
        indent_len = len(line) - len(line.lstrip(" "))
        indent_html = html.escape(line[:indent_len])
        body = line[indent_len:]
        esc = html.escape(body)
        stripped = line.lstrip()
        if not body:
            inner = '<span class="term-text">&nbsp;</span>'
        elif stripped.startswith("Compiling ") or stripped.startswith("Finished ") or stripped.startswith("Running "):
            inner = f'<span class="term-text term-green">{esc}</span>'
        elif stripped.startswith("test ") and stripped.endswith("... ok"):
            prefix = html.escape(body[:-2])
            inner = f'<span class="term-text">{prefix}<span class="term-green">ok</span></span>'
        elif stripped.startswith("test ") and "FAILED" in stripped:
            inner = f'<span class="term-text term-red">{esc}</span>'
        elif stripped.startswith("test result: ok"):
            inner = f'<span class="term-text term-green">{esc}</span>'
        elif stripped.startswith("error") or stripped.startswith("FAILED"):
            inner = f'<span class="term-text term-red">{esc}</span>'
        elif stripped.startswith("warning"):
            inner = f'<span class="term-text term-amber">{esc}</span>'
        elif stripped.startswith("PS ") or stripped.startswith("$ "):
            inner = f'<span class="term-text term-cyan">{esc}</span>'
        else:
            inner = f'<span class="term-text">{esc}</span>'
        out_lines.append(
            f'<div class="term-row" data-tidx="{idx}">'
            f'<span class="term-indent">{indent_html}</span>{inner}'
            f"</div>"
        )
    return "".join(out_lines)


def build_html_document(
    code_text: str,
    title: str,
    subtitle: str,
    file_label: str,
    start_line: int,
    end_line: int | None,
    highlight_lines: set[int],
    terminal_text: str | None,
    font_size_px: int,
    term_height_px: int = 255,
    term_font_size_px: int = 15,
    custom_line_labels: list[str] | None = None,
) -> str:
    all_lines = code_text.splitlines()
    end_idx = len(all_lines) if end_line is None else min(len(all_lines), end_line)
    slice_lines = all_lines[max(0, start_line - 1) : end_idx]

    lexer = RustLexer(stripnl=False)
    formatter = HtmlFormatter(nowrap=True, style="monokai")
    pygments_css = formatter.get_style_defs(".code-line")

    rendered_rows: list[str] = []
    for offset, raw_line in enumerate(slice_lines):
        lineno = start_line + offset
        display_ln = (
            custom_line_labels[offset]
            if custom_line_labels is not None and offset < len(custom_line_labels)
            else str(lineno)
        )
        indent_len = len(raw_line) - len(raw_line.lstrip(" "))
        indent_html = html.escape(raw_line[:indent_len])
        body_part = raw_line[indent_len:]
        line_html = highlight(body_part if body_part else " ", lexer, formatter).rstrip("\n")
        hl_cls = " hl" if lineno in highlight_lines else ""
        rendered_rows.append(
            f'<div class="code-row{hl_cls}" data-line="{lineno}">'
            f'<span class="ln">{html.escape(display_ln):>4}</span>'
            f'<span class="code-line"><span class="indent">{indent_html}</span>'
            f'<span class="code-text">{line_html}</span></span>'
            f"</div>"
        )

    terminal_section = ""
    if terminal_text:
        term_html = colorize_cargo_output(terminal_text.strip())
        terminal_section = f"""
        <section class="terminal-panel">
          <div class="term-header">
            <span class="term-tab active">TERMINAL · CARGO</span>
            <span class="term-badge">Verificado en compilación</span>
          </div>
          <div class="term-body">{term_html}</div>
        </section>
        """

    return f"""<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8" />
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1920px;
    height: 1080px;
    overflow: hidden;
    background: #0F172A;
    color: #F8FAFC;
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
  }}
  .canvas {{
    width: 1920px;
    height: 1080px;
    padding: 28px 36px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    background:
      radial-gradient(circle at 90% 10%, rgba(247, 76, 0, 0.14), transparent 38%),
      radial-gradient(circle at 12% 88%, rgba(56, 189, 248, 0.10), transparent 42%),
      linear-gradient(180deg, #0F172A 0%, #111827 100%);
  }}
  .topbar {{
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding-bottom: 10px;
    border-bottom: 1px solid rgba(148, 163, 184, 0.18);
  }}
  .title-wrap {{ display: flex; flex-direction: column; gap: 4px; }}
  .title {{
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: #F8FAFC;
  }}
  .subtitle {{
    font-size: 16px;
    color: #38BDF8;
    font-weight: 500;
  }}
  .pill {{
    background: rgba(247, 76, 0, 0.16);
    border: 1px solid rgba(247, 76, 0, 0.55);
    color: #FDBA74;
    font-size: 14px;
    font-weight: 600;
    padding: 6px 14px;
    border-radius: 999px;
    font-family: "Cascadia Code", "Consolas", monospace;
  }}
  .editor-panel {{
    flex: 1;
    min-height: 0;
    background: #1E1E1E;
    border: 1px solid rgba(148, 163, 184, 0.22);
    border-radius: 12px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    box-shadow: 0 20px 45px rgba(0, 0, 0, 0.45);
  }}
  .editor-header {{
    height: 38px;
    background: #252526;
    border-bottom: 1px solid #333333;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 16px;
  }}
  .dots {{ display: flex; gap: 8px; align-items: center; }}
  .dot {{ width: 11px; height: 11px; border-radius: 50%; }}
  .dot.r {{ background: #FF5F56; }}
  .dot.y {{ background: #FFBD2E; }}
  .dot.g {{ background: #27C93F; }}
  .tab-name {{
    margin-left: 14px;
    font-family: "Cascadia Code", "Consolas", monospace;
    font-size: 14px;
    color: #E2E8F0;
  }}
  .rust-tag {{
    font-size: 12px;
    color: #F74C00;
    font-weight: 700;
    letter-spacing: 0.06em;
  }}
  .code-body {{
    flex: 1;
    padding: 14px 0;
    overflow: hidden;
    font-family: "Cascadia Code", "Consolas", monospace;
    font-variant-ligatures: none;
    font-size: {font_size_px}px;
    line-height: 1.42;
    color: #D4D4D4;
  }}
  .code-row {{
    display: flex;
    padding: 0 18px 0 0;
    white-space: pre;
  }}
  .code-row.hl {{
    background: rgba(56, 189, 248, 0.14);
    border-left: 4px solid #38BDF8;
  }}
  .code-row:not(.hl) {{
    border-left: 4px solid transparent;
  }}
  .ln {{
    width: 68px;
    padding-right: 16px;
    text-align: right;
    color: #6E7681;
    user-select: none;
    flex-shrink: 0;
  }}
  .code-row.hl .ln {{
    color: #7DD3FC;
    font-weight: 700;
  }}
  .terminal-panel {{
    height: {term_height_px}px;
    background: #14181F;
    border: 1px solid rgba(56, 189, 248, 0.25);
    border-radius: 12px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    flex-shrink: 0;
  }}
  .term-header {{
    height: 34px;
    background: #1C212B;
    border-bottom: 1px solid #2A3241;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 16px;
  }}
  .term-tab {{
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: #E2E8F0;
    border-bottom: 2px solid #F74C00;
    padding: 6px 2px;
  }}
  .term-badge {{
    font-size: 12px;
    color: #4ADE80;
    font-weight: 600;
  }}
  .term-body {{
    flex: 1;
    padding: 10px 18px;
    font-family: "Cascadia Code", "Consolas", monospace;
    font-variant-ligatures: none;
    font-size: {term_font_size_px}px;
    line-height: 1.35;
    color: #CBD5E1;
    overflow: hidden;
    white-space: pre-wrap;
  }}
  .term-row {{
    white-space: pre-wrap;
  }}
  .term-green {{ color: #4ADE80; font-weight: 600; }}
  .term-red {{ color: #F87171; font-weight: 600; }}
  .term-amber {{ color: #FBBF24; font-weight: 600; }}
  .term-cyan {{ color: #38BDF8; font-weight: 600; }}

  /* VS Code Dark+ refinements over monokai tokens */
  {pygments_css}
  .code-line, .code-line span {{ background: transparent !important; }}
  .code-line .k, .code-line .kd, .code-line .kn {{ color: #569CD6; font-weight: 600; }}
  .code-line .kt {{ color: #4EC9B0; }}
  .code-line .nf {{ color: #DCDCAA; }}
  .code-line .nc {{ color: #4EC9B0; }}
  .code-line .nb {{ color: #4EC9B0; }}
  .code-line .s, .code-line .s1, .code-line .s2, .code-line .sa {{ color: #CE9178; }}
  .code-line .c, .code-line .c1, .code-line .cm, .code-line .sd {{ color: #6A9955; font-style: italic; }}
  .code-line .mi, .code-line .mf, .code-line .mh {{ color: #B5CEA8; }}
  .code-line .o, .code-line .p {{ color: #D4D4D4; }}
  .code-line .nd {{ color: #C586C0; }}
  .code-line .fm {{ color: #DCDCAA; }}
  .code-line .n {{ color: #9CDCFE; }}
</style>
</head>
<body>
  <div class="canvas">
    <header class="topbar">
      <div class="title-wrap">
        <div class="title">{html.escape(title)}</div>
        <div class="subtitle">{html.escape(subtitle)}</div>
      </div>
      <div class="pill">{html.escape(file_label)}</div>
    </header>

    <section class="editor-panel">
      <div class="editor-header">
        <div class="dots">
          <span class="dot r"></span><span class="dot y"></span><span class="dot g"></span>
          <span class="tab-name">{html.escape(file_label)}</span>
        </div>
        <span class="rust-tag">RUST 2024 · VS CODE DARK+</span>
      </div>
      <div class="code-body">
        {"".join(rendered_rows)}
      </div>
    </section>
    {terminal_section}
  </div>
</body>
</html>
"""


_EXTRACT_LAYOUT_JS = """
() => {
  const scale = 2.0;
  const r2a = (el) => {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return [
      Math.round(r.left * scale),
      Math.round(r.top * scale),
      Math.round(r.right * scale),
      Math.round(r.bottom * scale)
    ];
  };
  const lines = {};
  document.querySelectorAll('.code-row').forEach(row => {
    const ln = row.getAttribute('data-line');
    const txt = row.querySelector('.code-text');
    const lnSpan = row.querySelector('.ln');
    const tr = txt ? txt.getBoundingClientRect() : row.getBoundingClientRect();
    const rowR = row.getBoundingClientRect();
    const lnR = lnSpan ? lnSpan.getBoundingClientRect() : rowR;
    lines[ln] = {
      text_4k: [
        Math.round(tr.left * scale),
        Math.round(rowR.top * scale),
        Math.round(tr.right * scale),
        Math.round(rowR.bottom * scale)
      ],
      row_4k: [
        Math.round(lnR.left * scale),
        Math.round(rowR.top * scale),
        Math.round(Math.max(tr.right, lnR.right) * scale),
        Math.round(rowR.bottom * scale)
      ]
    };
  });
  const termLines = [];
  document.querySelectorAll('.term-row').forEach(row => {
    const idx = parseInt(row.getAttribute('data-tidx'), 10);
    const txt = row.querySelector('.term-text');
    const tr = txt ? txt.getBoundingClientRect() : row.getBoundingClientRect();
    const rowR = row.getBoundingClientRect();
    termLines.push({
      index: idx,
      text: row.textContent || "",
      rect_4k: [
        Math.round(tr.left * scale),
        Math.round(rowR.top * scale),
        Math.round(tr.right * scale),
        Math.round(rowR.bottom * scale)
      ],
      row_4k: [
        Math.round(rowR.left * scale),
        Math.round(rowR.top * scale),
        Math.round(tr.right * scale),
        Math.round(rowR.bottom * scale)
      ]
    });
  });
  const ed = document.querySelector('.editor-panel');
  const cb = document.querySelector('.code-body');
  const tp = document.querySelector('.terminal-panel');
  const tb = document.querySelector('.term-body');
  return {
    width_4k: 3840,
    height_4k: 2160,
    editor_panel: r2a(ed),
    code_body: r2a(cb),
    code_overflow_px: cb ? Math.round((cb.scrollHeight - cb.clientHeight) * scale) : 0,
    terminal_panel: r2a(tp),
    term_body: r2a(tb),
    term_overflow_px: tb ? Math.round((tb.scrollHeight - tb.clientHeight) * scale) : 0,
    lines: lines,
    terminal_lines: termLines
  };
}
"""


def render_png_4k(html_content: str, out_png: pathlib.Path, layout_json_path: pathlib.Path | None = None) -> dict:
    out_png.parent.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as p:
        browser = None
        for ch in ("chrome", "msedge"):
            try:
                browser = p.chromium.launch(channel=ch, headless=True)
                break
            except Exception:
                continue
        if browser is None:
            browser = p.chromium.launch(headless=True)
        page = browser.new_page(viewport={"width": 1920, "height": 1080}, device_scale_factor=2)
        page.set_content(html_content, wait_until="load")
        layout = page.evaluate(_EXTRACT_LAYOUT_JS)
        page.screenshot(path=str(out_png), type="png")
        browser.close()
    if layout_json_path is None:
        layout_json_path = out_png.with_name(f"{out_png.stem}_layout.json")
    layout_json_path.write_text(json.dumps(layout, ensure_ascii=False, indent=2), encoding="utf-8")
    return layout


def main() -> None:
    parser = argparse.ArgumentParser(description="Renderiza código Rust y terminal Cargo en 4K (3840x2160).")
    parser.add_argument("--source", required=True, help="Archivo .rs fuente a renderizar.")
    parser.add_argument("--output", required=True, help="Ruta de salida .png (3840x2160).")
    parser.add_argument("--title", required=True, help="Título principal de la lámina.")
    parser.add_argument("--subtitle", default="Curso de Rust · De C/C++ a Producción", help="Subtítulo.")
    parser.add_argument("--file-label", default=None, help="Etiqueta de pestaña (por defecto nombre del archivo).")
    parser.add_argument("--start-line", type=int, default=1, help="Primera línea a mostrar (1-based).")
    parser.add_argument("--end-line", type=int, default=None, help="Última línea a mostrar (inclusive).")
    parser.add_argument("--highlight", default=None, help="Rangos de líneas a resaltar, ej. 5-12,18.")
    parser.add_argument("--terminal-file", default=None, help="Archivo de texto con salida real de cargo run/test.")
    parser.add_argument("--font-size", type=int, default=18, help="Tamaño de fuente en CSS px (escalado 2x a 4K).")
    parser.add_argument("--terminal-height", type=int, default=255, help="Altura del panel de terminal en CSS px.")
    parser.add_argument("--terminal-font-size", type=int, default=15, help="Tamaño de fuente de terminal en CSS px.")
    args = parser.parse_args()

    src_path = pathlib.Path(args.source).resolve()
    if not src_path.exists():
        raise FileNotFoundError(f"No existe el archivo fuente: {src_path}")

    code_text = src_path.read_text(encoding="utf-8")
    term_text = None
    if args.terminal_file:
        tf = pathlib.Path(args.terminal_file).resolve()
        if not tf.exists():
            raise FileNotFoundError(f"No existe archivo de terminal: {tf}")
        term_text = tf.read_text(encoding="utf-8", errors="replace")

    file_label = args.file_label or src_path.name
    hl_lines = parse_line_ranges(args.highlight)

    doc = build_html_document(
        code_text=code_text,
        title=args.title,
        subtitle=args.subtitle,
        file_label=file_label,
        start_line=args.start_line,
        end_line=args.end_line,
        highlight_lines=hl_lines,
        terminal_text=term_text,
        font_size_px=args.font_size,
        term_height_px=args.terminal_height,
        term_font_size_px=args.terminal_font_size,
    )
    out_path = pathlib.Path(args.output).resolve()
    layout = render_png_4k(doc, out_path)
    print(
        f"[4K CODE SLIDE OK] {out_path} | code_overflow={layout['code_overflow_px']}px "
        f"| term_overflow={layout['term_overflow_px']}px"
    )


if __name__ == "__main__":
    main()
