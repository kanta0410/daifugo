"""配る用の画像(1080×1350、1枚1テーマ)を docs/img/ に書き出す。数字は docs/data/定石.json から読む。
使い方: uv run --no-project python 作る画像.py"""

import html
import json
import pathlib
import tempfile

from 組み立て import DOCS, count_body, read, run_chrome

J = json.loads((DOCS / "data" / "定石.json").read_text(encoding="utf-8"))
G = {g["id"]: g for g in J["groups"]}
OPP = 1  # 相手は「中くらい」
CSS = """
html{color-scheme:light}body{width:1080px;height:1350px;overflow:hidden;font-size:32px;line-height:1.45;color:#1a1d1c;background:#fff;display:flex;flex-direction:column;padding:52px 64px 36px}
h1{font-size:56px;line-height:1.3;margin:0 0 16px;padding-bottom:20px;border-bottom:8px solid #1b6a4c}h2{font-size:34px;margin:20px 0 4px;color:#1b6a4c;line-height:1.35}p{margin:8px 0}
.key{display:flex;gap:16px;font-size:30px;margin:12px 0 4px}.key span{flex:1;border-radius:12px;padding:10px 18px;font-weight:700}.good{color:#1a62c4}.bad{color:#c42f28}.key .good{background:#e4eefb}.key .bad{background:#fbe9e7}
.r{margin:7px 0}.n{display:flex;justify-content:space-between;gap:20px;line-height:1.4}.v{font-weight:700;white-space:nowrap}.t{position:relative;height:22px;background:linear-gradient(#565d5a,#565d5a) 50% 0/3px 100% no-repeat,#eef1f0;margin-top:2px}.t i{position:absolute;top:2px;bottom:2px}
.t .good{background:#1a62c4;right:calc(50% + 2px)}.t .bad{background:#c42f28;left:calc(50% + 2px)}.t .no{background:#565d5a;left:calc(50% - 6px);width:12px}
.foot{margin:auto 0 0;font-size:25px;line-height:1.45;color:#565d5a;border-top:2px solid #d5dbd8;padding-top:14px}
.big{font-size:44px;font-weight:700;line-height:1.5}.cards{margin:6px 0}.cards .cd{font-size:56px;min-width:1.7em;border-width:4px;margin-right:14px}
table{border-collapse:collapse;width:100%}td{border-bottom:2px solid #d5dbd8;padding:9px 6px;vertical-align:top;line-height:1.4}td:first-child{font-weight:700;white-space:nowrap;color:#1b6a4c;padding-right:22px}
.seat{display:flex;align-items:center;gap:16px;margin:20px 0}.seat div{flex:1;text-align:center;border:4px solid #1b6a4c;border-radius:16px;padding:14px 6px;line-height:1.35}.seat .me{background:#1b6a4c;color:#fff}.seat b{display:block;font-size:42px}
"""
KEY = '<div class="key"><span class="good">青 − 順位が良くなる</span><span class="bad">赤 ＋ 順位が悪くなる</span></div>'
FOOT = "計算機どうしの対戦の結果。人どうしでは確かめていません。11バック・7渡し・10捨てあり、交換・階段・都落ちなしで計算。数字は平均順位の差(1位が一番良い)。"


COUNT = count_body()
CSS += read("局面の数.css").replace("height:20px", "height:30px") + ".cn{margin:20px 0}sup{font-size:.7em;line-height:0}"


def card(t):
    c = "cd h" if t[0] in "♥♦" else "cd j" if t == "Jo" else "cd"
    return f'<span class="{c}">{t}</span>'


def cards(s):
    return '<div class="cards">' + "".join(map(card, s.split())) + "</div>"


def bars(gid, pick=None, names=None, top=None):
    """top: 同じ画像の中で棒の長さをそろえる時の、いちばん長い値"""
    g = G[gid]
    rows = [r for i, r in enumerate(g["items"]) if pick is None or i in pick]
    val = [(r["n"], *(x[OPP] if len(x) > 1 else x[0] for x in (r["d"], r["se"]))) for r in rows]
    top, out = top or max(abs(d) for _, d, _ in val), ""
    for i, (n, d, se) in enumerate(val):
        no = abs(d) < 3 * se or abs(d) < 0.005
        c = "no" if no else "good" if d < 0 else "bad"
        w = "" if no else f' style="width:{abs(d) / top * 49:.1f}%"'
        s = ("−" if d < 0 else "＋") + f"{abs(d):.2f}位" + (" 差は不明" if no else "")
        out += f'<div class="r"><div class="n"><span>{html.escape(names[i] if names else n)}</span><span class="v {c}">{s}</span></div><div class="t"><i class="{c}"{w}></i></div></div>'
    return out


