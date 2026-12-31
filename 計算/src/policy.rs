//! 作戦。受け取るのは View(手番の人に見える物)だけ
use crate::engine::*;

#[inline] fn cnt(h: u64, r: u8) -> u8 { ((h >> (4 * r)) & 15).count_ones() as u8 }
pub fn groups(h: u64) -> u8 { let mut g = 0; for r in 0..13 { if (h >> (4 * r)) & 15 != 0 { g += 1; } } g }
/// 手札の良さ(強い札ほど +)。rev は革命中か
pub fn quality(h: u64, rev: bool) -> f32 { let mut q = 0.0; for r in 0..13u8 { q += cnt(h, r) as f32 * (stren(r, rev) as f32 / 12.0 - 0.5); } q }

/// 見えない札 u の持ち主(最大 maxc 枚)の誰も上に出せないか(しばりは考えない控えめな判定)
pub fn ctrl(n: u8, rank: u8, inv: bool, u: u64, maxc: u8, ru: &Rules) -> bool {
    if (ru.eight && rank == R8) || maxc < n { return true; }
    if rank == JK { return n > 1 || !(ru.sp3 && u & 1 != 0); }
    let nj = (u >> 52).count_ones() as u8; if nj >= n { return false; }
    let s = stren(rank, inv);
    for r in 0..13u8 { if stren(r, inv) > s { let c = cnt(u, r); if c > 0 && c + nj >= n { return false; } } }
    true
}
fn inv_after(mv: &Mv, rev: bool, back: bool, ru: &Rules) -> (bool, bool) { let rv = rev ^ (ru.rev && mv.n >= 4); (rv, rv ^ back ^ (ru.back && mv.rank == RJ)) }

/// 親から、確実に上がり切れる順番があるか(相手がどんな手札でも)
fn sure(hand: u64, rev: bool, u: u64, maxc: u8, ru: &Rules, bud: &mut i32) -> bool {
    *bud -= 1; if *bud < 0 { return false; }
    let mut ms = Moves::new(); gen_play(hand, &PASS, 0, rev, ru, &mut ms);
    for m in ms.s() { if fin_now(hand, m, rev, ru) { return true; } }
    for m in ms.s() {
        let (rv, inv) = inv_after(m, rev, false, ru);
        if !ctrl(m.n, m.rank, inv, u, maxc, ru) { continue; }
        let h = hand & !m.cards; if h == 0 { continue; }
        if ru.exact && (m.rank == R7 && ru.seven || m.rank == R10 && ru.ten) { continue; }
        if sure(h, rv, u, maxc, ru, bud) { return true; }
        if ru.ten && m.rank == R10 { let mut x = h; while x != 0 { let c = x & x.wrapping_neg(); x ^= c; if sure(h & !c, rv, u, maxc, ru, bud) { return true; } } }
        if *bud < 0 { return false; }
    }
    false
}
/// この手で反則なしに上がれるか(7渡し・10捨てで残りを手放す形も含む)
#[inline] pub fn fin_now(hand: u64, m: &Mv, rev: bool, ru: &Rules) -> bool {
    let h = hand & !m.cards;
    (h == 0 || ((ru.seven && m.rank == R7 || ru.ten && m.rank == R10) && h.count_ones() as u8 <= m.n)) && !is_foul(m, rev, ru)
}
pub fn responders(v: &View) -> u8 { let mut m = 0; for q in 0..4 { if q != v.me as usize && (v.out | v.passed) >> q & 1 == 0 { m = m.max(v.cnt[q]); } } m }
pub fn maxc(v: &View) -> u8 { let mut m = 0; for q in 0..4 { if q != v.me as usize && v.out >> q & 1 == 0 { m = m.max(v.cnt[q]); } } m }

