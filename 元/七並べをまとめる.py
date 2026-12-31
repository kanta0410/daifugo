"""元/計算の結果/七並べ.json(2026-12-31 の七並べの計算から要る所だけ写した物)から、docs/data/七並べ.json を作る。数字は写すだけで、作らない。
使い方: uv run --no-project python 元/七並べをまとめる.py [計算の元の 結果.json]
        場所を渡した時だけ、先に 元/計算の結果/七並べ.json を写し直す。

形: cond["人数_逆出し_引き取り_相手"].groups に、[id, 見出し, 答え, 説明, [[名前, 差, 誤差, 差なしなら1], …]] を入れる。
同じ文が何度も出るので、文は text にまとめ、番号で指す(画面の側で、定石.json の groups と同じ形へ戻す)。
逆出し 0=なし 1=あり、引き取り 0=必ず 1=自由、相手 0=出せるなら必ず出す人 1=強い人。
"""

import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
SRC = HERE / "計算の結果" / "七並べ.json"
OUT = HERE.parent / "docs" / "data" / "七並べ.json"


def dump(path, x):
    path.write_text(json.dumps(x, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")


if len(sys.argv) > 1:
    r = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
    dump(SRC, dict(日=r["日"], 試合数=r["回数"]["記録に残る試合数"], 決まり=r["覚える決まり"], 例外=r["決まりの例外"],
                   割合={f'{t["人数"]}_{int("逆出しあり" in t["場"])}_{int("自由" in t["場"])}': [t["取れた割合_ふつう"], t["取れた割合_強い"]] for t in r["表"]},
                   項目={i["id"]: [[o["名前"], o["差"], o["差の誤差"], o.get("差あり")] for o in i["選択肢"]] for i in r["項目"]}))

R = json.loads(SRC.read_text(encoding="utf-8"))
Q = R["項目"]
SAME = "5つの決まりどおりの打ち方から、その1か所だけを変えた時の差"
ONLY = "強い人どうしの対戦だけで調べたので、相手を切り替えても同じ数字です"


def row(name, o):
    # 差あり = 差が誤差の3倍以上で、0.01位以上。元の記録に印が無い項目は、同じ線をここで当てる
    ari = o[3] if o[3] is not None else abs(o[1]) >= 3 * o[2] and abs(o[1]) >= .01
    return dict(n=name, d=[o[1]], se=[o[2]], no=[not ari])


def grp(gid, title, lead, base, items):
    return dict(id="s_" + gid, title=title, lead=lead, base=base, items=items)


def pick(key, names):
    m = {o[0]: o for o in Q[key]}
    return [row(new, m[old]) for old, new in names.items() if old in m]


def stop(n, rev, free, opp):
    """絶対に止めない打ち方 − 止めてよい打ち方。2人の時は基準が別の打ち方なので、引き算で出す"""
    m = {o[0]: o for o in Q[f"止める_{opp}_{n}_{rev}_{free}"]}
    a, b = m["絶対に止めない中で一番良い打ち方"], m["止めてよい中で一番良い打ち方"]
    d, se = round(a[1] - b[1], 4), round((a[2] ** 2 + b[2] ** 2) ** .5, 4)
    return ["", d, se, abs(d) >= 3 * se and abs(d) >= .01]


def cond(n, rev, free, k):
    opp, c, G = ("ふつ", "強い")[k], f"{n}_{rev}_{free}", []
    s = stop(n, rev, free, opp)
    late = {o[0]: o for o in Q[f"パスの時_{opp}_{c}"]}["パスは出せない時だけ"]
    items = [row("絶対に止めない(出せるなら必ず出す)", s)]
    if n > 2:
        items += pick(f"パスの回数_{opp}_{c}", {"出せるのにパスは1回まで": "止めるのは1回まで", "出せるのにパスは2回まで": "止めるのは2回まで"})
    G.append(grp("tomeru", "出せる札があっても、止めると得か", f"得。絶対に止めない人は、平均順位が{s[1]:.2f}悪くなる。" + ("ただし、この場では得はとても小さい。" if s[1] < .1 else ""),
                 "0は、止めてよい中で一番良い打ち方" + ("" if n > 2 else "。2人の時は、止める回数ごとには調べていません"), items))
    z = f"止める札_{c}"
    none = pick(z, {f"{x}:先に自分の札が1枚も無い": f"{x}:先に自分の札が無い" for x in ("6・8", "5・9", "4・10", "3・J", "2・Q", "A・K")})
    own = pick(z, {f"{x}:次の札が自分にある": f"{x}:次の札が自分にある" for x in ("6・8", "5・9", "4・10", "3・J", "2・Q")})
    far = [r["n"].split(":")[0] for r in none if r["d"][0] < 0 and not r["no"][0]]
    G.append(grp("fuda", "どの札を止めるか", f"先に自分の札が1枚も無い札。6・8 を出すと、パスより{none[0]['d'][0]:.2f}悪い。" + (f"この場では {'、'.join(far)} は、出した方が良い。" if far else "A や K に近い札ほど、止める得は小さい。" if len(none) > 2 else "この場では、ほかの札は場面が少なく、比べられませんでした。"),
                 "0はパスした時。赤は「出すと悪い」なので止める札、青は「出した方が良い」札。" + ONLY, none + own))
    a = [row(o[0].replace("(自分は0枚)", ""), o) for o in Q[f"先の人の札_{c}"]]
    d = [r["d"][0] for r in a]
    G.append(grp("saki", "先に人の札が何枚あると、止める得が大きいか",
                 "この場では、比べられる枚数が1つしかありませんでした。" if len(a) < 2 else f"人の札が多く残る所ほど、止める得が大きい({a[0]['n'][6:]}で{d[0]:+.2f}、{a[-1]['n'][6:]}で{d[-1]:+.2f})。".replace("-", "−").replace("+", "＋"),
                 "0はパスした時。その札より先に、自分の札が1枚も無い時の数字。" + ONLY, a))
    G.append(grp("pass", "パス3回は、いつ使うか",
                 f"この場は例外。早く使い切るより、出せない時まで取っておく方が{-late[1]:.2f}良い。" if late[1] < -.05 else "この場では、早く使っても取っておいても、ほとんど同じ。" if late[1] < .05 else f"最初の3回の番で使い切る。出せない時まで取っておくと{late[1]:.2f}悪い。",
                 SAME, pick(f"パスの時_{opp}_{c}", {"パスは出せない時だけ": "出せない時まで取っておく", "止める札しか無い時だけパス(先に自分の列を出す)": "止めたい札しか無い時だけ使う"})))
    m = {o[0]: o for o in Q[f"Jの時_{opp}_{c}"]}
    soon = m["Jはパスの後すぐ使う"]
    G.append(grp("jtoki", "ジョーカーは、いつ使うか", f"パスを使い切った後、止めたい札しか出せない番で使う。出せる札が無くなるまで持つと{m['Jは出せる札が無い時だけ'][1]:.2f}悪い。" + (f"この場では、パスの後すぐ使うと、さらに{-soon[1]:.2f}良い。" if soon[3] and soon[1] < 0 else ""),
                 SAME, pick(f"Jの時_{opp}_{c}", {"Jは出せる札が無い時だけ": "出せる札が無くなるまで持つ", "Jはパスより先にすぐ使う": "パスより先に使う", "Jはパスの後すぐ使う": "パスの後すぐ使う", "残り2枚以下の人が出てもJを急がない": "残り2枚以下の人が出ても急がない"})))
    j = pick(f"Jの時_{opp}_{c}", {"Jの置き場所を選ばない": "置く所を選ばない", "Jを自分の札が先に無い所へ置く": "先に自分の札が無い所へ置く"})
    G.append(grp("jbasho", "ジョーカーは、どこに置くか", f"次の札が自分にある所。無ければ、奥に自分の札がある所。先に自分の札が無い所へ置くと{j[1]['d'][0]:.2f}悪い。", SAME, j))
    if free:
        h = pick(f"引き取り_{opp}_{c}", {"Jを引き取らない": "引き取らない", "Jはパスが無い時だけ引き取る": "パスが無い時だけ引き取る"})
        G.append(grp("hiki", "ジョーカーを、引き取るか", f"取る。取らないと{h[0]['d'][0]:.2f}悪い。取らないのは、最後の1枚を出された時だけ。", SAME, h))
    else:
        G.append(dict(id="s_hiki", title="ジョーカーを、引き取るか", lead="「必ず引き取る」決まりなので、選べません。「自由」に切り替えると数字が出ます。"))
    f = pick(f"札の順_{opp}_{c}", {"札は点を見ずに出す": "点を見ずに出す", "札の点=自分の札の数だけ": "自分の札の数だけを見る", "札の点=人の札の少なさだけ": "人の札の少なさだけを見る"})
    G.append(grp("jun", "札を出す順", f"決まり2の点が高い順。点を見ずに出すと{f[0]['d'][0]:.2f}悪い。", SAME, f))
    G.append(grp("nin", "人数が変わると、止める得はどうなるか", "2〜6人のどれでも、止めない方が悪い。" + ("5人と6人では、得が小さくなる。" if rev and not k else ""), "絶対に止めない打ち方の損。0は、止めてよい中で一番良い打ち方。逆出し・引き取り・相手は、上で選んだ物",
                 [row(f"{x}人" + ("(選んだ人数)" if x == n else ""), stop(x, rev, free, opp)) for x in range(2, 7)]))
    if n > 2:
        w = [row(o[0], o) for o in Q[f"決まりが変わると_{c}"] if o[1]]
        x = max(r["d"][0] for r in w)
        G.append(grp("kimari", "別の決まり用の打ち方を持ち込むと", f"いちばん合わない物でも{x:.2f}悪いだけ。骨組みは同じでよい。", "0は、この決まり用に機械が探した打ち方。" + ONLY, w))
    else:
        G.append(dict(id="s_kimari", title="別の決まり用の打ち方を持ち込むと", lead="2人の時は、調べていません。"))
    p = R["割合"][c][k]
    note = "この場では、5つの決まりのままでは得になりません。上の例外を使います。" if p is None else f"機械が見つけた得のうち、5つの決まりだけで取れるのは{p:.0f}%。" + ("" if p >= 80 else "目標の80%に届いていません。")
    return dict(note=note, rei=late[1] < -.05, groups=G)


TEXT = {}


def ref(s):
    return TEXT.setdefault(s, len(TEXT))


def pack(c):
    c["groups"] = [[g["id"], ref(g["title"]), ref(g["lead"]), ref(g.get("base", "")), [[ref(x["n"]), x["d"][0], x["se"][0], int(x["no"][0])] for x in g.get("items", [])]] for g in c["groups"]]
    return c


C = {f"{n}_{a}_{b}_{k}": pack(cond(n, a, b, k)) for n in range(2, 7) for a in (0, 1) for b in (0, 1) for k in (0, 1)}
dump(OUT, dict(日=R["日"], 試合数=R["試合数"], rules=[s.replace("-", "−") for s in R["決まり"]], rei=R["例外"], text=list(TEXT), cond=C))
print(OUT.name, OUT.stat().st_size, "バイト", len(C), "通り")
