"""Write dist/review.html: every syllable with a final, to look over and mark.

Open it in a browser. Click a syllable to mark it (click again to unmark);
"표시한 글자 복사" copies the marked ones to paste back as a report.
The font goes into the page itself, so the file opens on its own.
"""
import base64, sys
from pathlib import Path

ROOT = Path(__file__).parent
style = next((a.split("=", 1)[1] for a in sys.argv[1:] if a.startswith("--style=")), "Bold")
font = base64.b64encode((ROOT / "dist" / f"Ttukttak-{style}.ttf").read_bytes()).decode()

L = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ"
V = "ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ"
T = " ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ"

sections = []
for li, l in enumerate(L):
    rows = []
    for ti in range(1, 28):
        cells = "".join(f"<b>{chr(0xAC00 + li * 588 + vi * 28 + ti)}</b>" for vi in range(21))
        rows.append(f"<tr><th>{T[ti]}</th><td>{cells}</td></tr>")
    sections.append(f'<section id="s{li}"><h2>첫소리 {l}</h2><table>{"".join(rows)}</table></section>')
nav = "".join(f'<a href="#s{i}">{l}</a>' for i, l in enumerate(L))
head = "".join(f"<i>{v}</i>" for v in V)

html = f"""<!DOCTYPE html>
<html lang="ko"><head><meta charset="utf-8"><title>뚝딱체 {style} — 받침 있는 글자 살펴보기</title>
<style>
@font-face {{ font-family: TT; src: url(data:font/ttf;base64,{font}); }}
body {{ margin: 0; font: 14px system-ui, sans-serif; background: #f4f4f2; color: #222; }}
header {{ position: sticky; top: 0; background: #fff; border-bottom: 1px solid #ddd; padding: 8px 16px;
  display: flex; gap: 14px; align-items: center; flex-wrap: wrap; z-index: 2; }}
header nav a {{ font: 18px TT; padding: 2px 6px; color: #222; text-decoration: none; border-radius: 4px; }}
header nav a:hover {{ background: #eee; }}
#out {{ flex: 1; min-width: 200px; font: 18px TT; color: #c0392b; }}
button {{ font: inherit; padding: 4px 10px; }}
main {{ padding: 0 16px 40px; }}
h2 {{ font: 22px TT; margin: 24px 0 6px; }}
table {{ border-collapse: collapse; }}
th {{ font: 15px system-ui; color: #c0392b; width: 28px; text-align: left; }}
td {{ white-space: nowrap; }}
.vh {{ padding-left: 28px; white-space: nowrap; color: #888; position: sticky; top: 52px; background: #f4f4f2; }}
.vh i, b {{ display: inline-block; width: var(--s); text-align: center; font-style: normal; }}
.vh i {{ font-size: 13px; }}
b {{ font: 400 calc(var(--s) * .78)/1.2 TT; cursor: pointer; border-radius: 4px; }}
b:hover {{ background: #e4e4e0; }}
b.on {{ background: #ffd5cf; outline: 2px solid #c0392b; }}
:root {{ --s: 56px; }}
</style></head><body>
<header>
  <strong>뚝딱체 {style}</strong>
  <nav>{nav}</nav>
  <label>크기 <input type="range" min="28" max="120" value="56" oninput="document.documentElement.style.setProperty('--s', this.value + 'px')"></label>
  <span id="out"></span>
  <button onclick="copyOut()">표시한 글자 복사</button>
  <button onclick="clearAll()">지우기</button>
</header>
<main>
<div class="vh">{head}</div>
{"".join(sections)}
</main>
<script>
const KEY = 'ttukttak-review-{style}';
const marked = new Set(JSON.parse(localStorage.getItem(KEY) || '[]'));
const out = document.getElementById('out');
function show() {{ out.textContent = [...marked].join(' '); localStorage.setItem(KEY, JSON.stringify([...marked])); }}
document.querySelectorAll('b').forEach(b => {{
  if (marked.has(b.textContent)) b.classList.add('on');
  b.onclick = () => {{ const c = b.textContent;
    if (marked.has(c)) {{ marked.delete(c); b.classList.remove('on'); }} else {{ marked.add(c); b.classList.add('on'); }}
    show(); }};
}});
function copyOut() {{ navigator.clipboard.writeText([...marked].join(' ')); }}
function clearAll() {{ marked.clear(); document.querySelectorAll('b.on').forEach(b => b.classList.remove('on')); show(); }}
show();
</script></body></html>"""
out = ROOT / "dist" / f"review-{style}.html"
out.write_text(html, encoding="utf-8")
print(f"wrote {out} ({out.stat().st_size // 1024} KB)")