/// 終盤の逆算: 確実に上がり切れる手があれば返す
pub fn sure_win(v: &View, ms: &[Mv]) -> Option<usize> {
    let k = v.cnt[v.me as usize]; let u = v.unseen(); let mc = maxc(v);
    if v.phase != 0 {
        if v.rem >= k && !v.foulp { return ms.iter().position(|m| m.n > 0); }
        if k > 8 { return None; }
        let field_ok = v.cut || ctrl(v.field.n, v.field.rank, v.inv(), u, responders(v), &v.rules);
        if !field_ok { return None; }
        let mut b = 800;
        for (i, m) in ms.iter().enumerate() {
            if v.rules.exact && v.rem > 1 && m.n > 0 { continue; }
            let (u2, mc2) = if m.n > 0 && v.phase == 1 { (u | m.cards, mc + 1) } else { (u, mc) };
            if v.phase == 1 && m.n > 0 && !v.cut && !ctrl(v.field.n, v.field.rank, v.inv(), u2, responders(v) + 1, &v.rules) { continue; } // 渡した札で返される事がある
            if sure(v.hand & !m.cards, v.rev, u2, mc2, &v.rules, &mut b) { return Some(i); }
        }
        return None;
    }
    for (i, m) in ms.iter().enumerate() { if m.n > 0 && fin_now(v.hand, m, v.rev, &v.rules) { return Some(i); } }
    if k > 8 { return None; }
    let rs = responders(v); let mut b = 800;
    for (i, m) in ms.iter().enumerate() {
        if m.n == 0 { continue; }
        let h = v.hand & !m.cards; if h == 0 { continue; }
        let (rv, inv) = inv_after(m, v.rev, v.back, &v.rules);
        let cut = v.field.n == 1 && v.field.rank == JK;
        if !(cut || ctrl(m.n, m.rank, inv, u, rs, &v.rules)) { continue; }
        if v.rules.exact && (m.rank == R7 || m.rank == R10) { continue; }
        if sure(h, rv, u, mc, &v.rules, &mut b) { return Some(i); }
        if v.rules.ten && m.rank == R10 { let mut x = h; while x != 0 { let c = x & x.wrapping_neg(); x ^= c; if sure(h & !c, rv, u, mc, &v.rules, &mut b) { return Some(i); } } }
    }
    None
}

// ---------- 重みつきの作戦(名前のついた作戦と、進化計算で調整する作戦) ----------
pub const NF: usize = 29; pub const NG: usize = 10; pub const NW: usize = 2 * NF + NG;
pub const F_NAMES: [&str; NF] = ["強さ", "枚数", "組を崩す", "ジョーカーを使う", "8を使う", "2を使う", "K・Aを使う", "7で渡す枚数", "10で捨てる枚数", "J", "革命で良くなる分", "革命", "必ず親になれる", "親になれる×弱い組の残り", "しばり", "しばり×同じマークの残り", "スペ3返し", "相手の残り少×強さ", "相手の残り少×枚数", "組の数の減り", "上がり", "反則上がり", "残りが反則札だけ", "4枚組を崩す", "終盤×強さ", "終盤×親になれる", "パス", "パス×終盤", "場との強さの差"];

