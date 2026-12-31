//! 最善手の道具の中身。画面(WASM)と検査(check)が同じ物を使う
use crate::{engine::*, policy::*};
pub const TOP: usize = 10;
pub static SMALL: &[u8] = include_bytes!("../網_小.bin");
pub fn floats(b: &[u8]) -> Vec<f32> { b.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect() }

/// 画面で分かっている物だけ。席は 0=自分、1=次、2=向かい、3=前
#[derive(Clone, Copy, Debug)]
pub struct Input { pub hand: u64, pub seen: u64, pub field: u64, pub suits_known: bool, pub lock: u8, pub rev: bool, pub back: bool, pub cnt: [u8; 4], pub phase: u8, pub rem: u8, pub passed: u8, pub last: u8, pub known1: u64, pub rules: Rules }

/// 相手の残り枚数を入れていない時の見積もり(3人に同じくらいずつ。自分より2枚多い所まで)
pub fn est(h: u32, used: u32, out: u32) -> [u8; 3] {
    let on: Vec<usize> = (0..3).filter(|&d| out >> d & 1 == 0).collect(); if on.is_empty() { return [0; 3]; }
    let room = 54u32.saturating_sub(h + used); let mut c = [0u8; 3];
    for i in 0..room.min(on.len() as u32 * (h + 2)) { c[on[i as usize % on.len()]] += 1; } c
}
/// 局面と、どこにあるか分からない札の数。札の数が合わなければ None
pub fn view(i: &Input) -> Option<(View, usize)> {
    let field = if i.field == 0 { PASS } else { let mut f = mv_of(i.field); if !i.suits_known { f.suits = 0; } f };
    let seen = (i.seen | i.field) & !i.hand; let mut out = 0u8; let mut place = [0; 4]; let mut top = 1;
    for q in 0..4 { if i.cnt[q] == 0 { out |= 1 << q; place[q] = top; top += 1; } }
    let tot = i.cnt.iter().map(|&x| x as u32).sum::<u32>() + seen.count_ones() + 54 - i.rules.deck().count_ones();
    if tot > 54 || i.hand == 0 || i.cnt[0] as u32 != i.hand.count_ones() || out.count_ones() > 2 { return None; }
    let last = if i.phase > 0 || field.n == 0 { 0 } else if i.last > 0 { i.last } else { (1..4u8).rev().find(|&q| (out | i.passed) >> q & 1 == 0).unwrap_or(3) };
    let passed = if field.n == 0 { 0 } else { i.passed & !(1 << last) & !1 };
    let mut known = [0u64; 4]; if let Some(t) = (1..4).find(|&q| i.cnt[q] > 0) { let k = i.known1 & !seen & !i.hand; if k.count_ones() <= i.cnt[t] as u32 { known[t] = k; } }
    let fp = i.phase > 0 && is_foul(&field, i.rev ^ (i.rules.rev && field.n >= 4), &i.rules);
    Some((View { me: 0, hand: i.hand, cnt: i.cnt, seen, known, known_by: [0; 4], field, lock: i.lock, rev: i.rev, back: i.back, passed, out, last, place, top, bot: 4, phase: i.phase, rem: i.rem, cut: false, foulp: fp, fouled: 0, rules: i.rules }, (54 - tot) as usize))
}
pub struct Search { pub v: View, pub ms: Vec<Mv>, pub sure: bool, miss: usize, rng: Rng, pub alive: Vec<bool>, pub n: Vec<f64>, pub sum: Vec<f64>, pub first: Vec<f64>, pub cross: Vec<f64> }
impl Search {
    pub fn new(net: &Net, i: &Input, seed: u64) -> Option<Search> {
        let (v, miss) = view(i)?; let mut ms = Moves::new(); v.moves(&mut ms); let sure = sure_win(&v, ms.s()).filter(|_| miss == 0);
        let mut sc = [0f32; 260]; net.scores(&v, ms.s(), &mut sc);
        let mut c: Vec<usize> = (0..ms.n).collect(); c.sort_by(|&a, &b| sc[b].partial_cmp(&sc[a]).unwrap()); c.dedup_by(|a, b| sc[*a] == sc[*b]);
        if let Some(s) = sure { c.retain(|&x| x != s); c.insert(0, s); } c.truncate(TOP);
        let k = c.len(); Some(Search { v, ms: c.iter().map(|&i| ms.a[i]).collect(), sure: sure.is_some(), miss, rng: Rng::new(seed), alive: vec![true; k], n: vec![0.0; k], sum: vec![0.0; k], first: vec![0.0; k], cross: vec![0.0; k * k] })
    }
    /// 見えない札をくじで配り、候補を全部同じ配りで最後まで打つ。これを w 回
    pub fn step(&mut self, net: &Net, w: usize) {
        let b = Base::N(net); let k = self.ms.len(); let mut x = [0f64; TOP];
        for _ in 0..w {
            let mut v = self.v;
            if self.miss > 0 { let mut pool = [0u8; 54]; let mut m = 0; let mut u = v.unseen() & !v.known[1] & !v.known[2] & !v.known[3]; while u != 0 { pool[m] = u.trailing_zeros() as u8; m += 1; u &= u - 1; }
                for i in 0..self.miss { let j = i + self.rng.below(m - i); pool.swap(i, j); v.seen |= 1 << pool[i]; } }
            let d = v.determinize(&mut self.rng);
            for a in 0..k { if self.alive[a] { let mut s = d; s.apply(&self.ms[a]); let p = rollout(&mut s, 0, &b) as f64; x[a] = p; self.n[a] += 1.0; self.sum[a] += p; self.first[a] += (p == 1.0) as u8 as f64; } }
            for a in 0..k { if self.alive[a] { for c in 0..k { if self.alive[c] { self.cross[a * k + c] += x[a] * x[c]; } } } }
        }
    }
    pub fn mean(&self, a: usize) -> f64 { self.sum[a] / self.n[a].max(1.0) }
    pub fn order(&self) -> Vec<usize> { let mut o: Vec<usize> = (0..self.ms.len()).collect(); o.sort_by(|&a, &b| self.alive[b].cmp(&self.alive[a]).then(self.mean(a).partial_cmp(&self.mean(b)).unwrap())); if self.sure { o.retain(|&x| x != 0); o.insert(0, 0); } o }
    pub fn keep(&mut self, k: usize) { for &a in self.order().iter().skip(k) { self.alive[a] = false; } }
    /// 画面と同じ手順: 前の35%は全部の候補、残りは上位4つだけ
    pub fn run(&mut self, net: &Net, rollouts: usize) -> usize { if self.sure || self.ms.len() == 1 { return 0; } let k = self.ms.len(); self.step(net, (rollouts * 35 / 100 / k).max(1)); self.keep(4); self.step(net, (rollouts * 65 / 100 / k.min(4)).max(1)); self.order()[0] }
}
