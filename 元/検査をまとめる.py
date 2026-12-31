"""計算/結果/答え合わせ.tsv(深い先読みとの答え合わせ)を docs/data/検査.json にまとめる。
使い方: uv run --no-project python 元/検査をまとめる.py"""

import json
import pathlib
from statistics import mean, stdev

HERE = pathlib.Path(__file__).resolve().parent.parent
rows = [r.split("\t") for r in (HERE / "計算/結果/答え合わせ.tsv").read_text(encoding="utf-8").splitlines()]
NAMES = [
    "全部入れた(枚数・パス・マークも)",
    "全部入れたが、計算が4分の1(遅い端末)",
    "手札と出た札だけ。数字だけで、枚数は入れない",
    "手札と場の札だけ(途中から使い始めた時)",
    "先読みなし(学習した打ち方の勘だけ)",
    "決まった作戦(親を取りに行き、終わりを逆算)",
    "弱い札から順に出す",
]
out = []
for k, name in enumerate(NAMES):
    v = [(int(r[5 + 2 * k]), float(r[6 + 2 * k])) for r in rows if r[5 + 2 * k] != "NA"]
    loss = [x[1] for x in v]
    out.append({"n": name, "a": round(100 * mean(x[0] for x in v)), "l": round(mean(loss), 4), "e": round(1.96 * stdev(loss) / len(loss) ** 0.5, 4), "count": len(v)})
n = len(rows)
d = {
    "局面": n,
    "lead": f"{n}の局面で、もっと深い先読みの答えと比べました。順位の損は小さいほど良い数字です。",
    "rows": out,
    "notes": [
        "「同じ手」は、数字と枚数が同じなら同じと数えました。違う手でも、順位がほとんど変わらない事がよくあります。大事なのは損の方です。",
        f"全部入れた時でも、0.1位以上の損になった局面が {100 * mean(float(r[6]) > 0.1 for r in rows):.1f}% ありました。",
        "深い先読みは、別に育てた大きい網で、候補を最大16手以上、1手につき2,000回ずつ最後まで打った物です。これも計算機の見積もりで、絶対の正解ではありません。± は95%の誤差です。",
        "局面は、強い・ふつう・弱い計算機をまぜた4人の対戦から、1試合に1つ、くじで選びました。人どうしの対戦では確かめていません。",
        "上から4行は、合わせて1,500〜6,000回の先読みで測りました。画面の計算は約1.2秒で、回数は端末の速さで変わります。",
    ],
}
(HERE / "docs/data/検査.json").write_text(json.dumps(d, ensure_ascii=False, indent=1), encoding="utf-8", newline="\n")
print(json.dumps(out, ensure_ascii=False, indent=1))
