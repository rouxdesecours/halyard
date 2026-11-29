"""Draw docs/progress.svg from docs/progress.json (French): the overall progress toward a playable game, the steps
(milestones) with their state, the parts, and what comes next.

The overall percentage is the sum of each step's weight times its state's value (fait = done, en cours = in progress,
pas encore = not yet; the values are in the JSON). The SVG carries its own background, so it reads the same
on a light or a dark page. Standard library only.

Usage:
    python -I scripts/progress_svg.py [docs/progress.json] [docs/progress.svg]
"""
import json
import os
import sys
from xml.sax.saxutils import escape

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))  # the repository root (this file is in scripts/)
W = 860
INK, MUTED, FAINT, LINE, BG, TRACK = "#1d1d1b", "#5d5c57", "#8a8984", "#e2e0d8", "#fbfaf7", "#ecebe5"
ACCENT = "#1f6f5c"
STATE = {"fait": ("#2f6d16", "#e6f1dc"), "en cours": ("#9a5b0f", "#f8ecd9"), "pas encore": ("#6b6a65", "#efeee9")}


def text(x, y, s, size=13, color=INK, weight=400, anchor="start"):
    return (f'<text x="{x}" y="{y}" font-size="{size}" fill="{color}" font-weight="{weight}" '
            f'text-anchor="{anchor}">{escape(str(s))}</text>')


def bar(x, y, w, h, percent, color=ACCENT):
    filled = max(0.0, min(100.0, percent)) * w / 100
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{h / 2}" fill="{TRACK}"/>'
            f'<rect x="{x}" y="{y}" width="{filled:.1f}" height="{h}" rx="{h / 2}" fill="{color}"/>')


def pill(cx, y, state):
    fg, bg = STATE[state]
    return (f'<rect x="{cx - 50}" y="{y - 14}" width="100" height="20" rx="10" fill="{bg}"/>'
            + text(cx, y, state, 11.5, fg, 600, "middle"))


def overall(data):
    values = data["valeurs"]
    total = sum(step["poids"] for step in data["etapes"])
    got = sum(step["poids"] * values[step["etat"]] for step in data["etapes"])
    return round(100 * got / total) if total else 0


def render(data):
    out = []
    pct = overall(data)
    col = W - 80
    out.append(text(28, 42, "Halyard", 24, INK, 700))
    out.append(text(132, 42, "· avancement", 18, MUTED, 400))
    out.append(text(W - 28, 42, f"mis à jour le {data['maj']}", 12, FAINT, 400, "end"))
    y = 86
    out.append(text(28, y, f"Objectif : {data['objectif']}", 16, INK, 600))
    out.append(text(W - 28, y, f"{pct} %", 26, ACCENT, 700, "end"))
    out.append(bar(28, y + 12, W - 56, 16, pct))
    out.append(text(28, y + 48, "Estimation : la somme des étapes ci-dessous, chacune pesée selon sa difficulté.",
                    12, MUTED))
    y += 92
    out.append(text(28, y, "Étapes", 15, INK, 600))
    out.append(text(W - 200, y, "poids", 12, MUTED, 600, "end"))
    out.append(text(col, y, "état", 12, MUTED, 600, "middle"))
    y += 8
    out.append(f'<line x1="28" y1="{y}" x2="{W - 28}" y2="{y}" stroke="{LINE}"/>')
    for step in data["etapes"]:
        y += 30
        out.append(text(28, y, f"{step['id']}.", 13, FAINT, 600))
        out.append(text(48, y, step["nom"], 13.5, INK, 500))
        out.append(text(W - 200, y, f"{step['poids']} %", 11.5, FAINT, 400, "end"))
        out.append(pill(col, y, step["etat"]))
        if step.get("note"):
            y += 17
            out.append(text(48, y, step["note"], 11.5, MUTED))
    y += 40
    out.append(text(28, y, "Partie par partie", 15, INK, 600))
    y += 6
    for part in data["parties"]:
        y += 26
        out.append(text(28, y, part["nom"], 13))
        out.append(bar(290, y - 10, W - 290 - 80, 10, part["pct"]))
        out.append(text(W - 28, y, f"{part['pct']} %", 13, MUTED, 600, "end"))
    y += 38
    out.append(f'<line x1="28" y1="{y - 20}" x2="{W - 28}" y2="{y - 20}" stroke="{LINE}"/>')
    out.append(text(28, y, "En ce moment", 13, INK, 600))
    out.append(text(140, y, data["maintenant"], 12.5, MUTED))
    y += 24
    out.append(text(28, y, "Ensuite", 13, INK, 600))
    for i, item in enumerate(data["ensuite"]):
        out.append(text(140, y + 20 * i, f"{i + 1}. {item}", 12.5, MUTED))
    y += 20 * max(1, len(data["ensuite"])) + 10
    h = y + 10
    head = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{h}" viewBox="0 0 {W} {h}" '
            f'font-family="Segoe UI, system-ui, -apple-system, Roboto, sans-serif" role="img" '
            f'aria-label="Halyard : {pct} % vers un jeu jouable">'
            f'<rect width="{W}" height="{h}" rx="14" fill="{BG}" stroke="{LINE}"/>')
    return head + "".join(out) + "</svg>\n"


def main():
    src = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "docs", "progress.json")
    dst = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "docs", "progress.svg")
    with open(src, encoding="utf-8") as f:
        data = json.load(f)
    with open(dst, "w", encoding="utf-8", newline="\n") as f:
        f.write(render(data))
    print(f"wrote {dst} ({overall(data)} %)")


if __name__ == "__main__":
    main()
