"""Capture every screen of an app at several sizes and themes, then join them into one picture to look at.

  python shots.py target/release/app.exe --screens home settings --themes ember day --sizes 900x560 1180x760 1800x1000

The app must understand --screen, --theme, --size, --shot and --after, as the starter does.
Exits with 1 if a picture is missing or came out at another size than asked. Needs Pillow for the joined sheet only.
"""
import argparse, itertools, pathlib, struct, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

a = argparse.ArgumentParser()
a.add_argument("exe", type=pathlib.Path)
a.add_argument("--screens", nargs="+", required=True)
a.add_argument("--themes", nargs="+", default=["ember"])
a.add_argument("--sizes", nargs="+", default=["1180x760"])
a.add_argument("--after", default="1", help="seconds to let data and pictures load")
a.add_argument("--out", type=pathlib.Path, default=pathlib.Path("shots"))
a.add_argument("--columns", type=int, default=2)
a.add_argument("--width", type=int, default=1000, help="width of each picture in the sheet")
a = a.parse_args()
exe, out = a.exe.resolve(), a.out.resolve()
out.mkdir(parents=True, exist_ok=True)


def shoot(job):
    screen, theme, size = job
    file = out / f"{screen.replace(':', '-')}_{theme}_{size}.png"
    file.unlink(missing_ok=True)  # an old picture must never pass for a new one
    try:
        subprocess.run([exe, "--screen", screen, "--theme", theme, "--size", size, "--shot", file, "--after", a.after], timeout=float(a.after) + 20)
    except subprocess.TimeoutExpired:
        return file, "timed out"
    if not file.exists():
        return file, "no picture"
    w, h = struct.unpack(">II", file.read_bytes()[16:24])
    # Screens set to 125% or 150% give bigger pictures of the same shape.
    want = [int(n) for n in size.split("x")]
    ok = abs(w / want[0] - h / want[1]) < 0.01 and w >= want[0]
    return file, None if ok else f"came out {w}x{h}"


with ThreadPoolExecutor(4) as pool:
    done = list(pool.map(shoot, itertools.product(a.screens, a.themes, a.sizes)))
bad = [(f, e) for f, e in done if e]
for f, e in bad:
    print(f"{f.name}: {e}")
good = [f for f, e in done if not e]
print(f"{len(good)} of {len(done)} pictures in {out}")
try:
    from PIL import Image
except ImportError:
    sys.exit("Install Pillow to get them joined into sheet.png" if not bad else 1)
if good:
    pics = [Image.open(f).convert("RGB") for f in good]
    pics = [p.resize((a.width, round(p.height * a.width / p.width)), Image.LANCZOS) for p in pics]
    rows = [pics[i:i + a.columns] for i in range(0, len(pics), a.columns)]
    sheet = Image.new("RGB", (a.columns * (a.width + 10) - 10, sum(max(p.height for p in r) + 10 for r in rows) - 10), (90, 110, 75))
    y = 0
    for r in rows:
        for i, p in enumerate(r):
            sheet.paste(p, (i * (a.width + 10), y))
        y += max(p.height for p in r) + 10
    sheet.save(out / "sheet.png")
    print(out / "sheet.png")
sys.exit(1 if bad else 0)
