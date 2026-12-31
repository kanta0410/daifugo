"""大富豪の局面の数を、式どおりに整数で数えて docs/data/局面.json に書く。
使い方: uv run --no-project python 元/局面を数える.py"""

import json
import pathlib
from math import comb, factorial as f, log10, prod

F = f(54)
# 配り方。54枚を4人へ(14枚の人が2人、13枚の人が2人)
deal_fixed = F // (f(14) ** 2 * f(13) ** 2)
deal_all = deal_fixed * comb(4, 2)
# 連盟の公式ルールと同じ「13枚ずつ、2枚は伏せる」
deal_official = F // (f(13) ** 4 * f(2))
hand13, hand14 = comb(54, 13), comb(54, 14)


def by_number(n: int) -> int:
    """マークを区別しない時の手札の数。13種類が4枚ずつ、ジョーカー2枚"""
    p = [1]
    for m in [4] * 13 + [2]:
        q = [0] * (len(p) + m)
        for i, x in enumerate(p):
            for j in range(m + 1):
                q[i + j] += x
        p = q
    return p[n]


# 下の線: 場が空・革命なし・4人とも1〜11枚・出た札16枚以上の分け方は、全部作れる(計算/src/main.rs の reach)。番は4通り
low = 4 * sum(
    F // (prod(map(f, n)) * f(54 - sum(n)))
    for n in ((a, b, c, d) for a in range(1, 12) for b in range(1, 12) for c in range(1, 12) for d in range(1, 12))
    if 54 - sum(n) >= 16
)

# 上の線: 札1枚ごとの居場所は5通り(4人の手札か、出た札)。場の札は「出た札」の中にある
#   場が空: 番4 × 革命2
#   場に組がある: 出した人4 × 革命2 × 11バック2 × しばり × (番の人3 × ほかの2人がパスか4 + 7・10の途中の段)
high_x = 8 * 5**54
for rank in range(13):
    for s in range(1, 16):
        for j in range(3):
            k = s.bit_count()
            n = k + j
            # しばりは無しか、場の組のマークを全部含む n 種類のマーク
            lock = 1 + (comb(4 - k, n - k) if n <= 4 else 0)
            stage = 8 * n if rank in (4, 7) else 0  # 渡す・捨てる残り回数 × パスした人
            high_x += comb(2, j) * 5 ** (54 - n) * 4 * 2 * 2 * lock * (12 + stage)
for j in (1, 2):
    high_x += comb(2, j) * 5 ** (54 - j) * 4 * 2 * 2 * (1 + comb(4, j)) * 12

out = {
    "配り方": {"席を区別": str(deal_all), "14枚の席を決めた時": str(deal_fixed), "公式13枚ずつ": str(deal_official)},
    "手札": {"13枚": hand13, "14枚": hand14, "13枚_数字だけ": by_number(13), "14枚_数字だけ": by_number(14)},
    "途中": {"下": str(low), "上": str(high_x)},
    "log10": {"配り方": log10(deal_all), "途中_下": log10(low), "途中_上": log10(high_x)},
}
p = pathlib.Path(__file__).resolve().parent.parent / "docs" / "data" / "局面.json"
p.write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8", newline="\n")
print(json.dumps(out, ensure_ascii=False, indent=1))
