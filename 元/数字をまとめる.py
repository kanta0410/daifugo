"""元/計算の結果/ の生の数字を、ページが読む docs/data/定石.json にまとめる。数字は写すだけで、作らない。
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
first = {x["n"]: x for x in load("初手")["loss"]}
revo, mid = load("革命"), load("途中")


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
    dict(id="saisho", page=2, title="最初に出す札は、真ん中の1枚札",
         lead="どれか1つに決めるなら、7〜Jあたりの「1枚しか無い札」がいちばん損が小さい。3からでも、強い札からでもありません。",
         base="先読みで選んだ一番良い1手と比べた差(相手は強い計算機)",
         items=[row(n, [first[k]["d"]], [first[k]["se"]]) for n, k in [
             ("真ん中(7〜Jあたり)の1枚札", "真ん中(7〜Jあたり)の1枚札から"), ("真ん中の数の組", "真ん中の組から"),
             ("一番弱い1枚札", "一番弱い1枚札から"), ("強い札(K・A)", "強い札(K・A)から"),
             ("一番弱い組(3から順に)", "一番弱い組から(3から順に)"), ("枚数の多い組", "枚数の多い組から")]]),
    dict(id="oya", page=2, title="親の時は、出し方を1つに決め打ちしない",
         lead="「いつも弱い札から」「いつも強い札から」は、どちらも大きな損。真ん中の1枚札を先に、3や4は7・10で手放すまで待ちます。",
         base=FULL, items=[ef("親の時", k) for k in ("いつも枚数の多い組から", "いつも一番弱い札(組ごと)から", "いつも1枚札から(弱い順)", "いつも強い札から")]),
    dict(id="gyakusan", page=2, title="終わり方を先に決める",
         lead="「出せばだれにも返されない札」を数え、それ以外が1組だけになったら、返されない札から全部出して上がる。7か条の中でいちばん効きます。",
         base=RULE7, items=[s7("逆算をしない", "終わり方を考えない")]),
    dict(id="seki", page=2, title="席は「前の人が弱く、次の人が強い」が良い",
         lead="前の人(上家)=自分のすぐ前に出す人。次の人(下家)=自分のすぐ後に出す人。前が強いと、返しにくい札が回って来て順位が悪くなります。",
         base="6通りの並びの平均と比べた差(自分は7か条、ほかは強・中・弱が1人ずつ)", items=seats()),
    dict(id="kaesu", page=2, title="返せる札があれば返す。でも切り札は別",
         lead="ペアを崩してでも返す方が得。ただし、何でも出すのも、8・2・ジョーカーしか無い時に必ずパスするのも損です。",
         base=FULL, items=[ef("組", "組を絶対に崩さない"), ef("パス", "出せる札があれば必ず出す"), ef("パス", "8・2・ジョーカーしかなければ必ずパス")]),
    dict(id="kirifuda", page=2, title="8・2・ジョーカーは、すぐ出すのも持ち続けるのも損",
         lead="8と2は、ほかに返せる札が無い時に使う。ジョーカーは「このまま上がり切れる」と見えた時に使います。",
         base=FULL, items=[ef(c, k, f"{c}: {k}") for c, k in [
             ("8", "出せるならすぐ切る"), ("8", "残り5枚になるまで出さない"), ("2", "出せるならすぐ出す"), ("2", "残り3枚になるまで出さない"),
             ("ジョーカー", "出せるならすぐ出す"), ("ジョーカー", "残り3枚になるまで出さない"), ("スペ3", "返し用に残り4枚まで取っておく")]]),
    dict(id="kakumei", page=2, title="革命は「必ず」も「絶対しない」も損",
         lead="起こせる時に必ず起こすより、絶対に起こさない方が損が小さい。ジョーカー入りの革命まで起こすと損が増えます。起こすのは、残りの手札に弱い札がとても多い時です。",
         base=FULL, items=[ef("革命", "できる時は必ず起こす"), ef("革命", "ジョーカーなしの時だけ必ず起こす"), ef("革命", "絶対に起こさない")]),
    dict(id="kakumei2", page=2, title="4枚革命は、残りの手札で決まる",
         lead="革命に使う4枚を除いた残りで「3〜6の枚数 − Q〜2の枚数」を数えます。多いほど損が小さくなり、5以上でようやく五分です。",
         base="親の時に、革命を起こす手と、起こさない一番良い手の差(ジョーカーなしの4枚。革命できる場面1回あたり)",
         items=[row(f"差が{x['n']}枚" + ("以上" if x["n"] == "5" else "以下" if x["n"] == "-4" else ""), [x["d"]], [x["se"]]) for x in revo["nat"]]),
    dict(id="shibari", page=2, title="縛りは、同じ数字で選べるなら掛ける",
         lead="同じ数字の2枚から選べて、片方なら縛りになる時は、掛ける方が少し得。でも「縛るために札を選ぶ」と必ず決めるのは損です。",
         base="上の4つは「掛ける − 掛けない」の差。下の2つは打ち方をそう決めた時の差(相手は強い計算機)",
         items=[row(f"掛ける(同じマークのもっと強い札が手元に{x['n']}枚)", [x["d"]], [x["se"]]) for x in mid["lock"]]
         + [row(f"決め打ち: {k}", [eff["しばり", k]["d"][0]], [eff["しばり", k]["se"][0]]) for k in ("掛けられる時は必ず掛ける", "絶対に掛けない")]),
    dict(id="nana", page=4, title="7で渡すのは、1枚だけの弱い札",
         lead="ペアは崩しません。3のペアを崩して3を渡すより、1枚だけの5を渡します。何も渡さないのは大きな損です。",
         base=FULL, items=[ef("7", k) for k in ("1枚だけの弱い札から渡す", "一番弱い札を渡す", "何も渡さない", "一番強い札を渡す")]),
    dict(id="juu", page=4, title="10で捨てるのも、1枚だけの弱い札",
         lead="7渡しと同じ考え方です。捨てた札は全員に見えますが、減らす得の方が大きいという結果でした。",
         base=FULL, items=[ef("10", k) for k in ("1枚だけの弱い札から捨てる", "一番弱い札を捨てる", "何も捨てない")]),
    dict(id="itsu", page=4, title="7と10は、急がず、ためすぎず",
         lead="出せるたびにすぐ使うのも、残り5枚まで取っておくのも損です。",
         base=FULL, items=[ef(c, k, f"{c}: {k}") for c, k in [
             ("7", "残り5枚になるまで出さない"), ("7", "出せるならすぐ出して渡す"), ("10", "残り5枚になるまで出さない"), ("10", "出せるならすぐ出して捨てる")]]),
    dict(id="oboeru", page=4, title="覚える札は A・2・ジョーカー・♠3",
         lead="この4種類(革命中は3と4も)が何枚出たかだけ数えます。数えないと大きく損。全部の札を数えられるなら、もう少し良くなります。",
         base=RULE7 + "(元の7か条は4種類だけ数える)",
         items=[s7("逆算で札を全部数える", "全部の札を数える"), s7("逆算で札を数えない", "1枚も数えない")]),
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
