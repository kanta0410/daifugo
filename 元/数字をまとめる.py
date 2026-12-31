"""元/計算の結果/ の生の数字を、ページが読む docs/data/定石.json にまとめる。数字は写すだけで、作らない。
12月31日の追加の計算で新しくなった項目は、元/追加をまとめる.py の方にある。
使い方: uv run --no-project python 元/数字をまとめる.py

d は順位の差(マイナス=順位の数字が減る=良い)。並びは [相手が弱い, 中くらい, 強い]。1つだけの時は相手を分けていない。
"""

import json
import math
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
RAW, OUT = HERE / "計算の結果", HERE.parent / "docs" / "data"


def load(name):
    return json.loads((RAW / f"{name}.json").read_text(encoding="utf-8"))


league = {x["n"]: x for x in load("総当たり")}
seven = {x["n"]: x for x in load("七か条")}
eff = {(x["c"], x["n"]): x for x in load("効き目")}
mid = load("途中")


def row(name, d, se, **kw):
    return {"n": name, "d": d, "se": se, **kw}


def s7(key, name=None):  # 生の並びは 強・中・弱
    x = seven[key]
    return row(name or key, x["d"][::-1], x["se"][::-1])


def ef(card, key, name=None):
    x = eff[card, key]
    return row(name or key, x["d"][::-1], x["se"][::-1])


def versus(a, b, name):  # 平均順位どうしの引き算(生の並びは 弱・中・強)
    x, y = league[a], league[b]
    return row(name, [round(p - q, 4) for p, q in zip(x["m"], y["m"])],
               [round(math.hypot(p, q), 4) for p, q in zip(x["se"], y["se"])])


def seats():
    t = (RAW / "席順.txt").read_text(encoding="utf-8")
    block = t.split("#2 自分=7か条 交換なし")[1].split("#2 ")[0]
    out = []
    for m in re.finditer(r"次=(.) 向かい=(.) 前=(.)\t[\d.]+\t平均との差 ([+-][\d.]+)±([\d.]+)", block):
        nx, op, pv, d, se = m.groups()
        out.append(row(f"前が{pv}・向かいが{op}・次が{nx}", [float(d)], [float(se)]))
    assert len(out) == 6
    return sorted(out, key=lambda r: r["d"][0])


FULL = "学習した強い計算機の打ち方から、その1か所だけを変えた時の差(1回の勝負あたり)"
RULE7 = "7か条どおりの打ち方から、その1か所だけを変えた時の差(1回の勝負あたり)"
groups = [
    dict(id="zentai", page=2, title="打ち方を変えるだけで、順位は大きく変わる",
         lead="「弱い札から順に出す」をやめて7か条で打つと、平均順位が0.6〜0.8位ぶん良くなりました。",
         base="「弱い札から順に出す」と比べた差",
         items=[versus("人の作戦(A・2・ジョーカーだけ数える)", "弱い札から順に", "7か条で打つ"),
                versus("学習版", "弱い札から順に", "計算機が学習した打ち方"),
                versus("強い札から順に", "弱い札から順に", "強い札から順に出す"),
                versus("8・2・ジョーカー温存", "弱い札から順に", "8・2・ジョーカーを取っておく")]),
    dict(id="gyakusan", page=2, title="終わり方を先に決める",
         lead="「出せばだれにも返されない札」を数え、それ以外が1組だけになったら、返されない札から全部出して上がる。7か条の中でいちばん効きます。",
         base=RULE7, items=[s7("逆算をしない", "終わり方を考えない")]),
    dict(id="seki", page=2, title="席は「前の人が弱く、次の人が強い」が良い",
         lead="前の人(上家)=自分のすぐ前に出す人。次の人(下家)=自分のすぐ後に出す人。前が強いと、返しにくい札が回って来て順位が悪くなります。",
         base="6通りの並びの平均と比べた差(自分は7か条、ほかは強・中・弱が1人ずつ)", items=seats()),
    dict(id="kaesu2", page=2, title="何でも返すのも、切り札を惜しむのも損",
         lead="出せるからといって毎回出すのも、8・2・ジョーカーしか無い時に必ずパスするのも損です。",
         base=FULL, items=[ef("パス", "出せる札があれば必ず出す"), ef("パス", "8・2・ジョーカーしかなければ必ずパス")]),
    dict(id="kirifuda", page=2, title="8・2・ジョーカーは、すぐ出すのも持ち続けるのも損",
         lead="8と2は、ほかに返せる札が無い時に使う。ジョーカーは「このまま上がり切れる」と見えた時に使います。",
         base=FULL, items=[ef(c, k, f"{c}: {k}") for c, k in [
             ("8", "出せるならすぐ切る"), ("8", "残り5枚になるまで出さない"), ("2", "出せるならすぐ出す"), ("2", "残り3枚になるまで出さない"),
             ("ジョーカー", "出せるならすぐ出す"), ("ジョーカー", "残り3枚になるまで出さない"), ("スペ3", "返し用に残り4枚まで取っておく")]]),
    dict(id="shibari", page=2, title="縛りは、同じ数字で選べるなら掛ける",
         lead="同じ数字の2枚から選べて、片方なら縛りになる時は、掛ける方が少し得。でも「縛るために札を選ぶ」と必ず決めるのは損です。",
         base="上の4つは「掛ける − 掛けない」の差。下の2つは打ち方をそう決めた時の差(相手は強い計算機)",
         items=[row(f"掛ける(同じマークのもっと強い札が手元に{x['n']}枚)", [x["d"]], [x["se"]]) for x in mid["lock"]]
         + [row(f"決め打ち: {k}", [eff["しばり", k]["d"][0]], [eff["しばり", k]["se"][0]]) for k in ("掛けられる時は必ず掛ける", "絶対に掛けない")]),
    dict(id="itsu", page=4, title="7と10は、急がず、ためすぎず",
         lead="出せるたびにすぐ使うのも、残り5枚まで取っておくのも損です。",
         base=FULL, items=[ef(c, k, f"{c}: {k}") for c, k in [
             ("7", "残り5枚になるまで出さない"), ("7", "出せるならすぐ出して渡す"), ("10", "残り5枚になるまで出さない"), ("10", "出せるならすぐ出して捨てる")]]),
]
data = dict(
    meta=dict(計算日="2026-12-27(席順は2026-12-30)", 相手=["弱い", "中くらい", "強い"],
              ルール="4人・交換なし・階段なし・都落ちなし。11バック・7渡し・10捨てあり。公式ルールとは違う",
              向き="d がマイナス = 順位の数字が減る = 良い。se は標準誤差"),
    例=dict(前=league["弱い札から順に"]["m"][0], 後=league["人の作戦(A・2・ジョーカーだけ数える)"]["m"][0]),
    groups=groups,
)
OUT.mkdir(parents=True, exist_ok=True)
(OUT / "定石.json").write_text(json.dumps(data, ensure_ascii=False, indent=1), encoding="utf-8", newline="\n")
for g in groups:
    print(g["title"]); [print("   ", r["n"], r["d"]) for r in g["items"]]
