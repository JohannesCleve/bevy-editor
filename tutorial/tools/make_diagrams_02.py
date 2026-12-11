"""Writes the diagram of tutorial chapter 2. Usage: make_diagrams_02.py OUT_DIR"""
import sys

OUT = sys.argv[1]
NAVY, RAISED, LINE = "#0B1530", "#16244A", "#3D4F7F"
CREAM, LIME, DIM = "#F7ECD6", "#C6FF2E", "#9AA8CC"
FONT = "Fredoka, ui-rounded, system-ui, sans-serif"
WIDTH = 684

# Drawn lengths are not to scale. They are sized so every label fits.
COLUMNS = [(150, "260 px"), (232, "the rest"), (150, "320 px")]
ROWS = [(64, "40 px"), (180, "the rest"), (96, "200 px")]

# Name, first column line, column span, first row line, row span, then the lines of its place.
PANELS = [
    ("Top bar", 1, 3, 1, 1, ["column 1, span 3 · row 1"]),
    ("Left dock", 1, 1, 2, 2, ["column 1", "row 2, span 2"]),
    ("Viewport", 2, 1, 2, 1, ["column 2 · row 2"]),
    ("Bottom panel", 2, 1, 3, 1, ["column 2 · row 3"]),
    ("Right dock", 3, 1, 2, 2, ["column 3", "row 2, span 2"]),
]


def text(x, y, body, color=DIM, size=13, anchor="start", extra=""):
    return (f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{FONT}" font-weight="600" '
            f'font-size="{size}" fill="{color}"{extra}>{body}</text>')


def lines_at(start, tracks):
    edges = [start]
    for length, _ in tracks:
        edges.append(edges[-1] + length)
    return edges


grid_left, grid_top = 128, 76
xs = lines_at(grid_left, COLUMNS)
ys = lines_at(grid_top, ROWS)
grid_right, grid_bottom = xs[-1], ys[-1]
stub, inset = 14, 6

body = [f'<rect x="{grid_left}" y="{grid_top}" width="{grid_right - grid_left}" '
        f'height="{grid_bottom - grid_top}" fill="none" stroke="{LINE}" stroke-width="1.5"/>']
dash = f'stroke="{LINE}" stroke-width="1.5" stroke-dasharray="4 4"'
for x in xs:
    body.append(f'<line x1="{x}" y1="{grid_top - stub}" x2="{x}" y2="{grid_bottom}" {dash}/>')
for y in ys:
    body.append(f'<line x1="{grid_left - stub}" y1="{y}" x2="{grid_right}" y2="{y}" {dash}/>')

for name, col, col_span, row, row_span, place in PANELS:
    left, right = xs[col - 1] + inset, xs[col - 1 + col_span] - inset
    top, bottom = ys[row - 1] + inset, ys[row - 1 + row_span] - inset
    body.append(f'<rect x="{left}" y="{top}" width="{right - left}" height="{bottom - top}" rx="10" '
                f'fill="{RAISED}"/>')
    body.append(text(left + 14, top + 22, name, CREAM, 15))
    for i, words in enumerate(place):
        body.append(text(left + 14, top + 40 + 16 * i, words, DIM, 12))

number_y = grid_top - stub - 8
for i, x in enumerate(xs):
    body.append(text(x, number_y, i + 1, LIME, 15, "middle"))
for (_, size), a, b in zip(COLUMNS, xs, xs[1:]):
    body.append(text((a + b) / 2, number_y, size, DIM, 13, "middle"))

number_x = grid_left - stub - 8
for i, y in enumerate(ys):
    body.append(text(number_x, y + 5, i + 1, LIME, 15, "end"))
for (_, size), a, b in zip(ROWS, ys, ys[1:]):
    body.append(text(number_x, (a + b) / 2 + 5, size, DIM, 13, "end"))

body.append(text((grid_left + grid_right) / 2, number_y - 26, "columns", DIM, 12, "middle"))
rows_x, rows_y = 34, (grid_top + grid_bottom) / 2
body.append(text(rows_x, rows_y, "rows", DIM, 12, "middle", f' transform="rotate(-90 {rows_x} {rows_y})"'))

body.append(text(WIDTH / 2, grid_bottom + 34,
                 "Lines are numbered from 1. A panel starts at a line and spans one or more tracks.",
                 DIM, 13, "middle"))
height = grid_bottom + 54

svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}" width="{WIDTH}" '
       f'height="{height}" role="img">\n<title>The layout\'s grid</title>\n'
       f'<desc>A grid of three columns and three rows that divides the editor\'s window into five panels. '
       f'Four vertical grid lines run down the edges of the columns, and four horizontal grid '
       f'lines run across the edges of the rows. Each line sticks out a little at the top or at the left, '
       f'where it carries its number in lime: 1 to 4 from left to right for the vertical lines, and 1 to 4 '
       f'from top to bottom for the horizontal lines. Between the numbers, under the heading columns, the '
       f'three columns are labelled 260 px, the rest and 320 px. Down the left, under the heading rows, the '
       f'three rows are labelled 40 px, the rest and 200 px. The top bar fills row 1 across all three columns. '
       f'The left dock fills column 1 over rows 2 and 3. The viewport sits in column 2, row 2, with the bottom '
       f'panel under it in column 2, row 3. The right dock fills column 3 over rows 2 and 3. Each panel shows '
       f'its name and where it sits. A caption under the grid says that lines are numbered from 1, and that a '
       f'panel starts at a line and spans one or more tracks.</desc>\n'
       f'<rect width="{WIDTH}" height="{height}" rx="18" fill="{NAVY}"/>\n{"".join(body)}\n</svg>\n')
open(f"{OUT}/02-the-grid.svg", "w").write(svg)
print("wrote 02-the-grid.svg", WIDTH, height)
