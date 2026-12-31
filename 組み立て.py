"""元/ の部品と docs/data/ の数字から、docs/ のページと PDF を作る。使い方: uv run --no-project python 組み立て.py"""

import base64
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
SRC, DOCS = HERE / "元", HERE / "docs"
CHROMES = [
    "chrome", "google-chrome", "chromium",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
]


def read(name: str) -> str:
    return (SRC / name).read_text(encoding="utf-8")


def chrome() -> str:
    for c in CHROMES:
        if p := shutil.which(c):
            return p
    raise SystemExit("Chrome か Edge が見つかりません")


def run_chrome(*args: str) -> None:
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as prof:
        subprocess.run(
            [chrome(), "--headless=new", "--disable-gpu", "--no-first-run", "--hide-scrollbars",
             f"--user-data-dir={prof}", *args],
            check=True, capture_output=True, timeout=300,
        )


RULE_META = (
    "大富豪(大貧民)のルールを、日本大富豪連盟の公式ルールを元に短くまとめた非公式のページ。"
    "流れ、札の強さ、出せる形、革命・8切り・縛り・スペ3返し・都落ち、反則上がり、交換を説明する。"
    "11バック・7渡し・10捨てなど、公式では使わない地方ルールも分けて載せる。"
)


def rule_page() -> None:
    html = (
        '<!DOCTYPE html>\n<html lang="ja"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        f'<title>大富豪のルール 早わかり</title><link rel="icon" href="data:,"><meta name="claude:search" content="{RULE_META}">'
        f"<style>\n{read('共通.css')}{read('ルール.css')}{read('印刷.css')}</style></head>\n"
        f'<body><main class="rule">\n{read("ルール本文.html")}</main></body></html>\n'
    )
    (DOCS / "ルール.html").write_text(html, encoding="utf-8", newline="\n")
    run_chrome("--no-pdf-header-footer", f"--print-to-pdf={DOCS / '大富豪ルール.pdf'}", (DOCS / "ルール.html").as_uri())


TOOL_META = (
    "大富豪(大貧民)のゲーム中に使う道具。手札と、場に出ている札を押すと、次に出すべき札と、2番目・3番目の手との平均順位の差、理由が出る。"
    "見えない札をくじで配って最後まで打つ計算を、この端末の中だけで行う。キーボードでも、スマホで押すだけでも使える。"
)
COUNT_META = (
    "大富豪には何局面あるのかを数えたページ。配り方は約4.7×10の30乗で正確な値。途中の局面は約4×10の36乗から約7×10の41乗の間。"
    "何を1局面と数えたかを先に示し、オセロ・チェス・将棋・囲碁の値を出典つきで並べる。"
)


def tool_parts() -> tuple[str, str, str]:
    wasm = base64.b64encode((HERE / "計算" / "最善手.wasm").read_bytes()).decode()
    acc = DOCS / "data" / "検査.json"
    js = read("最善手.js").replace('/*wasm*/""', f'"{wasm}"')
    js = js.replace("/*検査*/null", acc.read_text(encoding="utf-8").replace("</", "<\\/") if acc.exists() else "null")
    return read("最善手.css"), read("最善手本文.html"), js


def big(n: int | float | str) -> str:
    """4.7×10の30乗 の形"""
    n = int(n)
    e = len(str(n)) - 1
    return f"{n / 10**e:.1f}×10<sup>{e}</sup>"


def count_body() -> str:
    d = json.loads((DOCS / "data" / "局面.json").read_text(encoding="utf-8"))
    lg = d["log10"]
    rows = [
        ("オセロ", 28, 28, "約10<sup>28</sup>", 0),
        ("大富豪の配り方(正確)", lg["配り方"], lg["配り方"], big(d["配り方"]["席を区別"]), 1),
        ("大富豪の途中の局面(この間)", lg["途中_下"], lg["途中_上"], f"{big(d['途中']['下'])} 〜 {big(d['途中']['上'])}", 1),
        ("チェス", 44.68, 44.68, "約4.8×10<sup>44</sup>", 0),
        ("将棋", 68.82, 68.82, "約6.55×10<sup>68</sup>", 0),
        ("囲碁(19路)", 170.32, 170.32, "約2.08×10<sup>170</sup>(正確な値あり)", 0),
    ]
    bars = "".join(
        f'<div class="cn"><div><span>{n}</span><b>{t}</b></div><div class="cb0"><i class="{"me" if me else ""}" style="width:{lo / 172 * 100:.1f}%"></i>'
        + (f'<i class="mm" style="width:{(hi - lo) / 172 * 100:.1f}%"></i>' if hi > lo else "") + "</div></div>"
        for n, lo, hi, t, me in rows
    )
    man = lambda n: f"{int(n):,}"
    return (
        read("局面の数.html").replace("<!--棒-->", bars)
        .replace("{配り方}", big(d["配り方"]["席を区別"])).replace("{配り方_全}", man(d["配り方"]["席を区別"]))
        .replace("{公式}", big(d["配り方"]["公式13枚ずつ"])).replace("{下}", big(d["途中"]["下"])).replace("{上}", big(d["途中"]["上"]))
        .replace("{手札13}", man(d["手札"]["13枚"])).replace("{手札14}", man(d["手札"]["14枚"]))
        .replace("{数字13}", man(d["手札"]["13枚_数字だけ"])).replace("{数字14}", man(d["手札"]["14枚_数字だけ"]))
    )


def one_file(out: str, title: str, meta: str, css: str, body: str, js: str = "") -> None:
    html = (
        '<!DOCTYPE html>\n<html lang="ja"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        f'<title>{title}</title><link rel="icon" href="data:,"><meta name="claude:search" content="{meta}">'
        f"<style>\n{read('共通.css')}{css}main{{padding:12px 14px 60px}}</style></head>\n<body><main>\n{body}</main>\n"
        + (f"<script>\n{js}</script>" if js else "") + "</body></html>\n"
    )
    (DOCS / out).write_text(html, encoding="utf-8", newline="\n")


def tools() -> None:
    css, body, js = tool_parts()
    one_file("道具/最善手.html", "大富豪 最善手", TOOL_META, css, body, js)
    one_file("局面の数.html", "大富豪は何局面あるか", COUNT_META, read("局面の数.css"), count_body())


def main_page() -> None:
    if not (SRC / "入口.html").exists():
        return
    data = {p.stem: json.loads(p.read_text(encoding="utf-8")) for p in sorted((DOCS / "data").glob("*.json")) if p.stem not in ("検査", "局面")}
    html = read("入口.html")
    for mark, body in {
        "/*共通*/": read("共通.css"),
        "/*ルール*/": read("ルール.css"),
        "<!--ルール本文-->": read("ルール本文.html"),
        "/*最善手css*/": read("局面の数.css") + tool_parts()[0],
        "<!--最善手-->": tool_parts()[1],
        "/*最善手js*/": tool_parts()[2],
        "<!--局面の数-->": count_body(),
        "/*データ*/null": json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/"),
    }.items():
        assert html.count(mark) == 1, mark
        html = html.replace(mark, body)
    (DOCS / "index.html").write_text(html, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    if "--no-pdf" not in sys.argv:
        rule_page()
    tools()
    main_page()
    print("できました:", DOCS)
