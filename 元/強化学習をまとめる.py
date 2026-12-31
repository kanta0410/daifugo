"""元/計算の結果/強化学習.json(2026-12-31 の強化学習から要る数字だけ写した物。網の重みは入れない)から、docs/data/強化学習.json を作る。数字は写すだけで、作らない。
使い方: uv run --no-project python 元/強化学習をまとめる.py [計算の元の 結果.json]
        場所を渡した時だけ、先に 元/計算の結果/強化学習.json を写し直す。

形は定石.json の groups と同じ。page: 足す4つ = "tasu"、一番強い計算機 = "saikyo"。
"""

import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
SRC = HERE / "計算の結果" / "強化学習.json"
OUT = HERE.parent / "docs" / "data" / "強化学習.json"
OLD, BEST, NEW = "net_6", "b_7", "学んだ網"
KEYS = ["返せるのにパスする率_残り10枚以上", "返せるのにパスする率_残り5枚以下", "ジョーカー_残り10枚以上で使う割合", "ジョーカー_使う時の自分の残り枚数", "8_使う時の自分の残り枚数", "組を崩す率_親"]

if len(sys.argv) > 1:
    r = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
    SRC.write_text(json.dumps(dict(日=r["日付"], 局=r["学習の量"]["長い"]["局"], 判定=r["最後の判定"]["表"], 七か条=r["60分の版との比べ"]["7か条"],
                                   傾向={k: {n: r["傾向"][n][k] for n in (NEW, OLD, BEST)} for k in KEYS},
                                   足す4つ=r["7か条に足す決まり"]["最後の4つ"], 失敗=r["7か条に足す決まり"]["失敗した1行の決まり"]), ensure_ascii=False, indent=1), encoding="utf-8")

R = json.loads(SRC.read_text(encoding="utf-8"))


def row(name, v):
    return dict(n=name, d=[round(v[0], 6)], se=[round(v[1], 4)], no=[abs(v[0]) < 3 * v[1]])


A = R["足す4つ"]
S = A["強い(net_6+逆算)"]
W = R["判定"][0]
one = S["1つずつ"]
NAME = {"1枚だけの弱い札が無いなら、7渡し・10捨てで3〜5の組を崩さない": "1: 3〜5の組を渡さない・捨てない", "弱い数が3種類以上あり、相手が全員4枚以上なら、2の2枚組で返さない": "2: 2の2枚組で返さない",
        "次の人が7枚以上なら、親で7の2枚組を出さない": "3: 7の2枚組から出さない", "自分が残り3枚以下で切り札があるなら、10捨てでQ以上を捨てない": "4: 10でQ以上を捨てない"}
tasu = dict(id="tasu", page="tasu", title="4つを足すと、どれだけ良くなるか", dec=3, aka="",
            lead=f"4つとも足すと、平均{-S['4つとも足す'][0]:.3f}位良くなります。100回で約3位ぶんの、小さな得です。相手が中くらいなら{-A['中くらい']['4つとも足す'][0]:.3f}位、弱いなら{-A['弱い']['4つとも足す'][0]:.3f}位。",
            base="計算機に入れてある、直す前の7か条に足した時の差(相手は、これまでの強い計算機3人)",
            items=[row("4つとも足す", S["4つとも足す"])] + [row(new, one[old]) for old, new in NAME.items()])
jun = dict(id="saikyo", page="saikyo", title="強さはどれくらいか", dec=3, aka="",
           lead=f"これまでの強い計算機3人を相手に、平均{W[NEW][0]:.3f}位。前の最強は{W['b_7+逆算'][0]:.3f}位、これまでの強い計算機は{W['net_6+逆算'][0]:.3f}位、7か条は{R['七か条'][0]:.3f}位です。4位になる割合は{W['四位率'][2]:.1%}から{W['四位率'][0]:.1%}へ減り、1位は{W['一位率'][2]:.1%}から{W['一位率'][0]:.1%}へ少し増えました。1位を増やすより、4位を避けて強くなりました。",
           base="これまでの強い計算機(2.500位)と比べた差。10万組の配り札を、4つの席で打った平均",
           items=[row("今回の、一番強い計算機", W["差_対net_6"]), row("前の最強", [W["b_7+逆算"][0] - W["net_6+逆算"][0], W["b_7+逆算"][1]]), row("7か条", [R["七か条"][0] - W["net_6+逆算"][0], R["七か条"][1]])])
F = {r["条"]: r["差"] for r in R["失敗"] if r["元"] == OLD}
G = {r["条"]: r["差"] for r in R["失敗"] if r["元"] == "7か条"}
BADS = {"返す・残り10枚以上: Q〜Aの2枚組は出さずパス": "序盤は、Q〜Aの2枚組で返さない", "残り10枚以上: ジョーカーを使わない": "序盤は、ジョーカーを使わない", "親・残り10枚以上: 5〜9から出す": "序盤は、いつも5〜9から出す"}
assert all(x[k][0] > 3 * x[k][1] for x in (F, G) for k in BADS)
bad = dict(id="gyaku", page="saikyo", title="まねして1行の決まりにすると、逆効果", dec=3, aka="",
           lead="傾向をそのまま「いつもこうする」と決めると、悪くなりました。7か条の人に足しても、3つとも悪くなります。一番強い計算機は、いつもではなく、場面で使い分けています。",
           base="これまでの強い計算機に、その決まりを1つだけ足した時の差。序盤=手札が10枚以上", items=[row(new, F[old]) for old, new in BADS.items()])
T = R["傾向"]


def line(name, key, f):
    return [name, f(T[key][OLD]), f(T[key][NEW])]


pc, mai = (lambda x: f"{int(x * 1000 + .5) / 10:.1f}%"), (lambda x: f"{x:.1f}枚")
table = [line("返せるのにパスする(手札10枚以上)", KEYS[0], pc), line("返せるのにパスする(手札5枚以下)", KEYS[1], pc), line("ジョーカーを使う時、手札が10枚以上ある割合", KEYS[2], pc),
         line("ジョーカーを使う時の手札", KEYS[3], mai), line("8を使う時の手札", KEYS[4], mai), line("自分から出す時に、組を崩す", KEYS[5], pc)]
OUT.write_text(json.dumps(dict(日=R["日"], 局=R["局"], groups=[tasu, jun, bad], table=table), ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
print(OUT.name, OUT.stat().st_size, "バイト")
