"""元/ の部品と docs/data/ の数字から、docs/ のページと PDF を作る。使い方: uv run --no-project python 組み立て.py"""

import json
import pathlib
import shutil
import subprocess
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


def main_page() -> None:
    if not (SRC / "入口.html").exists():
        return
    data = {p.stem: json.loads(p.read_text(encoding="utf-8")) for p in sorted((DOCS / "data").glob("*.json"))}
    html = read("入口.html")
    for mark, body in {
        "/*共通*/": read("共通.css"),
        "/*ルール*/": read("ルール.css"),
        "<!--ルール本文-->": read("ルール本文.html"),
        "/*データ*/null": json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/"),
    }.items():
        assert html.count(mark) == 1, mark
        html = html.replace(mark, body)
    (DOCS / "index.html").write_text(html, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    rule_page()
    main_page()
    print("できました:", DOCS)