pub fn all_foul(h: u64, rev: bool, ru: &Rules) -> bool { // 残りが反則になる札だけ
    if !ru.foul || h == 0 { return false; }
    let bad = J_ALL | if ru.eight { 15 << 20 } else { 0 } | if rev { 15 } else { 15u64 << 48 } | if ru.sp3 && h.count_ones() == 1 { 1 } else { 0 };
    h & !bad == 0
}
pub fn phi(v: &View, m: &Mv, u: u64, rs: u8, danger: f32, f: &mut [f32; NF]) {
    *f = [0.0; NF];
    let h = v.hand & !m.cards; let hc = h.count_ones() as f32; let late = if hc <= 4.0 { 1.0 } else { 0.0 };
    if m.n == 0 { f[26] = 1.0; f[27] = late; return; }
    let (rv, inv) = inv_after(m, v.rev, v.back, &v.rules);
    let s = if m.rank == JK { 1.2 } else { stren(m.rank, v.inv()) as f32 / 12.0 };
    let c = ctrl(m.n, m.rank, inv, u, rs, &v.rules) || (v.field.n == 1 && v.field.rank == JK);
    f[0] = s; f[1] = m.n as f32 - 1.0;
    let left = if m.rank < 13 { cnt(h, m.rank) } else { 0 };
    f[2] = (left > 0) as u8 as f32; f[3] = m.jk as f32; f[4] = (m.rank == R8) as u8 as f32;
    let sb = if m.rank < 13 { stren(m.rank, v.rev) } else { 0 };
    f[5] = (sb == 12) as u8 as f32; f[6] = (sb == 10 || sb == 11) as u8 as f32;
    f[7] = if m.rank == R7 { (m.n as f32).min(hc) } else { 0.0 }; f[8] = if m.rank == R10 { (m.n as f32).min(hc) } else { 0.0 };
    f[9] = (m.rank == RJ) as u8 as f32;
    if rv != v.rev { f[10] = quality(h, rv) - quality(h, v.rev); f[11] = 1.0; }
    f[12] = c as u8 as f32;
    if c { let mut w = 0; for r in 0..13u8 { if cnt(h, r) > 0 && stren(r, rv) < 7 && r != R8 { w += 1; } } f[13] = w as f32 / 5.0; }
    if v.lock == 0 && v.field.n > 0 && v.field.jk == 0 && m.jk == 0 && v.field.suits == m.suits { f[14] = 1.0; let mut k = 0; for r in 0..13 { if (h >> (4 * r)) as u8 & 15 & m.suits == m.suits { k += 1; } } f[15] = k as f32 / 5.0; }
    f[16] = (v.field.rank == JK && v.field.n == 1) as u8 as f32;
    f[17] = danger * s; f[18] = danger * f[1];
    f[19] = groups(v.hand) as f32 - groups(h) as f32;
    f[20] = fin_now(v.hand, m, v.rev, &v.rules) as u8 as f32; f[21] = (h == 0 && f[20] == 0.0) as u8 as f32;
    f[22] = (h != 0 && f[20] == 0.0 && all_foul(h, rv, &v.rules)) as u8 as f32;
    if m.n < 4 && m.rank < 13 && cnt(v.hand, m.rank) + (v.hand >> 52).count_ones() as u8 >= 4 { f[23] = 1.0; }
    f[24] = late * s; f[25] = late * f[12];
    if v.field.n > 0 && m.rank < 13 { f[28] = s - stren(v.field.rank, v.inv()).min(12) as f32 / 12.0; }
}
/// 渡す・捨てる札の採点
pub fn psi(v: &View, m: &Mv, f: &mut [f32; NG]) {
    *f = [0.0; NG];
    if m.n == 0 { f[8] = 1.0; return; }
    let r = m.rank; let s = if r == JK { 1.0 } else { stren(r, v.rev) as f32 / 12.0 };
    f[0] = s; f[1] = (r == JK) as u8 as f32; f[2] = (r == R8) as u8 as f32; f[3] = (r < 13 && stren(r, v.rev) == 12) as u8 as f32;
    f[4] = (r < 13 && cnt(v.hand, r) == 1) as u8 as f32;
    f[5] = (v.phase == 1) as u8 as f32 * s; f[6] = if v.phase == 1 && v.cnt[v.target() as usize] <= 3 { s } else { 0.0 };
    f[7] = ((r == R7) || (r == R10)) as u8 as f32; f[9] = (m.cards == 1) as u8 as f32;
}
#[derive(Clone, Debug)]
pub struct Heur { pub w: [f32; NW], pub fin: bool }
impl Heur {
    pub fn scores(&self, v: &View, ms: &[Mv], sc: &mut [f32]) {
        if v.phase == 0 {
            let w = &self.w[if v.field.n == 0 { 0 } else { NF }..]; let u = v.unseen(); let rs = responders(v);
            let mut mn = 14; for q in 0..4 { if q != v.me as usize && v.out >> q & 1 == 0 { mn = mn.min(v.cnt[q]); } }
            let danger = if mn <= 3 { (4 - mn) as f32 / 3.0 } else { 0.0 };
            let mut f = [0.0; NF];
            for (i, m) in ms.iter().enumerate() { phi(v, m, u, rs, danger, &mut f); let mut s = 0.0; for k in 0..NF { s += w[k] * f[k]; } sc[i] = s; }
        } else { let w = &self.w[2 * NF..]; let mut f = [0.0; NG]; for (i, m) in ms.iter().enumerate() { psi(v, m, &mut f); let mut s = 0.0; for k in 0..NG { s += w[k] * f[k]; } sc[i] = s; } }
    }
    pub fn choose(&self, v: &View, ms: &[Mv]) -> usize { if self.fin { if let Some(i) = sure_win(v, ms) { return i; } } let mut sc = [0f32; 260]; self.scores(v, ms, &mut sc); argmax(&sc[..ms.len()]) }
}
#[inline] pub fn argmax(a: &[f32]) -> usize { let mut b = 0; for i in 1..a.len() { if a[i] > a[b] { b = i; } } b }

