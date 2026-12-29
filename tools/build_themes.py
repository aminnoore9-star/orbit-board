#!/usr/bin/env python3
"""Orbit Board theme pipeline.

`tools/themes.json` is the single source of truth for every shipped palette.
This script:

  1. validates the palette table (unique ids, known families, WCAG contrast gates),
  2. derives the full design-token set (borders, elevation, glow, shadows, ...),
  3. regenerates `src/theme/palettes.rs` (Rust) and `docs/themes.html` (preview).

The derivation below is mirrored 1:1 by `src/theme/tokens.rs`, so the preview you
open in a browser is guaranteed to be the exact color set the desktop app renders.

Usage:
    python3 tools/build_themes.py           # regenerate
    python3 tools/build_themes.py --check   # verify generated files are current
"""

from __future__ import annotations

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "tools" / "themes.json"
RUST_OUT = ROOT / "src" / "theme" / "palettes.rs"
HTML_OUT = ROOT / "docs" / "themes.html"

# (json id, Rust enum name, picker label, icon, blurb)
FAMILIES = [
    ("orbit", "Orbit", "Orbit Originals", "🪐", "Hand-tuned palettes that ship with Orbit Board."),
    ("pastel", "Pastel", "Pastel & Material You", "🌸", "Soft PixelBoard / Gboard Pro inspired pastels."),
    ("catppuccin", "Catppuccin", "Catppuccin", "🐱", "Soothing pastel community palette, all four flavours."),
    ("tokyonight", "TokyoNight", "Tokyo Night", "🗼", "Neon-lit navy by folke."),
    ("rosepine", "RosePine", "Rosé Pine", "🌹", "All natural pine, faux fur and a bit of soho vibes."),
    ("kanagawa", "Kanagawa", "Kanagawa", "🌊", "Ink-wash palette inspired by Hokusai's prints."),
    ("nord", "Nord", "Nord", "❄", "Arctic, north-bluish color palette."),
    ("github", "GitHub", "GitHub Primer", "🐙", "GitHub's own Primer design tokens."),
    ("dracula", "Dracula", "Dracula", "🧛", "The classic dark theme, plus its light Alucard sibling."),
    ("gruvbox", "Gruvbox", "Gruvbox", "🟫", "Retro groove, warm and earthy."),
    ("everforest", "Everforest", "Everforest", "🌲", "Comfortable green-tinted scheme."),
    ("ayu", "Ayu", "Ayu", "🖋", "Simple, bright and elegant."),
    ("onedark", "OneDark", "One Dark", "🕶", "Atom's iconic One Dark / One Light."),
    ("nightfox", "Nightfox", "Nightfox", "🦊", "Fox family: Nightfox, Nordfox, Dayfox."),
    ("solarized", "Solarized", "Solarized", "☀", "Ethan Schoonover's precision-engineered palette."),
    ("modern", "Modern", "Modern SaaS", "⚡", "Palenight, Synthwave, Vesper, Poimandres, Horizon, Geist, Linear, Radix."),
]
FAMILY_IDS = [f[0] for f in FAMILIES]
FAMILY_RUST = {f[0]: f[1] for f in FAMILIES}
FAMILY_LABEL = {f[0]: f[2] for f in FAMILIES}
FAMILY_ICON = {f[0]: f[3] for f in FAMILIES}


# --------------------------------------------------------------------------- #
# Color math (mirrored by src/theme/tokens.rs)
# --------------------------------------------------------------------------- #
def hex_to_rgb(value: str) -> tuple[int, int, int]:
    value = value.lstrip("#")
    if len(value) != 6:
        raise ValueError(f"expected 6-digit hex, got {value!r}")
    return (int(value[0:2], 16), int(value[2:4], 16), int(value[4:6], 16))


def rgba(value: str, alpha: int = 255) -> tuple[int, int, int, int]:
    r, g, b = hex_to_rgb(value)
    return (r, g, b, alpha)


def mix(a: tuple[int, int, int], b: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))  # type: ignore[return-value]