RULES = [
    ("勝ち方", "手札を早く出し切った人の勝ち。4人、1人13枚"),
    ("強さ", "3が弱く、2が強い。ジョーカーが最強"),
    ("出し方", "場と同じ形・同じ枚数で、もっと強い札"),
    ("形", "1枚 / 同じ数字を2枚以上 / 同じマークの続き3枚以上"),
    ("パス", "その場が流れるまで休み"),
    ("革命", "同じ数字4枚以上で、強さが逆"),
    ("8切り", "8だけの組で場が流れ、また自分から"),
    ("縛り", "マークが全部同じ札が続くと、そのマークだけ"),
    ("スペ3返し", "ジョーカー1枚には♠3で勝てる"),
    ("都落ち", "前の大富豪は、先に上がられたら最下位"),
    ("反則", "最後の組に 2・ジョーカー、8切り、♠3だけ はだめ。革命中は2ではなく3"),
    ("公式に無い", "11バック、7渡し、10捨て、5飛ばし、階段革命など。使う時は先に決める"),
]
PAGES = {
    "1_ルール": ("大富豪のルール 早わかり", "<table>" + "".join(f"<tr><td>{a}</td><td>{b}</td></tr>" for a, b in RULES) + "</table>",
              "日本大富豪連盟の公式ルール(2026年11月4日改訂)を元にした、非公式のまとめ。連盟が作った物・認めた物ではありません。"),
    "2_最初に出す札": ("最初に出すのは、真ん中の1枚札", cards("♠7 ♥9 ♣10") + '<p>7〜Jあたりで、1枚しか無い札から。3からでも、強い札からでもない。</p>' + KEY
                 + "<h2>いちばん良い1手と比べた差</h2>" + bars("saisho"), "全部赤なのは、いちばん良い1手と比べているため。短いほど良い。" + FOOT),
    "3_7渡しと10捨て": ("7と10では、1枚だけの弱い札", cards("♠3 ♥3 ♣5") + '<p class="big">手放すのは ♣5。3のペアは崩さない。</p>' + KEY
                   + "<h2>7で渡す札</h2>" + bars("nana", top=0.42) + "<h2>10で捨てる札</h2>" + bars("juu", top=0.42), "いちばん強い打ち方と比べた差。短いほど良い。" + FOOT),
    "4_席順": ("良い席は「前が弱く、次が強い」", '<div class="seat"><div><b>弱い人</b>自分の前に出す</div>→<div class="me"><b>自分</b></div>→<div><b>強い人</b>自分の次に出す</div></div>' + KEY
            + "<h2>6通りの並びの平均と比べた差</h2>" + bars("seki"), FOOT),
    "5_革命と縛り": ("革命は、残りが弱い札だらけの時", "<p>4枚革命に使う札を除いて、手元の「3〜6の枚数 − Q〜2の枚数」を数える。</p>" + KEY
                + "<h2>革命を起こした時の差</h2>" + bars("kakumei2", {2, 4, 6, 8, 9}, ["−2枚(強い札が多い)", "0枚(同じ)", "2枚", "4枚", "5枚以上(弱い札ばかり)"], 0.68)
                + "<h2>縛り: 同じ数字で選べるなら掛ける</h2>" + bars("shibari", {0, 1, 2}, [f"同じマークのもっと強い札が手元に{k}枚" for k in range(3)], 0.68), FOOT),
    "6_覚える札": ("覚える札は、この4種類だけでいい", cards("A 2 Jo ♠3") + "<p>何枚出たかを数える。革命中は、3と4も数える。</p>" + KEY + "<h2>4種類だけ数える時と比べた差</h2>" + bars("oboeru", top=0.52)
               + "<h2>数えて何をするか</h2><p>「出せばだれにも返されない札」が分かる。それ以外が1組だけになったら、返されない札から全部出して上がる。</p><h2>これをやらないと</h2>" + bars("gyakusan", top=0.52), FOOT),
    "7_何局面あるか": ("大富豪は何局面あるか", "<h2>途中の局面は、オセロより多く、チェスより少ない</h2>" + COUNT[COUNT.index('<div class="cn">'):COUNT.index("<h2>正確に")]
                 + "<h2>何を1局面と数えたか</h2><p>だれがどの札を持つか・出た札・場の札・革命・しばり・パス・番。1つでも違えば別の局面。</p>",
                 "4人、54枚を全部配る時。棒の長さはけた数。配り方は正確な数、途中の局面は「必ずこれより多い」数と「これより多くはならない」数。ほかのゲームの出典: Tromp(囲碁・チェス)、石井・田中 2024(将棋)、Takizawa 2023(オセロ)。数え方はゲームごとに違う。"),
}

if __name__ == "__main__":
    out = DOCS / "img"
    out.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for name, (title, body, foot) in PAGES.items():
            src = pathlib.Path(tmp) / "a.html"
            src.write_text(f'<!DOCTYPE html><html lang="ja"><meta charset="utf-8"><title>{title}</title><style>{read("共通.css")}{CSS}</style><body><h1>{title}</h1>{body}<p class="foot">{foot}</p></body></html>', encoding="utf-8")
            run_chrome("--window-size=1080,1350", "--force-device-scale-factor=1", "--blink-settings=preferredColorScheme=1", f"--screenshot={out / (name + '.png')}", src.as_uri())
            print(out / f"{name}.png")