/// 名前のついた作戦(人が思いつく物)
pub fn named() -> Vec<(&'static str, Heur)> {
    let mk = |lead: &[(usize, f32)], fol: &[(usize, f32)], give: &[(usize, f32)], fin: bool| { let mut w = [0f32; NW]; for &(i, x) in lead { w[i] = x; } for &(i, x) in fol { w[NF + i] = x; } for &(i, x) in give { w[2 * NF + i] = x; } Heur { w, fin } };
    let gw: &[(usize, f32)] = &[(0, -10.0), (1, -20.0), (2, -5.0), (8, -9.0)];      // 弱い札から渡す・捨てる
    let gs: &[(usize, f32)] = &[(0, -10.0), (1, -20.0), (2, -5.0), (4, 5.0), (8, -14.0)]; // 1枚だけの札から
    let ok: [(usize, f32); 3] = [(20, 1000.0), (21, -1000.0), (22, -100.0)];
    let plus = |a: &[(usize, f32)]| { let mut v = a.to_vec(); v.extend_from_slice(&ok); v };
    let l_weak = plus(&[(0, -10.0), (1, 0.5), (3, -5.0)]);
    let f_weak = plus(&[(0, -10.0), (3, -2.0), (26, -50.0)]);
    let l_many = plus(&[(0, -10.0), (1, 6.0), (2, -3.0), (3, -5.0)]);
    let f_keep = plus(&[(0, -10.0), (3, -30.0), (4, -20.0), (5, -20.0), (2, -4.0), (26, -12.0), (27, -40.0)]);
    let f_take = plus(&[(0, -10.0), (3, -6.0), (4, -2.0), (5, -4.0), (2, -4.0), (12, 9.0), (13, 8.0), (26, -11.0), (27, -20.0)]);
    let mut l_rev = l_many.clone(); l_rev.push((11, 60.0)); l_rev.push((23, -30.0)); let mut f_rev = f_take.clone(); f_rev.push((11, 60.0)); f_rev.push((23, -30.0));
    let l_strong = plus(&[(0, 10.0), (1, 2.0), (3, -5.0)]);
    vec![
        ("弱い札から順に", mk(&l_weak, &f_weak, gw, false)),
        ("強い札から順に", mk(&l_strong, &f_weak, gw, false)),
        ("枚数の多い組から", mk(&l_many, &f_weak, gw, false)),
        ("8・2・ジョーカー温存", mk(&l_many, &f_keep, gw, false)),
        ("親を取りに行く", mk(&l_many, &f_take, gw, false)),
        ("革命狙い", mk(&l_rev, &f_rev, gw, false)),
        ("親取り+単騎を渡す", mk(&l_many, &f_take, gs, false)),
        ("親取り+終盤の逆算", mk(&l_many, &f_take, gs, true)),
    ]
}