BLACK = (0, 0, 0)
WHITE = (255, 255, 255)


def luminance(c: tuple[int, int, int]) -> float:
    def channel(v: int) -> float:
        s = v / 255.0
        return s / 12.92 if s <= 0.03928 else ((s + 0.055) / 1.055) ** 2.4

    r, g, b = (channel(v) for v in c[:3])
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b) -> float:
    la, lb = luminance(a), luminance(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def flatten(fg, over) -> tuple[int, int, int]:
    """Alpha-composite `fg` over the opaque color `over`."""
    a = fg[3] / 255.0
    return tuple(int(round(fg[i] * a + over[i] * (1.0 - a))) for i in range(3))  # type: ignore[return-value]


# --------------------------------------------------------------------------- #
# Token derivation
# --------------------------------------------------------------------------- #
def derive(t: dict) -> dict:
    dark = t["dark"]
    bg = rgba(t["bg"], t.get("bg_alpha", 255))
    surface = rgba(t["surface"], t.get("surface_alpha", 255))
    key = rgba(t["key"], t.get("key_alpha", 255))
    hover = rgba(t["hover"], t.get("hover_alpha", 255))
    accent = rgba(t["accent"])
    text = rgba(t["text"])
    muted = rgba(t["muted"])

    tokens = {
        "is_dark": dark,
        "panel_bg": bg,
        "surface_bg": surface,
        "key_bg": key,
        "key_hover": hover,
        "key_active": accent,
        "action_key_bg": surface,
        "key_text": text,
        "muted_text": muted,
        "accent": accent,
        "accent_soft": (accent[0], accent[1], accent[2], 48 if dark else 42),
        "border": (text[0], text[1], text[2], 34 if dark else 40),
        "key_rounding": float(t["rounding"]),
        "bubble_color": (accent[0], accent[1], accent[2], 110 if dark else 95),
        "divider": (*mix(bg[:3], text[:3], 0.22), 255),
        "elevation": (
            (*mix(key[:3], text[:3], 0.06), key[3])
            if dark
            else (*mix(key[:3], WHITE, 0.50), 255)
        ),
        "top_bar_tint": (*mix(bg[:3], accent[:3], 0.12), bg[3]),
        "glow": (accent[0], accent[1], accent[2], 60),
        "focus_ring": (accent[0], accent[1], accent[2], 150),
        "shadow": (0, 0, 0, 110 if dark else 38),
        "success": rgba("3fb950") if dark else rgba("1a7f37"),
        "danger": rgba("f85149") if dark else rgba("cf222e"),
    }
    return tokens


def validate(themes: list[dict], gates: dict) -> list[str]:
    problems: list[str] = []
    seen: set[str] = set()
    for t in themes:
        if t["id"] in seen:
            problems.append(f"duplicate id: {t['id']}")
        seen.add(t["id"])
        if t["family"] not in FAMILY_IDS:
            problems.append(f"{t['id']}: unknown family {t['family']!r}")

        tok = derive(t)
        # Translucent surfaces are composited over their parent layer first.
        panel = tok["panel_bg"][:3] if tok["panel_bg"][3] == 255 else flatten(tok["panel_bg"], (12, 14, 18))
        key_bg = tok["key_bg"][:3] if tok["key_bg"][3] == 255 else flatten(tok["key_bg"], panel)
        surface = tok["surface_bg"][:3] if tok["surface_bg"][3] == 255 else flatten(tok["surface_bg"], panel)

        checks = [
            ("key_text on key_bg", contrast(tok["key_text"][:3], key_bg), gates["key_text_on_key_bg"]),
            ("key_text on surface", contrast(tok["key_text"][:3], surface), gates["key_text_on_key_bg"]),
            ("muted on panel", contrast(flatten(tok["muted_text"], panel), panel), gates["muted_text_on_panel"]),
            ("accent on panel", contrast(tok["accent"][:3], panel), gates["accent_on_panel"]),
        ]
        for label, ratio, minimum in checks:
            if ratio < minimum:
                problems.append(f"{t['id']}: {label} = {ratio:.2f} (needs >= {minimum})")
    return problems


# --------------------------------------------------------------------------- #
# Rust emitter
# --------------------------------------------------------------------------- #
RUST_COLOR = "Rgba"


def rust_color(c: tuple[int, int, int, int]) -> str:
    if c[3] == 255:
        return f"h(0x{c[0]:02x}{c[1]:02x}{c[2]:02x})"
    return f"({c[0]}, {c[1]}, {c[2]}, {c[3]})"


def emit_rust(themes: list[dict], families: list[tuple]) -> str:
    out: list[str] = []
    out.append("// @generated by tools/build_themes.py from tools/themes.json — do not edit by hand.")
    out.append("//! Palette table. One `Spec` per theme, everything else is derived in `tokens.rs`.")
    out.append("")
    out.append("use super::tokens::{h, Spec};")
    out.append("use super::{ThemeFamily, ThemeKind};")
    out.append("")
    out.append("/// Base colors + attribution for every theme (shown in the theme picker).")
    out.append("pub(crate) fn spec(theme: ThemeKind) -> Spec {")
    out.append("    match theme {")
    for t in themes:
        dark = "true" if t["dark"] else "false"
        inline = " ".join(
            [
                f"label: {rust_str(t['label'])},",
                f"family: ThemeFamily::{FAMILY_RUST[t['family']]},",
                f"source: {rust_str(t['source'])},",
                f"dark: {dark},",
                f"bg: {rust_color(rgba(t['bg'], t.get('bg_alpha', 255)))},",
                f"surface: {rust_color(rgba(t['surface'], t.get('surface_alpha', 255)))},",
                f"key: {rust_color(rgba(t['key'], t.get('key_alpha', 255)))},",
                f"hover: {rust_color(rgba(t['hover'], t.get('hover_alpha', 255)))},",
                f"accent: {rust_color(rgba(t['accent']))},",
                f"text: {rust_color(rgba(t['text']))},",
                f"muted: {rust_color(rgba(t['muted']))},",
                f"rounding: {float(t['rounding']):.1f},",
            ]
        )
        out.append(f"        ThemeKind::{t['id']} => Spec {{ {inline} }},")
    out.append("    }")
    out.append("}")
    out.append("")
    out.append("/// All sixteen families, in picker order.")
    out.append("pub(crate) const FAMILIES: &[ThemeFamily] = &[")
    for fam in families:
        out.append(f"    ThemeFamily::{FAMILY_RUST[fam[0]]},")
    out.append("];")
    out.append("")
    return "\n".join(out) + "\n"


def rust_str(value: str) -> str:
    """Emit a Rust string literal.

    `json.dumps` is *not* usable here: JSON escapes non-ASCII characters as
    backslash-u sequences, and Rust rejects those inside string literals (it only
    understands the brace form). So keep the raw UTF-8 bytes instead.
    """
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def camel(s: str) -> str:
    return s[:1].upper() + s[1:]


# --------------------------------------------------------------------------- #
# HTML preview emitter
# --------------------------------------------------------------------------- #
def css_color(c: tuple[int, int, int, int]) -> str:
    if c[3] == 255:
        return f"#{c[0]:02x}{c[1]:02x}{c[2]:02x}"
    return f"rgba({c[0]},{c[1]},{c[2]},{c[3] / 255:.3f})"


def emit_html(themes: list[dict], families: list[tuple]) -> str:
    rows = [["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"], ["A", "S", "D", "F", "G", "H", "J", "K", "L"], ["⇧", "Z", "X", "C", "V", "B", "N", "M", "⌫"]]
    cards = []
    for t in themes:
        tok = derive(t)
        fam = t["family"]
        keys = []
        for r, row in enumerate(rows):
            widths = ["1fr"] * len(row)
            key_html = []
            for i, label in enumerate(row):
                extra = ""
                if r == 2 and i in (0, len(row) - 1):
                    extra = " key-mod"
                key_html.append(f'<span class="key{extra}">{label}</span>')
            keys.append('<div class="krow">' + "".join(key_html) + "</div>")
        space_row = (
            '<div class="krow"><span class="key key-mod">Aa</span>'
            '<span class="key key-space">space</span>'
            '<span class="key key-accent">↵</span></div>'
        )
        chips = "".join(
            f'<span class="chip" style="background:{css_color(c)}"></span>'
            for c in [
                tok["accent"],
                tok["key_text"],
                tok["muted_text"],
                tok["key_bg"],
                tok["surface_bg"],
                tok["panel_bg"],
            ]
        )
        mode = "Dark" if t["dark"] else "Light"
        cards.append(
            f"""
      <article class="card" data-id="{t['id']}" data-theme="{t['label'].lower()}" data-family="{fam}">
        <header class="card-head">
          <div>
            <h3>{t['label']}</h3>
            <p>{FAMILY_ICON[fam]} {FAMILY_LABEL[fam]} · {mode}</p>
          </div>
          <span class="badge">{t['id']}</span>
        </header>
        <div class="board" style="background:{css_color(tok['panel_bg'])};border-radius:{t['rounding'] + 6:.0f}px">
          <div class="topbar" style="background:{css_color(tok['top_bar_tint'])}">
            <span style="color:{css_color(tok['accent'])}">🪐 Orbit</span>
            <span style="color:{css_color(tok['muted_text'])}">বাংলা · EN</span>
          </div>
          {"".join(keys)}
          {space_row}
        </div>
        <footer class="card-foot">
          <div class="chips">{chips}</div>
          <span class="src">{t['source']}</span>
        </footer>
      </article>"""
        )

    fam_buttons = "".join(
        f'<button class="pill" data-family="{fid}">{icon} {label}</button>'
        for fid, _rust, label, icon, _blurb in families
    )
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Orbit Board — Theme Gallery ({len(themes)} themes)</title>
<style>
  :root {{
    color-scheme: dark;
    --bg: #08090b;
    --panel: #101114;
    --line: #23252b;
    --text: #f4f5f7;
    --muted: #9aa0ad;
    --accent: #7aa2f7;
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    padding: 40px clamp(16px, 4vw, 56px) 80px;
    background:
      radial-gradient(900px 500px at 12% -10%, #1b2b4d55, transparent 60%),
      radial-gradient(760px 420px at 92% 0%, #4b2a5555, transparent 62%),
      var(--bg);
    color: var(--text);
    font: 15px/1.55 ui-sans-serif, -apple-system, "Segoe UI", Inter, Roboto, "Noto Sans Bengali", sans-serif;
    -webkit-font-smoothing: antialiased;
  }}
  header.hero {{ max-width: 1180px; margin: 0 auto 28px; }}
  .kicker {{
    display: inline-flex; align-items: center; gap: 8px;
    font-size: 12px; letter-spacing: .14em; text-transform: uppercase;
    color: var(--muted); border: 1px solid var(--line); border-radius: 999px;
    padding: 6px 12px; background: #ffffff08;
  }}
  h1 {{ font-size: clamp(28px, 4vw, 44px); line-height: 1.1; margin: 18px 0 10px; letter-spacing: -.02em; }}
  h1 span {{ background: linear-gradient(92deg, #7aa2f7, #c4a7e7 45%, #a7c080); -webkit-background-clip: text; background-clip: text; color: transparent; }}
  .lede {{ color: var(--muted); max-width: 76ch; margin: 0; }}
  .toolbar {{ display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin: 26px auto 26px; max-width: 1180px; }}
  input[type=search] {{
    flex: 1 1 240px; min-width: 200px; padding: 10px 14px; border-radius: 12px;
    border: 1px solid var(--line); background: var(--panel); color: var(--text); font: inherit;
  }}
  input[type=search]:focus {{ outline: 2px solid #7aa2f755; border-color: #7aa2f7; }}
  .pill {{
    padding: 8px 13px; border-radius: 999px; border: 1px solid var(--line);
    background: var(--panel); color: var(--muted); font: inherit; font-size: 13px; cursor: pointer;
    transition: background .15s ease, color .15s ease, border-color .15s ease;
  }}
  .pill:hover {{ color: var(--text); border-color: #3a3d46; }}
  .pill.active {{ background: #7aa2f722; border-color: #7aa2f7aa; color: #cfe0ff; }}
  .grid {{
    display: grid; gap: 20px; max-width: 1180px; margin: 0 auto;
    grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
  }}
  .card {{
    background: linear-gradient(180deg, #ffffff0a, #ffffff03);
    border: 1px solid var(--line); border-radius: 20px; padding: 16px;
    transition: transform .16s ease, border-color .16s ease;
  }}
  .card:hover {{ transform: translateY(-3px); border-color: #3a3d46; }}
  .card-head {{ display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; margin-bottom: 12px; }}
  .card-head h3 {{ margin: 0; font-size: 15px; letter-spacing: -.01em; }}
  .card-head p {{ margin: 2px 0 0; font-size: 12px; color: var(--muted); }}
  .badge {{ font-size: 10px; color: var(--muted); border: 1px solid var(--line); border-radius: 8px; padding: 3px 7px; white-space: nowrap; }}
  .board {{ padding: 10px; border: 1px solid #ffffff14; box-shadow: 0 14px 30px -18px #000; }}
  .topbar {{ display: flex; justify-content: space-between; font-size: 11px; padding: 6px 8px 10px; border-radius: 8px; margin-bottom: 8px; }}
  .krow {{ display: flex; gap: 5px; margin-bottom: 5px; }}
  .krow:last-child {{ margin-bottom: 0; }}
  .key {{
    flex: 1; display: flex; align-items: center; justify-content: center;
    height: 30px; font-size: 12px; font-weight: 600; border-radius: {themes[0]['rounding']:.0f}px;
  }}
  .key-mod {{ flex: 1.4; }}
  .key-space {{ flex: 4; }}
  .card-foot {{ display: flex; justify-content: space-between; gap: 10px; align-items: center; margin-top: 12px; }}
  .chips {{ display: flex; gap: 4px; }}
  .chip {{ width: 14px; height: 14px; border-radius: 5px; border: 1px solid #ffffff22; }}
  .src {{ font-size: 10px; color: var(--muted); text-align: right; }}
  footer.note {{ max-width: 1180px; margin: 40px auto 0; color: var(--muted); font-size: 12px; border-top: 1px solid var(--line); padding-top: 16px; }}
  .hidden {{ display: none; }}
</style>
</head>
<body>
<header class="hero">
  <span class="kicker">🪐 Orbit Board · design tokens v2</span>
  <h1>Every theme. <span>{len(themes)} palettes, {len(families)} families.</span></h1>
  <p class="lede">
    Rendered straight from <code>tools/themes.json</code> — the exact same tokens the Rust
    keyboard renders. Every palette is gated on WCAG contrast (text ≥ 4.5:1, muted ≥ 3:1)
    by <code>cargo test</code> and by the generator, so nothing ships unreadable.
  </p>
</header>

<div class="toolbar">
  <input type="search" id="q" placeholder="Search themes… (try “mocha”, “light”, “kanagawa”)" aria-label="Search themes" />
  <button class="pill active" data-family="all">All</button>
  {fam_buttons}
</div>

<main class="grid" id="grid">
{''.join(cards)}
</main>

<footer class="note">
  Palette sources: Catppuccin · Tokyo Night · Rosé Pine · Kanagawa · Nord · GitHub Primer ·
  Dracula · Gruvbox · Everforest · Ayu · One Dark · Nightfox · Solarized · Palenight ·
  Synthwave '84 · Vesper · Poimandres · Horizon · Vercel Geist · Linear · Radix.
  Generated by <code>tools/build_themes.py</code>. Do not edit this file by hand.
</footer>

<script>
  const cards = [...document.querySelectorAll('.card')];
  const pills = [...document.querySelectorAll('.pill')];
  const q = document.getElementById('q');
  let family = 'all';

  function paint() {{
    const needle = q.value.trim().toLowerCase();
    for (const card of cards) {{
      const okFamily = family === 'all' || card.dataset.family === family;
      const okText = !needle || card.dataset.theme.includes(needle) || card.dataset.family.includes(needle);
      card.classList.toggle('hidden', !(okFamily && okText));
    }}
  }}

  pills.forEach((pill) => pill.addEventListener('click', () => {{
    family = pill.dataset.family;
    pills.forEach((p) => p.classList.toggle('active', p === pill));
    paint();
  }}));
  q.addEventListener('input', paint);

  // Give each preview board its real token colors.
  const tokens = {json.dumps({
      t["id"]: {
          "panel": css_color(derive(t)["panel_bg"]),
          "surface": css_color(derive(t)["surface_bg"]),
          "key": css_color(derive(t)["key_bg"]),
          "hover": css_color(derive(t)["key_hover"]),
          "text": css_color(derive(t)["key_text"]),
          "muted": css_color(derive(t)["muted_text"]),
          "accent": css_color(derive(t)["accent"]),
          "border": css_color(derive(t)["border"]),
          "rounding": float(t["rounding"]),
      }
      for t in themes
  })};
  cards.forEach((card) => {{
    const tok = tokens[card.dataset.id];
    card.querySelectorAll('.key').forEach((key) => {{
      const isAccent = key.classList.contains('key-accent');
      const isMod = key.classList.contains('key-mod');
      key.style.background = isAccent ? tok.accent : (isMod ? tok.surface : tok.key);
      key.style.color = isAccent ? tok.panel : tok.text;
      key.style.border = '1px solid ' + tok.border;
      key.style.borderRadius = Math.min(tok.rounding, 18) + 'px';
    }});
    const board = card.querySelector('.board');
    board.style.boxShadow = '0 18px 40px -26px ' + tok.accent + '66, 0 10px 24px -18px #000';
  }});
</script>
</body>
</html>
"""


# --------------------------------------------------------------------------- #
# Main
# --------------------------------------------------------------------------- #
def main() -> int:
    data = json.loads(SOURCE.read_text(encoding="utf-8"))
    themes = data["themes"]
    problems = validate(themes, data.get("gates", {}))

    if problems:
        print("✗ palette table failed validation:", file=sys.stderr)
        for p in problems:
            print(f"   · {p}", file=sys.stderr)
        return 1

    used = {t["family"] for t in themes}
    if used != set(FAMILY_IDS):
        print(f"! families without themes: {sorted(set(FAMILY_IDS) - used)}", file=sys.stderr)

    rust = emit_rust(themes, [f for f in FAMILIES if f[0] in used])
    # Rust string literals reject JSON-style escapes, so no backslash may survive.
    if "\\" in rust:
        print("✗ generated Rust contains a backslash escape", file=sys.stderr)
        return 1
    html = emit_html(themes, [f for f in FAMILIES if f[0] in used])

    if "--check" in sys.argv:
        stale = [
            str(p)
            for p, body in ((RUST_OUT, rust), (HTML_OUT, html))
            if not p.exists() or p.read_text(encoding="utf-8") != body
        ]
        if stale:
            print("✗ generated files out of date: " + ", ".join(stale), file=sys.stderr)
            return 1
        print(f"✓ {len(themes)} themes ({len(used)} families) up to date")
        return 0

    RUST_OUT.parent.mkdir(parents=True, exist_ok=True)
    HTML_OUT.parent.mkdir(parents=True, exist_ok=True)
    RUST_OUT.write_text(rust, encoding="utf-8")
    HTML_OUT.write_text(html, encoding="utf-8")
    print(f"✓ {len(themes)} themes across {len(used)} families")
    print(f"  → {RUST_OUT.relative_to(ROOT)}")
    print(f"  → {HTML_OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
