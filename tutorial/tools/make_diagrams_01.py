"""Writes the diagram of tutorial chapter 1. Usage: make_diagrams_01.py OUT_DIR"""
import math
import sys

OUT = sys.argv[1]
NAVY, RAISED, LINE = "#0B1530", "#16244A", "#3D4F7F"
CREAM, CORAL, LIME, DIM = "#F7ECD6", "#FF8D75", "#C6FF2E", "#9AA8CC"
GOLD = "#F4CD6C"  # Pip's own gold
FONT = "Fredoka, ui-rounded, system-ui, sans-serif"
WIDTH = 684


def text(x, y, body, color=DIM, size=13, anchor="start"):
    return (f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" font-weight="600" '
            f'font-size="{size}" fill="{color}">{body}</text>')


def panel(left, top, width, height, label):
    return (f'<rect x="{left}" y="{top}" width="{width}" height="{height}" rx="10" fill="{RAISED}"/>'
            + text(left + 14, top + 22, label))


def star(cx, cy, outer, inner):
    points = []
    for i in range(10):
        radius = outer if i % 2 == 0 else inner
        angle = math.radians(-90 + 36 * i)
        points.append(f"{cx + radius * math.cos(angle):.1f},{cy + radius * math.sin(angle):.1f}")
    return f'<polygon points="{" ".join(points)}" fill="{GOLD}" stroke="{NAVY}" stroke-width="1.5"/>'


# The window.
win_left, win_top, win_w, win_h, bar_h = 20, 20, WIDTH - 40, 400, 34
win_right, win_bottom = win_left + win_w, win_top + win_h
body = [
    f'<rect x="{win_left}" y="{win_top}" width="{win_w}" height="{win_h}" rx="12" fill="{NAVY}"/>',
    f'<path d="M{win_left} {win_top + bar_h} V{win_top + 12} A12 12 0 0 1 {win_left + 12} {win_top} '
    f'H{win_right - 12} A12 12 0 0 1 {win_right} {win_top + 12} V{win_top + bar_h} Z" fill="{LIME}"/>',
    text(WIDTH / 2, win_top + bar_h / 2 + 5, "Bevy Editor", NAVY, 14, "middle"),
]

# The five panels later chapters build.
pad, gap = 10, 10
inner_left, inner_right = win_left + pad, win_right - pad
top_y, top_h = win_top + bar_h + pad, 36
body.append(panel(inner_left, top_y, inner_right - inner_left, top_h, "Top bar"))
cx, cy = WIDTH / 2, top_y + top_h / 2
body.append(f'<path d="M{cx - 6} {cy - 8} L{cx + 8} {cy} L{cx - 6} {cy + 8} Z" fill="{DIM}"/>')

dock_y = top_y + top_h + gap
dock_h = win_bottom - pad - dock_y
dock_w = 130
body.append(panel(inner_left, dock_y, dock_w, dock_h, "Scene tree"))
body.append(panel(inner_right - dock_w, dock_y, dock_w, dock_h, "Inspector"))
mid_left = inner_left + dock_w + gap
mid_w = inner_right - dock_w - gap - mid_left
files_h = 90
view_h = dock_h - gap - files_h
body.append(panel(mid_left, dock_y, mid_w, view_h, "Viewport"))
body.append(panel(mid_left, dock_y + view_h + gap, mid_w, files_h, "Files"))

# A tiny level in the viewport: three planets and a star on the rim of the largest.
planets = [(mid_left + 120, dock_y + 108, 44, CORAL),
           (mid_left + 262, dock_y + 138, 24, LINE),
           (mid_left + 250, dock_y + 52, 12, DIM)]
for x, y, r, fill in planets:
    body.append(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}"/>')
x, y, r, _ = planets[0]
rim = math.radians(-50)
body.append(star(x + r * math.cos(rim), y + r * math.sin(rim), 12, 5))

# The frame goes on top, so the title bar's edge sits under its line.
body.append(f'<rect x="{win_left}" y="{win_top}" width="{win_w}" height="{win_h}" rx="12" fill="none" '
            f'stroke="{LIME}" stroke-width="2.5"/>')
body.append(text(WIDTH / 2, win_bottom + 30,
                 "Lime marks what this chapter builds. Later chapters fill in the panels.", DIM, 13, "middle"))
height = win_bottom + 50

svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}" width="{WIDTH}" '
       f'height="{height}" role="img">\n<title>The editor this series builds</title>\n'
       f'<desc>A wireframe of the finished editor, drawn as one window. The window frame and its title bar, '
       f'which reads Bevy Editor, are lime, because the window is what this chapter builds. Inside it are five '
       f'panels that later chapters build. A top bar runs across the full width, with a small play triangle at '
       f'its centre. Below it, a scene tree dock on the left and an inspector dock on the right run the full '
       f'height. Between them sits the viewport, with a files panel under it. The viewport shows a tiny level: '
       f'three circles of different sizes, which are planets, and one small gold five-pointed star on the rim '
       f'of the largest. A caption under the window says that lime marks what this chapter builds.</desc>\n'
       f'<rect width="{WIDTH}" height="{height}" rx="18" fill="{NAVY}"/>\n{"".join(body)}\n</svg>\n')
open(f"{OUT}/01-the-editor.svg", "w").write(svg)
print("wrote 01-the-editor.svg", WIDTH, height)
