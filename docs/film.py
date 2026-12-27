"""Draws docs/film.svg, the film of the README: a diagram that grows line by line, with its source beside it. Each picture is what
examples/svg.rs makes of the lines so far. Run it with `make pictures`."""
import html, pathlib, re, subprocess
ROOT = pathlib.Path(__file__).resolve().parent.parent
FILMS = [("flowchart", 1), ("state", 2), ("sequence", 4)]  # the example, and how many of its lines the first picture has
WIDTH, HEIGHT, LEFT, LINE = 1260, 520, 470, 19
SHOW = subprocess.run(["cargo", "build", "--quiet", "--example", "svg"], cwd=ROOT, check=True) and ROOT / "target/debug/examples/svg"

def picture(source):
    r = subprocess.run([SHOW], input=source, capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None

frames = []
for name, first in FILMS:
    lines = (ROOT / f"examples/{name}.mmd").read_text().rstrip().split("\n"); last = None
    for n in range(first + 1, len(lines) + 1):
        # A part that is still open is closed for the picture, as the lines to come will do.
        part = lines[:n]; open_ = sum(bool(re.match(r"\s*(subgraph|alt)\b", l)) for l in part) - sum(l.strip() == "end" for l in part)
        last = picture("\n".join(part + ["end"] * open_)) or last
        if last: frames.append((part, last, 0.55 if n < len(lines) else 2.6))
total, at, out = sum(f[2] for f in frames), 0, []
for i, (lines, svg, secs) in enumerate(frames):
    a, b = at / total, (at + secs) / total; at += secs; end = i == len(frames) - 1
    values, times = ("visible;hidden", f"0;{b:.4f}") if i == 0 else ("hidden;visible", f"0;{a:.4f}") if end else ("hidden;visible;hidden", f"0;{a:.4f};{b:.4f}")
    w, h = map(float, re.search(r'width="(\d+)" height="(\d+)"', svg).groups()); k = min(1, (WIDTH - LEFT - 30) / w, (HEIGHT - 20) / h)
    # Without animation the last picture stays.
    out.append(f'<g visibility="{"visible" if end else "hidden"}"><animate attributeName="visibility" values="{values}" keyTimes="{times}" dur="{total:.2f}s" calcMode="discrete" repeatCount="indefinite"/>')
    for n, l in enumerate(lines):
        out.append(f'<text x="24" y="{44 + n * LINE}" font-family="Menlo, monospace" font-size="13" xml:space="preserve" fill="{"#ff5e87" if n == len(lines) - 1 else "#b9b2d0"}">{html.escape(l)}</text>')
    inner = svg.replace("<svg ", f'<svg x="{LEFT + (WIDTH - LEFT - w * k) / 2 - 10:.0f}" y="{(HEIGHT - h * k) / 2:.0f}" ', 1).replace(f'width="{w:.0f}" height="{h:.0f}"', f'width="{w * k:.0f}" height="{h * k:.0f}"', 1)
    out.append(inner + "</g>")
page = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {HEIGHT}" width="{WIDTH}" height="{HEIGHT}"><rect width="{WIDTH}" height="{HEIGHT}" rx="12" fill="#0e0b16"/><path d="M{LEFT - 14} 20V{HEIGHT - 20}" stroke="#2a2340"/>'
(ROOT / "docs/film.svg").write_text(page + "".join(out) + "</svg>\n")
print(len(frames), "pictures,", round(total, 1), "seconds")