// ---------- 小さな学習器(2層) ----------
pub const H1: usize = 64; pub const H2: usize = 32;
pub type Net = NetG<H1, H2>; pub type Big = NetG<256, 32>;
const O_HAND: usize = 0; const O_HJ: usize = 52; const O_SIZE: usize = 55; const O_GR: usize = 70; const O_SP: usize = 84; const O_UN: usize = 96; const O_UJ: usize = 148; const O_OPP: usize = 151; const O_FL: usize = 175; const O_FR: usize = 190; const O_FN: usize = 204; const O_MR: usize = 210; const O_MRF: usize = 224; const O_MN: usize = 238; const O_MF: usize = 245; const O_GV: usize = 270; const O_LK: usize = 298;
pub const NI: usize = 312;
#[derive(Clone)] pub struct Feat { pub i: [u16; 72], pub n: usize }
impl Feat { #[inline] fn p(&mut self, i: usize) { self.i[self.n] = i as u16; self.n += 1; } #[inline] fn b(&mut self, c: bool, i: usize) { if c { self.p(i) } } }
pub struct Ctx { u: u64, rs: u8 }
impl Ctx { pub fn new(v: &View) -> Ctx { Ctx { u: v.unseen(), rs: responders(v) } } }
/// 特徴の番号を並べる(全部 0/1)
pub fn feats(v: &View, c: &Ctx, m: &Mv) -> Feat {
    let mut f = Feat { i: [0; 72], n: 0 };
    let h = v.hand & !m.cards; let play = v.phase == 0 && m.n > 0;
    let (rv, inv) = if play { inv_after(m, v.rev, v.back, &v.rules) } else { (v.rev, v.inv()) };
    let mut g = 0;
    for r in 0..13u8 { let k = cnt(h, r) as usize; if k > 0 { g += 1; f.p(O_HAND + stren(r, rv) as usize * 4 + k - 1); } let k = cnt(c.u, r) as usize; if k > 0 { f.p(O_UN + stren(r, rv) as usize * 4 + k - 1); } }
    f.p(O_HJ + (h >> 52).count_ones() as usize); f.p(O_UJ + (c.u >> 52).count_ones() as usize);
    f.p(O_SIZE + (h.count_ones() as usize).min(14)); f.p(O_GR + g);
    for (k, r) in [R7, R8, R10, RJ].iter().enumerate() { let n = cnt(h, *r) as usize; if n > 0 { f.p(O_SP + k * 3 + n.min(3) - 1); } }
    for d in 1..4usize { let q = (v.me as usize + d) & 3; let b = match v.cnt[q] { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5..=6 => 5, 7..=9 => 6, _ => 7 }; f.p(O_OPP + (d - 1) * 8 + b); f.b(v.passed >> q & 1 == 1, O_FL + d - 1); f.b(v.field.n > 0 && v.last as usize == q, O_FL + 2 + d); }
    f.b(rv, O_FL + 6); f.b(v.back, O_FL + 7); f.b(v.lock != 0, O_FL + 8); f.p(O_FL + 9 + v.phase as usize); f.b(h & 1 != 0, O_FL + 12); f.b(c.u & 1 != 0, O_FL + 13); f.b(v.rem > 1, O_FL + 14);
    if v.phase == 0 && v.field.n > 0 { f.p(O_FR + if v.field.rank == JK { 13 } else { stren(v.field.rank, v.inv()) as usize }); f.p(O_FN + v.field.n.min(5) as usize); } else { f.p(O_FN) }
    if v.phase != 0 { let t = v.phase as usize - 1; if m.n == 0 { f.p(O_MF); } else { f.p(O_GV + t * 14 + if m.rank == JK { 13 } else { stren(m.rank, rv) as usize }); f.b(m.rank < 13 && cnt(v.hand, m.rank) == 1, O_MF + 1); f.b(all_foul(h, rv, &v.rules), O_MF + 2); f.b(v.rem as u32 > h.count_ones() || h == 0, O_MF + 3); } return f; }
    if m.n == 0 { f.p(O_MF + 4); return f; }
    let sr = if m.rank == JK { 13 } else { stren(m.rank, v.inv()) as usize };
    f.p(if v.field.n == 0 { O_MR } else { O_MRF } + sr); f.p(O_MN + m.n as usize - 1);
    f.b(m.jk == 1, O_MF + 5); f.b(m.jk == 2, O_MF + 6);
    let ct = ctrl(m.n, m.rank, inv, c.u, c.rs, &v.rules) || (v.field.n == 1 && v.field.rank == JK);
    f.b(ct, O_MF + 7); f.b(rv != v.rev, O_MF + 8); f.b(m.rank == R8, O_MF + 9); f.b(m.rank == R7, O_MF + 10); f.b(m.rank == R10, O_MF + 11); f.b(m.rank == RJ, O_MF + 12);
    f.b(m.rank < 13 && cnt(h, m.rank) > 0, O_MF + 13);
    let fin = fin_now(v.hand, m, v.rev, &v.rules); f.b(fin, O_MF + 14); f.b(h == 0 && !fin, O_MF + 15); f.b(!fin && h != 0 && all_foul(h, rv, &v.rules), O_MF + 16);
    f.b(m.cards & 1 != 0, O_MF + 17); f.b(!ct && c.rs <= 3, O_MF + 18);
    let mklock = v.lock == 0 && v.field.n > 0 && v.field.jk == 0 && m.jk == 0 && v.field.suits == m.suits;
    if mklock || v.lock != 0 { let ls = if mklock { m.suits } else { v.lock }; let mut k = 0; let mut mine = -1i32; let mut opp = -1i32;
        for r in 0..13u8 { let s = stren(r, inv) as i32; if (h >> (4 * r)) as u8 & ls == ls { k += 1; mine = mine.max(s); } if (c.u >> (4 * r)) as u8 & ls == ls { opp = opp.max(s); } }
        f.b(mklock, O_LK); f.p(O_LK + 1 + (k as usize).min(4)); f.b(mine > opp, O_LK + 6); f.b(mklock && mine > opp, O_LK + 7); f.b(opp <= stren(m.rank, inv) as i32, O_LK + 8); }
    f
}
#[derive(Clone)]
pub struct NetG<const A: usize, const B: usize> { pub w1: Vec<[f32; A]>, pub b1: [f32; A], pub w2: Vec<[f32; A]>, pub b2: [f32; B], pub w3: [f32; B] }
impl<const A: usize, const B: usize> NetG<A, B> {
    pub fn zero() -> Self { NetG { w1: vec![[0.0; A]; NI], b1: [0.0; A], w2: vec![[0.0; A]; B], b2: [0.0; B], w3: [0.0; B] } }
    pub fn init(seed: u64) -> Self { let mut r = Rng::new(seed); let mut n = Self::zero(); for c in n.w1.iter_mut() { for x in c.iter_mut() { *x = r.gauss() as f32 * 0.12; } } for c in n.w2.iter_mut() { for x in c.iter_mut() { *x = r.gauss() as f32 * 0.17; } } for x in n.w3.iter_mut() { *x = r.gauss() as f32 * 0.1; } n }
    #[inline] pub fn fwd(&self, f: &Feat, x: &mut [f32; A], y: &mut [f32; B]) -> f32 {
        *x = self.b1; for &i in &f.i[..f.n] { let c = &self.w1[i as usize]; for k in 0..A { x[k] += c[k]; } }
        for k in 0..A { x[k] = x[k].max(0.0); }
        let mut o = 0.0;
        for j in 0..B { let w = &self.w2[j]; let mut s = [0f32; 8]; for k in (0..A).step_by(8) { for t in 0..8 { s[t] += w[k + t] * x[k + t]; } } y[j] = (self.b2[j] + s.iter().sum::<f32>()).max(0.0); o += self.w3[j] * y[j]; }
        o
    }
    pub fn scores(&self, v: &View, ms: &[Mv], sc: &mut [f32]) { let c = Ctx::new(v); let mut x = [0.0; A]; let mut y = [0.0; B]; for (i, m) in ms.iter().enumerate() { sc[i] = self.fwd(&feats(v, &c, m), &mut x, &mut y); } }
    pub fn choose(&self, v: &View, ms: &[Mv]) -> usize { let mut sc = [0f32; 260]; self.scores(v, ms, &mut sc); argmax(&sc[..ms.len()]) }
    pub fn flat(&self) -> Vec<f32> { let mut v = vec![]; for c in &self.w1 { v.extend(c); } v.extend(self.b1); for c in &self.w2 { v.extend(c); } v.extend(self.b2); v.extend(self.w3); v }
    pub fn from_flat(a: &[f32]) -> Self { let mut n = Self::zero(); let mut k = 0; let mut t = |d: &mut [f32]| { d.copy_from_slice(&a[k..k + d.len()]); k += d.len(); }; for c in n.w1.iter_mut() { t(c) } t(&mut n.b1); for c in n.w2.iter_mut() { t(c) } t(&mut n.b2); t(&mut n.w3); n }
}

