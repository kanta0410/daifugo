//! 検査。check speed / check ans <局面数> <出力> / check reach <回数>
use saizen::{engine::*, policy::*, search::*};
use std::{io::Write, sync::{atomic::{AtomicUsize, Ordering}, Mutex}, time::Instant};
const TH: usize = 2;
/// 手札やり場の札のマークを、くじで付け直す(数字だけ入れた時の再現)
fn remark(h: u64, busy: u64, r: &mut Rng) -> u64 { let mut o = h & J_ALL; for k in 0..13 { let n = (h >> (4 * k) & 15).count_ones(); let mut f: Vec<u64> = (0..4).map(|s| 1u64 << (4 * k + s)).filter(|c| busy & c == 0).collect(); for i in 0..n as usize { let j = i + r.below(f.len() - i); f.swap(i, j); o |= f[i]; } } o }
fn seats(v: &View, m: u8) -> u8 { let mut o = 0; for d in 0..4 { o |= (m >> ((v.me + d) & 3) & 1) << d; } o }
fn input(v: &View) -> Input {
    let me = v.me as usize; let c = |d: usize| v.cnt[(me + d) & 3]; let t = v.target() as usize;
    Input { hand: v.hand, seen: v.seen & !v.field.cards, field: v.field.cards, suits_known: true, lock: v.lock, rev: v.rev, back: v.back, cnt: [c(0), c(1), c(2), c(3)], phase: v.phase, rem: v.rem, passed: seats(v, v.passed), last: if v.field.n == 0 { 0 } else { (v.last + 4 - v.me) & 3 }, known1: v.known[t], rules: v.rules }
}
/// 数字だけの比べ方(枚数が同じで、数字も同じなら同じ手)
fn key(m: &Mv) -> (u8, u8, u8) { (m.n, m.rank, m.jk) }
/// 道具の答え(実物のマークへ直した手)。マークまで合う手が無ければ、同じ数字の手
fn real(ms: &[Mv], a: &Mv) -> Option<usize> { ms.iter().position(|m| m.cards == a.cards).or_else(|| ms.iter().position(|m| key(m) == key(a))) }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let net = Net::from_flat(&floats(SMALL)); let big = Big::from_flat(&floats(&std::fs::read("網_大.bin").unwrap())); let ru = Rules::base();
    match a[1].as_str() {
        "speed" => { let mut r = Rng::new(5); let s = State::deal(&mut r, &ru); let mut q = Search::new(&net, &input(&s.view()), 1).unwrap(); let t = Instant::now(); q.step(&net, 500); println!("小 1回 {:.1}µs", t.elapsed().as_secs_f64() * 1e6 / 500.0 / q.ms.len() as f64); let t = Instant::now(); for _ in 0..2000 { let mut d = s; let mut ms = Moves::new(); while !d.done() { let v = d.view(); v.moves(&mut ms); let i = big.choose(&v, ms.s()); let m = ms.a[i]; d.apply(&m); } } println!("大 1回 {:.1}µs", t.elapsed().as_secs_f64() * 1e6 / 2000.0); }
        "ans" => {
            let n: usize = a[2].parse().unwrap(); let out = Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&a[3]).unwrap()); let from: usize = a.get(4).map_or(0, |x| x.parse().unwrap()); let w: usize = a.get(5).map_or(250, |x| x.parse().unwrap()); let nx = AtomicUsize::new(from); let nm = named(); let t0 = Instant::now();
            std::thread::scope(|sc| { for _ in 0..TH { sc.spawn(|| loop { let g = nx.fetch_add(1, Ordering::Relaxed); if g >= from + n { break; }
                let l = one(g as u64, &net, &big, &nm, &ru, w); let mut o = out.lock().unwrap(); writeln!(o, "{l}").unwrap(); if g % 20 == 0 { eprintln!("{g} {}秒", t0.elapsed().as_secs()); } }); } });
        }
        _ => reach(a[2].parse().unwrap(), &ru),
    }
}
fn roll_big(mut s: State, me: usize, b: &Big) -> u8 { let mut ms = Moves::new(); while s.out >> me & 1 == 0 && !s.done() { let v = s.view(); v.moves(&mut ms); let i = if ms.n == 1 { 0 } else { b.choose(&v, ms.s()) }; let m = ms.a[i]; s.apply(&m); } s.place[me] }
fn one(g: u64, net: &Net, big: &Big, nm: &[(&'static str, Heur)], ru: &Rules, w: usize) -> String {
    let mut r = Rng::new(0x51A1_2E00 + g); let mut ms = Moves::new();
    // 強い・ふつう・弱い打ち手をまぜた対戦から、選ぶ所がある局面を1つだけ取る
    let (v, truth) = loop { let mut s = State::deal(&mut r, ru); let who: Vec<usize> = (0..4).map(|_| r.below(4)).collect(); let mut cand = vec![];
        while !s.done() { let v = s.view(); v.moves(&mut ms); let mut sc = [0f32; 260]; net.scores(&v, ms.s(), &mut sc); let mut u: Vec<u32> = sc[..ms.n].iter().map(|x| x.to_bits()).collect(); u.sort(); u.dedup(); if u.len() > 1 { cand.push(s); }
            let i = match who[s.turn as usize] { 0 | 1 => net.choose(&v, ms.s()), 2 => nm[7].1.choose(&v, ms.s()), _ => nm[0].1.choose(&v, ms.s()) }; let m = ms.a[i]; s.apply(&m); }
        if !cand.is_empty() { let s = cand[r.below(cand.len())]; break (s.view(), s); } };
    let _ = truth; v.moves(&mut ms); let all = ms.clone(); let base = input(&v);
    let mut pick: Vec<Option<usize>> = vec![]; let mut run = |i: &Input, n: usize| -> Option<usize> { let mut q = Search::new(net, i, r.next())?; let k = q.run(net, n); real(all.s(), &q.ms[k]) };
    pick.push(run(&base, 6000)); pick.push(run(&base, 1500));
    // 数字だけ・枚数とパスは入れない(出た札は道具が覚えている)
    let mut rr = Rng::new(g ^ 0xABCD); let mut i2 = base; let used = i2.seen | i2.field;
    if v.lock == 0 { i2.hand = remark(v.hand & !1, used | v.hand & 1, &mut rr) | v.hand & 1; i2.suits_known = false; } i2.known1 = 0;
    let mut om = 0; for d in 0..3 { om |= ((base.cnt[d + 1] == 0) as u32) << d; } let e = est(v.hand.count_ones(), used.count_ones(), om); for d in 0..3 { i2.cnt[d + 1] = e[d]; } i2.passed = 0; i2.last = 0;
    pick.push(run(&i2, 6000));
    // 手札と場だけ(前に出た札も分からない)
    let mut i3 = i2; i3.seen = 0; let e = est(v.hand.count_ones(), i3.field.count_ones(), 0); for d in 0..3 { i3.cnt[d + 1] = e[d]; } pick.push(run(&i3, 6000));
    // 比べる相手: 先読みなしの網、7か条に近い作戦、弱い札から
    pick.push(Some(sure_win(&v, all.s()).unwrap_or_else(|| net.choose(&v, all.s())))); pick.push(Some(nm[7].1.choose(&v, all.s()))); pick.push(Some(nm[0].1.choose(&v, all.s())));
    // 深い先読みの答え: 別に育てた大きい網で最後まで打つ。候補は大きい網の上位16と、上の答え全部
    let mut sc = [0f32; 260]; big.scores(&v, all.s(), &mut sc); let mut c: Vec<usize> = (0..all.n).collect(); c.sort_by(|&a, &b| sc[b].partial_cmp(&sc[a]).unwrap()); c.dedup_by(|a, b| sc[*a] == sc[*b]); c.truncate(16); for p in pick.iter().flatten() { if !c.contains(p) { c.push(*p); } }
    let mut q = [vec![0f64; c.len()], vec![0f64; c.len()]]; let mut dr = Rng::new(g ^ 0x77_0000);
    for h in 0..2 { for _ in 0..w { let d = v.determinize(&mut dr); for (k, &i) in c.iter().enumerate() { let mut s = d; s.apply(&all.a[i]); q[h][k] += roll_big(s, v.me as usize, big) as f64 / w as f64; } } }
    let am = |x: &Vec<f64>| (0..x.len()).min_by(|&a, &b| x[a].partial_cmp(&x[b]).unwrap()).unwrap(); let b = [am(&q[0]), am(&q[1])]; let tot: Vec<f64> = (0..c.len()).map(|k| q[0][k] + q[1][k]).collect(); let bt = am(&tot);
    // 損 = 半分のくじで決めた一番良い手と、もう半分のくじで比べた差(両向きの平均)。同じくじで選んで比べると損が大きく出るため
    let f = |p: &Option<usize>| match p { None => "NA\tNA".into(), Some(p) => { let k = c.iter().position(|x| x == p).unwrap(); let loss = (q[1][k] - q[1][b[0]] + q[0][k] - q[0][b[1]]) / 2.0; let same = key(&all.a[*p]) == key(&all.a[c[bt]]); format!("{}\t{loss:.5}", same as u8) } };
    format!("{g}\t{}\t{}\t{}\t{}\t{}", v.phase, (v.field.n > 0) as u8, v.hand.count_ones(), c.len(), pick.iter().map(f).collect::<Vec<_>>().join("\t"))
}
/// 局面の数の下の線の確かめ: どの分け方でも(各1〜11枚、出た札16枚以上)、決まりどおりの手だけで作れるか
fn reach(n: usize, ru: &Rules) {
    let mut r = Rng::new(31); let mut ok = 0; let mut tried = 0;
    while tried < n {
        let mut h = [0u64; 4]; let mut used = vec![]; for i in 0..54u8 { let k = r.below(5); if k < 4 { h[k] |= 1 << i } else { used.push(i) } }
        if used.len() < 16 || h.iter().any(|x| x.count_ones() < 1 || x.count_ones() > 11) { continue; } tried += 1;
        let end = r.below(4); let ord: Vec<usize> = (1..=4).map(|d| (end + d) % 4).collect(); // 最後に親になる人が end
        let mut need = [0usize; 4]; let big = [r.below(4), r.below(3)]; let b2 = (big[0] + 1 + big[1]) % 4; for i in 0..4 { need[i] = 13 + (i == big[0] || i == b2) as usize - h[i].count_ones() as usize; }
        let st = |c: u8| if c >= 52 { 13 } else { c / 4 }; let mut own: [Vec<u8>; 4] = Default::default(); let mut pair = vec![]; let mut pool = used.clone(); pool.sort();
        // 親を渡す3組(弱い札 → 強い札)。弱い方は 8 と J 以外
        for _ in 0..3 { let i = pool.iter().position(|&c| st(c) != R8 && st(c) != RJ && c < 52).unwrap(); let x = pool.remove(i); let j = (0..pool.len()).find(|&j| st(pool[j]) > st(x) && pool[j] < 52 && st(pool[j]) != RJ && st(pool[j]) != R8 && { let left: Vec<u8> = pool.iter().enumerate().filter(|(k, c)| *k != j && st(**c) != R8 && st(**c) != RJ && **c < 52).map(|(_, c)| *c).collect(); left.len() >= 2 || pair.len() == 2 }).or_else(|| (0..pool.len()).find(|&j| st(pool[j]) > st(x))).unwrap(); let y = pool.remove(j); pair.push((x, y)); }
        for k in 0..3 { own[ord[k]].push(pair[k].0); own[ord[k + 1]].push(pair[k].1); }
        for i in 0..4 { while own[i].len() < need[i] { own[i].push(pool.pop().unwrap()); } } assert!(pool.is_empty());
        let mut s0 = h; for i in 0..4 { for &c in &own[i] { s0[i] |= 1 << c; } } let mut s = State::from_hands(s0, ord[0] as u8, ru); let mut ms = Moves::new();
        let mut go = |s: &mut State, c: Option<u8>| { let v = s.view(); v.moves(&mut ms); let i = match c { None => ms.s().iter().position(|m| m.n == 0), Some(c) => ms.s().iter().position(|m| m.cards == 1 << c || c >= 52 && m.n == 1 && m.jk == 1) }.expect("出せない手"); let m = ms.a[i]; s.apply(&m); };
        for k in 0..4 { let p = ord[k]; let skip: Vec<u8> = if k < 3 { vec![pair[k].0] } else { vec![] }; let was = if k > 0 { Some(pair[k - 1].1) } else { None };
            for &c in own[p].iter().filter(|c| !skip.contains(c) && Some(**c) != was) { assert_eq!(s.turn as usize, p); go(&mut s, Some(c)); while s.field.n > 0 || s.phase > 0 { go(&mut s, None); } }
            if k < 3 { go(&mut s, Some(pair[k].0)); while s.phase > 0 { go(&mut s, None); } while s.turn as usize != ord[k + 1] { go(&mut s, None); } go(&mut s, Some(pair[k].1)); while s.field.n > 0 || s.phase > 0 { go(&mut s, None); } } }
        let jf = |x: u64| (x & !J_ALL, (x & J_ALL).count_ones()); if (0..4).all(|i| jf(s.hands[i]) == jf(h[i])) && s.turn as usize == end && !s.rev && !s.back && s.field.n == 0 && s.out == 0 { ok += 1; }
    }
    println!("{ok} / {tried}");
}