// ---------- 先読み(見えない札をくじで仮定して最後まで打つ) ----------
#[derive(Clone, Copy)]
pub enum Base<'a> { H(&'a Heur), N(&'a Net) }
impl<'a> Base<'a> {
    #[inline] pub fn scores(&self, v: &View, ms: &[Mv], sc: &mut [f32]) { match self { Base::H(h) => h.scores(v, ms, sc), Base::N(n) => n.scores(v, ms, sc) } }
    #[inline] pub fn choose(&self, v: &View, ms: &[Mv]) -> usize { match self { Base::H(h) => h.choose(v, ms), Base::N(n) => n.choose(v, ms) } }
}
pub fn rollout(s: &mut State, me: usize, b: &Base) -> u8 {
    let mut ms = Moves::new();
    while s.out >> me & 1 == 0 && !s.done() { let v = s.view(); v.moves(&mut ms); let i = if ms.n == 1 { 0 } else { b.choose(&v, ms.s()) }; let m = ms.a[i]; s.apply(&m); }
    s.place[me]
}
pub struct Mc<'a> { pub base: Base<'a>, pub worlds: usize, pub topk: usize, pub fin: bool, pub extra: usize, pub big: Option<&'a Big> }
/// 候補ごとの平均順位。同じ仮の配り札で比べる。戻り値 (番号, 平均順位, 仮定の数)
pub fn mc_q(v: &View, ms: &[Mv], mc: &Mc, rng: &mut Rng, halve: bool) -> Vec<(usize, f64, usize)> {
    let mut sc = [0f32; 260]; match mc.big { Some(b) => b.scores(v, ms, &mut sc), None => mc.base.scores(v, ms, &mut sc) }
    let mut c: Vec<usize> = (0..ms.len()).collect(); c.sort_by(|&a, &b| sc[b].partial_cmp(&sc[a]).unwrap());
    c.dedup_by(|a, b| sc[*a] == sc[*b]); for e in 0..mc.extra { let i = mc.topk + e; if i < c.len() { let j = i + rng.below(c.len() - i); c.swap(i, j); } } c.truncate(mc.topk + mc.extra);
    let mut sum = vec![0f64; c.len()]; let mut n = vec![0usize; c.len()]; let mut alive: Vec<usize> = (0..c.len()).collect();
    if c.len() > 1 {
        let rounds = if halve { let mut r = 1; let mut k = c.len(); while k > 2 { k = (k + 1) / 2; r += 1; } r } else { 1 };
        for r in 0..rounds {
            let w = if halve { (mc.worlds * c.len() / rounds / alive.len()).max(4) } else { mc.worlds };
            for _ in 0..w { let d = v.determinize(rng); for &a in &alive { let mut s = d; s.apply(&ms[c[a]]); sum[a] += rollout(&mut s, v.me as usize, &mc.base) as f64; n[a] += 1; } }
            if r + 1 < rounds { alive.sort_by(|&a, &b| (sum[a] / n[a] as f64).partial_cmp(&(sum[b] / n[b] as f64)).unwrap()); alive.truncate((alive.len() + 1) / 2); }
        }
    }
    let mut out: Vec<_> = (0..c.len()).map(|a| (c[a], sum[a] / n[a].max(1) as f64, n[a])).collect();
    let mx = out.iter().map(|x| x.2).max().unwrap();
    out.sort_by(|a, b| (b.2 == mx).cmp(&(a.2 == mx)).then(a.1.partial_cmp(&b.1).unwrap())); out
}
impl<'a> Mc<'a> { pub fn choose(&self, v: &View, ms: &[Mv], rng: &mut Rng) -> usize { if self.fin { if let Some(i) = sure_win(v, ms) { return i; } } mc_q(v, ms, self, rng, true)[0].0 } }

pub enum Pol<'a> { Rand, H(&'a Heur), N(&'a Net, bool), M(Mc<'a>), F(Box<dyn Fn(&View, &[Mv], &mut Rng) -> usize + Sync + 'a>) }
impl<'a> Pol<'a> {
    pub fn choose(&self, v: &View, ms: &[Mv], rng: &mut Rng) -> usize {
        if ms.len() == 1 { return 0; }
        match self { Pol::Rand => rng.below(ms.len()), Pol::H(h) => h.choose(v, ms), Pol::N(n, f) => { if *f { if let Some(i) = sure_win(v, ms) { return i; } } n.choose(v, ms) } Pol::M(m) => m.choose(v, ms, rng), Pol::F(f) => f(v, ms, rng) }
    }
}
pub fn play(mut s: State, ps: [&Pol; 4], rng: &mut Rng) -> State {
    let mut ms = Moves::new();
    while !s.done() { let v = s.view(); v.moves(&mut ms); let i = ps[s.turn as usize].choose(&v, ms.s(), rng); let m = ms.a[i]; s.apply(&m); }
    s
}

