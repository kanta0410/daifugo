//! 大富豪の対戦エンジン。札 = rank*4+suit (rank 0=3 … 12=2, suit 0=スペード 1=ハート 2=ダイヤ 3=クラブ)、52・53=ジョーカー
#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(s: u64) -> Self { let mut r = Rng(s ^ 0x9E37_79B9_7F4A_7C15); r.next(); r.next(); r }
    #[inline] pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    #[inline] pub fn below(&mut self, n: usize) -> usize { (((self.next() >> 32) * n as u64) >> 32) as usize }
    #[inline] pub fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn gauss(&mut self) -> f64 { let u = self.f().max(1e-300); let v = self.f(); (-2.0 * u.ln()).sqrt() * (6.283185307179586 * v).cos() }
}

pub const J_ALL: u64 = 3 << 52;
pub const ALL: u64 = (1 << 54) - 1;
pub const R7: u8 = 4; pub const R8: u8 = 5; pub const R10: u8 = 7; pub const RJ: u8 = 8; pub const RK2: u8 = 12; pub const JK: u8 = 13;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    pub jokers: u8, pub rev: bool, pub eight: bool, pub lock: bool, pub back: bool, pub sp3: bool,
    pub seven: bool, pub ten: bool,
    pub foul: bool,      // 反則上がり(2・8・ジョーカー・スペ3、革命中の3)
    pub pass_out: bool,  // パスしたら場が流れるまで出せない
    pub exact: bool,     // 7渡し・10捨てを枚数ぶん必ず行う(false = 0枚〜枚数ぶんまで選べる)
    pub first: u8,       // 最初の親 0=くじ 1=スペ3 2=ダイヤ3
}
impl Rules { pub const fn base() -> Rules { Rules { jokers: 2, rev: true, eight: true, lock: true, back: true, sp3: true, seven: true, ten: true, foul: true, pass_out: true, exact: false, first: 0 } }
    pub fn deck(&self) -> u64 { match self.jokers { 0 => (1 << 52) - 1, 1 => (1 << 53) - 1, _ => ALL } } }

/// 1手。n=0 はパス(渡す・捨てる段では「やめる」)
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Mv { pub cards: u64, pub n: u8, pub rank: u8, pub suits: u8, pub jk: u8 }
pub const PASS: Mv = Mv { cards: 0, n: 0, rank: 0, suits: 0, jk: 0 };

pub fn mv_of(cards: u64) -> Mv {
    let jk = (cards >> 52).count_ones() as u8; let nat = cards & ((1 << 52) - 1);
    if nat == 0 { return Mv { cards, n: jk, rank: JK, suits: 0, jk }; }
    let r = nat.trailing_zeros() / 4;
    Mv { cards, n: cards.count_ones() as u8, rank: r as u8, suits: ((nat >> (4 * r)) & 15) as u8, jk }
}

#[derive(Clone)]
pub struct Moves { pub a: [Mv; 260], pub n: usize }
impl Moves { pub fn new() -> Self { Moves { a: [PASS; 260], n: 0 } }
    #[inline] pub fn push(&mut self, m: Mv) { if self.n < 260 { self.a[self.n] = m; self.n += 1; } }
    #[inline] pub fn s(&self) -> &[Mv] { &self.a[..self.n] } }

#[inline] pub fn stren(rank: u8, inv: bool) -> u8 { if rank == JK { 20 } else if inv { 12 - rank } else { rank } }

pub fn gen_play(hand: u64, field: &Mv, lock: u8, inv: bool, rules: &Rules, out: &mut Moves) {
    let nj = (hand >> 52).count_ones() as u8;
    let jc = |j: u8| -> u64 { let h = hand & J_ALL; match j { 0 => 0, 1 => h & h.wrapping_neg(), _ => h } };
    if field.n == 0 {
        for r in 0..13u8 {
            let m = ((hand >> (4 * r)) & 15) as u8;
            let mut sub = m;
            while sub != 0 { for j in 0..=nj { out.push(Mv { cards: ((sub as u64) << (4 * r)) | jc(j), n: sub.count_ones() as u8 + j, rank: r, suits: sub, jk: j }); } sub = (sub - 1) & m; }
        }
        for j in 1..=nj { out.push(Mv { cards: jc(j), n: j, rank: JK, suits: 0, jk: j }); }
    } else {
        out.push(PASS);
        if field.rank == JK {
            if field.n == 1 && rules.sp3 && hand & 1 != 0 { out.push(mv_of(1)); }
            return;
        }
        let fs = stren(field.rank, inv);
        for r in 0..13u8 {
            if stren(r, inv) <= fs { continue; }
            let mut m = ((hand >> (4 * r)) & 15) as u8;
            if lock != 0 { m &= lock; }
            let mut sub = m;
            while sub != 0 {
                let k = sub.count_ones() as u8;
                if k <= field.n && field.n - k <= nj { let j = field.n - k; out.push(Mv { cards: ((sub as u64) << (4 * r)) | jc(j), n: field.n, rank: r, suits: sub, jk: j }); }
                sub = (sub - 1) & m;
            }
        }
        if nj >= field.n { out.push(Mv { cards: jc(field.n), n: field.n, rank: JK, suits: 0, jk: field.n }); }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub hands: [u64; 4], pub turn: u8, pub last: u8, pub field: Mv, pub lock: u8, pub rev: bool, pub back: bool,
    pub passed: u8, pub out: u8, pub place: [u8; 4], pub top: u8, pub bot: u8,
    pub phase: u8, pub rem: u8, pub cut: bool, pub foulp: bool, pub fouled: u8,
    pub seen: u64, pub known: [[u64; 4]; 4], pub rules: Rules,
}

/// 手番の人から見える物だけ。作戦はこれしか受け取らない
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub me: u8, pub hand: u64, pub cnt: [u8; 4], pub seen: u64, pub known: [u64; 4], pub known_by: [u64; 4],
    pub field: Mv, pub lock: u8, pub rev: bool, pub back: bool, pub passed: u8, pub out: u8, pub last: u8,
    pub place: [u8; 4], pub top: u8, pub bot: u8, pub phase: u8, pub rem: u8, pub cut: bool, pub foulp: bool, pub fouled: u8, pub rules: Rules,
}

pub fn is_foul(mv: &Mv, rev_before: bool, rules: &Rules) -> bool {
    rules.foul && (mv.jk > 0 || (!rev_before && mv.rank == RK2) || (rev_before && mv.rank == 0) || (rules.eight && mv.rank == R8) || (rules.sp3 && mv.cards == 1))
}

impl State {
    pub fn deal(rng: &mut Rng, rules: &Rules) -> State {
        let mut c: Vec<u8> = (0..54u8).filter(|&i| rules.deck() >> i & 1 == 1).collect();
        for i in (1..c.len()).rev() { let j = rng.below(i + 1); c.swap(i, j); }
        let mut h = [0u64; 4];
        for (i, &x) in c.iter().enumerate() { h[i % 4] |= 1 << x; }
        let k = rng.below(4) as u8;
        let mut hh = [0u64; 4]; let e = rng.below(4);
        for i in 0..4 { hh[(i + e) % 4] = h[i]; }
        State::from_hands(hh, k, rules)
    }
    pub fn from_hands(hands: [u64; 4], first: u8, rules: &Rules) -> State {
        let f = match rules.first { 1 => (0..4).find(|&i| hands[i] & 1 != 0).unwrap_or(0) as u8, 2 => (0..4).find(|&i| hands[i] & 4 != 0).unwrap_or(0) as u8, _ => first };
        State { hands, turn: f, last: f, field: PASS, lock: 0, rev: false, back: false, passed: 0, out: 0, place: [0; 4], top: 1, bot: 4, phase: 0, rem: 0, cut: false, foulp: false, fouled: 0, seen: 0, known: [[0; 4]; 4], rules: *rules }
    }
    #[inline] pub fn done(&self) -> bool { self.out == 15 }
    #[inline] pub fn inv(&self) -> bool { self.rev ^ self.back }
    pub fn view(&self) -> View {
        let p = self.turn as usize;
        let mut cnt = [0; 4]; let mut kb = [0; 4];
        for i in 0..4 { cnt[i] = self.hands[i].count_ones() as u8; if i != p { kb[i] = self.known[i][p]; } }
        View { me: p as u8, hand: self.hands[p], cnt, seen: self.seen, known: self.known[p], known_by: kb, field: self.field, lock: self.lock, rev: self.rev, back: self.back, passed: self.passed, out: self.out, last: self.last, place: self.place, top: self.top, bot: self.bot, phase: self.phase, rem: self.rem, cut: self.cut, foulp: self.foulp, fouled: self.fouled, rules: self.rules }
    }
    pub fn next_active(&self, p: u8) -> u8 { for i in 1..4 { let q = (p + i) & 3; if self.out >> q & 1 == 0 { return q; } } p }
    fn flush(&mut self) {
        self.field = PASS; self.lock = 0; self.back = false; self.passed = 0;
        self.turn = if self.out >> self.last & 1 == 0 { self.last } else { self.next_active(self.last) };
    }
    fn advance(&mut self) {
        let p = self.turn;
        for i in 1..=4 { let q = (p + i) & 3; if q == self.last { return self.flush(); } if (self.out | self.passed) >> q & 1 == 1 { continue; } self.turn = q; return; }
        self.flush()
    }
    fn resolve(&mut self) {
        let p = self.turn as usize; self.phase = 0; self.rem = 0;
        if self.hands[p] == 0 {
            self.out |= 1 << p;
            if self.foulp { self.place[p] = self.bot; self.bot -= 1; self.fouled |= 1 << p; } else { self.place[p] = self.top; self.top += 1; }
            if self.out.count_ones() == 3 { let q = (0..4).find(|&i| self.out >> i & 1 == 0).unwrap(); self.place[q] = self.top; self.out = 15; return; }
        }
        if self.cut { self.cut = false; self.flush() } else { self.advance() }
    }
    pub fn apply(&mut self, mv: &Mv) {
        let p = self.turn as usize;
        match self.phase {
            0 => {
                if mv.n == 0 { debug_assert!(self.field.n > 0); if self.rules.pass_out { self.passed |= 1 << p; } return self.advance(); }
                let r = self.rules;
                self.foulp = is_foul(mv, self.rev, &r);
                self.hands[p] &= !mv.cards; self.seen |= mv.cards;
                for o in 0..4 { self.known[o][p] &= !mv.cards; }
                self.cut = (r.eight && mv.rank == R8) || (r.sp3 && self.field.n == 1 && self.field.rank == JK);
                if r.rev && mv.n >= 4 { self.rev = !self.rev; }
                if r.back && mv.rank == RJ { self.back = !self.back; }
                if r.lock && self.lock == 0 && self.field.n > 0 && self.field.jk == 0 && mv.jk == 0 && self.field.suits == mv.suits { self.lock = mv.suits; }
                self.field = *mv; self.last = p as u8;
                if self.hands[p] != 0 && r.seven && mv.rank == R7 { self.phase = 1; self.rem = mv.n; }
                else if self.hands[p] != 0 && r.ten && mv.rank == R10 { self.phase = 2; self.rem = mv.n; }
                else { self.resolve() }
            }
            1 => {
                if mv.n > 0 {
                    let t = self.next_active(p as u8) as usize;
                    self.hands[p] &= !mv.cards; self.hands[t] |= mv.cards;
                    // 他の人には何を渡したか見えないので、渡した人についての知識は控えめに消す
                    for o in 0..4 { if o == t { self.known[o][p] &= !mv.cards; } else { self.known[o][p] = 0; } }
                    self.known[p][t] |= mv.cards; self.rem -= 1;
                } else { self.rem = 0; }
                if self.rem == 0 || self.hands[p] == 0 { self.resolve() }
            }
            _ => {
                if mv.n > 0 { self.hands[p] &= !mv.cards; self.seen |= mv.cards; for o in 0..4 { self.known[o][p] &= !mv.cards; } self.rem -= 1; } else { self.rem = 0; }
                if self.rem == 0 || self.hands[p] == 0 { self.resolve() }
            }
        }
    }
}

impl View {
    #[inline] pub fn inv(&self) -> bool { self.rev ^ self.back }
    #[inline] pub fn unseen(&self) -> u64 { self.rules.deck() & !self.seen & !self.hand }
    pub fn target(&self) -> u8 { for i in 1..4 { let q = (self.me + i) & 3; if self.out >> q & 1 == 0 { return q; } } self.me }
    pub fn moves(&self, out: &mut Moves) {
        out.n = 0;
        if self.phase == 0 { gen_play(self.hand, &self.field, self.lock, self.inv(), &self.rules, out) }
        else {
            if !self.rules.exact { out.push(PASS); }
            let mut h = self.hand & ((1 << 52) - 1); while h != 0 { let c = h & h.wrapping_neg(); out.push(mv_of(c)); h ^= c; }
            let j = self.hand & J_ALL; if j != 0 { out.push(mv_of(j & j.wrapping_neg())); }
        }
    }
    /// 見えない札をくじで配り直した仮の局面(本当の手札は使わない)
    pub fn determinize(&self, rng: &mut Rng) -> State {
        let mut hands = [0u64; 4]; hands[self.me as usize] = self.hand;
        let mut pool = self.unseen(); let mut known = [[0u64; 4]; 4];
        for q in 0..4usize { if q != self.me as usize { hands[q] = self.known[q]; pool &= !self.known[q]; known[self.me as usize][q] = self.known[q]; known[q][self.me as usize] = self.known_by[q]; } }
        let mut c = [0u8; 54]; let mut n = 0; while pool != 0 { c[n] = pool.trailing_zeros() as u8; n += 1; pool &= pool - 1; }
        for i in (1..n).rev() { let j = rng.below(i + 1); c.swap(i, j); }
        let mut k = 0;
        for q in 0..4usize { if q != self.me as usize { let need = self.cnt[q] as u32 - hands[q].count_ones(); for _ in 0..need { hands[q] |= 1 << c[k]; k += 1; } } }
        debug_assert_eq!(k, n);
        State { hands, turn: self.me, last: self.last, field: self.field, lock: self.lock, rev: self.rev, back: self.back, passed: self.passed, out: self.out, place: self.place, top: self.top, bot: self.bot, phase: self.phase, rem: self.rem, cut: self.cut, foulp: self.foulp, fouled: self.fouled, seen: self.seen, known, rules: self.rules }
    }
}

pub fn card_name(i: u32) -> String {
    if i >= 52 { return "Jo".into(); }
    format!("{}{}", ["♠", "♥", "♦", "♣"][(i % 4) as usize], ["3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A", "2"][(i / 4) as usize])
}
pub fn hand_str(mut h: u64) -> String { let mut v = vec![]; while h != 0 { v.push(card_name(h.trailing_zeros())); h &= h - 1; } v.join(" ") }
pub fn parse(s: &str) -> u64 {
    let mut h = 0u64;
    for t in s.split_whitespace() {
        if t == "Jo" { h |= if h >> 52 & 1 == 0 { 1 << 52 } else { 1 << 53 }; continue; }
        let mut ch = t.chars(); let s = match ch.next().unwrap() { '♠' | 'S' => 0, '♥' | 'H' => 1, '♦' | 'D' => 2, _ => 3 };
        let r = ch.as_str(); let r = ["3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A", "2"].iter().position(|&x| x == r).unwrap();
        h |= 1 << (r * 4 + s);
    }
    h
}

#[cfg(test)]
mod t {
    use super::*;
    const R: Rules = Rules::base();
    fn st(a: &str, b: &str, c: &str, d: &str) -> State { State::from_hands([parse(a), parse(b), parse(c), parse(d)], 0, &R) }
    fn pl(s: &mut State, c: &str) { let m = if c == "p" { PASS } else { let c = parse(c); let v = s.view(); let mut ms = Moves::new(); v.moves(&mut ms); let j = c & J_ALL; let c2 = if j == 1 << 52 && v.hand & j == 0 { c & !J_ALL | 1 << 53 } else { c }; *ms.s().iter().find(|m| m.cards == c2 && m.n > 0).unwrap_or_else(|| panic!("出せない {}", hand_str(c))) }; s.apply(&m); }
    fn can(s: &State, c: &str) -> bool { let mut ms = Moves::new(); s.view().moves(&mut ms); let c = parse(c); ms.s().iter().any(|m| m.cards == c) }
    #[test] fn basic_strength() { let mut s = st("S5 S6 S9", "H5 H6 D6 H9", "S2 S3", "S4 H4"); pl(&mut s, "S5"); assert!(!can(&s, "H5")); assert!(can(&s, "H6")); assert!(!can(&s, "H6 D6")); }
    #[test] fn revolution() { let mut s = st("S5 H5 D5 C5 S9 H9", "S4 S6 HK", "D4 DK", "C4 C2"); pl(&mut s, "S5 H5 D5 C5"); assert!(s.rev); pl(&mut s, "p"); pl(&mut s, "p"); pl(&mut s, "p"); assert_eq!(s.turn, 0); pl(&mut s, "S9"); assert!(can(&s, "S6")); assert!(can(&s, "S4")); assert!(!can(&s, "HK")); }
    #[test] fn rev_with_joker_and_back() { let mut s = st("S5 H5 D5 Jo S9 H9", "S6 H6 D6 C6 HK", "D4 DK", "C4 C2"); pl(&mut s, "S5 H5 D5 Jo"); assert!(s.rev); assert!(!can(&s, "S6 H6 D6 C6")); let mut s = st("S7 H7 D7 Jo S9 H9", "S6 H6 D6 C6 HK", "D4 DK", "C4 C2"); s.phase = 0; pl(&mut s, "S7 H7 D7 Jo"); assert_eq!(s.phase, 1); s.apply(&PASS); assert!(s.rev); pl(&mut s, "S6 H6 D6 C6"); assert!(!s.rev); }
    #[test] fn eight_cut() { let mut s = st("S5 S9 H9", "H8 H4 D4", "S2 S4", "C4 HK"); pl(&mut s, "S5"); pl(&mut s, "H8"); assert_eq!(s.turn, 1); assert_eq!(s.field.n, 0); }
    #[test] fn eight_cut_in_rev() { let mut s = st("S9 S5 H9", "H8 H4 D4", "S2 S4", "C4 HK"); s.rev = true; pl(&mut s, "S9"); pl(&mut s, "H8"); assert_eq!((s.turn, s.field.n, s.rev), (1, 0, true)); }
    #[test] fn lock() { let mut s = st("S5 S9 H9", "S6 H4 D4 S7", "S10 H10 H2 Jo", "SQ HK HA C4"); pl(&mut s, "S5"); assert_eq!(s.lock, 0); pl(&mut s, "S6"); assert_eq!(s.lock, 1); assert!(!can(&s, "H10")); assert!(can(&s, "S10")); assert!(can(&s, "Jo")); pl(&mut s, "p"); assert!(!can(&s, "HK")); pl(&mut s, "SQ"); assert_eq!(s.lock, 1); }
    #[test] fn lock_pair_joker() { let mut s = st("S5 H5 S9 H9", "S6 H6 D4", "S10 D10 Jo H2", "SQ DQ HA C4"); pl(&mut s, "S5 H5"); pl(&mut s, "S6 H6"); assert_eq!(s.lock, 3); assert!(!can(&s, "S10 D10")); assert!(can(&s, "S10 Jo")); assert!(!can(&s, "D10 Jo")); assert!(can(&s, "H2 Jo")); }
    #[test] fn lock_partial_none() { let mut s = st("S5 H5 S9 H9", "S6 D6 D4", "S2", "S3"); pl(&mut s, "S5 H5"); pl(&mut s, "S6 D6"); assert_eq!(s.lock, 0); }
    #[test] fn joker_no_lock() { let mut s = st("S5 H5 S9 H9", "S6 Jo D4", "S2", "S3"); pl(&mut s, "S5 H5"); pl(&mut s, "S6 Jo"); assert_eq!(s.lock, 0); }
    #[test] fn jback() { let mut s = st("SJ S9 H9", "H10 HQ D4", "S2 S4", "C4 HK"); pl(&mut s, "SJ"); assert!(s.back); assert!(!can(&s, "HQ")); assert!(can(&s, "D4")); pl(&mut s, "H10"); assert_eq!(s.phase, 2); s.apply(&PASS); pl(&mut s, "p"); pl(&mut s, "p"); pl(&mut s, "p"); assert!(!s.back); assert_eq!(s.turn, 1); }
    #[test] fn jback_in_rev() { let mut s = st("SJ S9 H9", "H10 HQ D4", "S2 S4", "C4 HK"); s.rev = true; pl(&mut s, "SJ"); assert!(can(&s, "HQ")); assert!(!can(&s, "D4")); }
    #[test] fn sp3() { let mut s = st("Jo S9 H9", "S3 HQ D4", "S2 S4", "C4 HK"); pl(&mut s, "Jo"); assert!(can(&s, "S3")); assert!(!can(&s, "HQ")); pl(&mut s, "S3"); assert_eq!((s.turn, s.field.n), (1, 0)); }
    #[test] fn sp3_in_lock() { let mut s = st("H9 HA S4", "HQ D4 S5", "Jo S4 S6", "S3 HK C4"); pl(&mut s, "H9"); pl(&mut s, "HQ"); assert_eq!(s.lock, 2); pl(&mut s, "Jo"); assert!(can(&s, "S3")); pl(&mut s, "S3"); assert_eq!(s.turn, 3); }
    #[test] fn sp3_not_vs_pair() { let mut s = st("Jo Jo S9 H9", "S3 H3 D4", "S2 S4", "C4 HK"); let m = mv_of(J_ALL); s.apply(&m); assert!(!can(&s, "S3")); assert!(!can(&s, "S3 H3")); }
    #[test] fn seven_pass() { let mut s = st("S7 H7 S3 H3 S9", "S4 HQ D4", "S2 S5", "C4 HK"); pl(&mut s, "S7 H7"); assert_eq!((s.phase, s.rem), (1, 2)); pl(&mut s, "S3"); pl(&mut s, "H3"); assert_eq!(s.hands[1], parse("S4 HQ D4 S3 H3")); assert_eq!(s.turn, 1); assert_eq!(s.known[0][1], parse("S3 H3")); assert_eq!(s.known[2][1], 0); }
    #[test] fn seven_finish() { let mut s = st("S7 S2", "S4 HQ D4", "H2 S5", "C4 HK"); pl(&mut s, "S7"); pl(&mut s, "S2"); assert_eq!(s.place[0], 1); assert_eq!(s.turn, 1); assert!(can(&s, "HQ")); }
    #[test] fn ten_discard() { let mut s = st("S10 S3 S9", "S4 HQ D4", "H2 S5", "C4 HK"); pl(&mut s, "S10"); assert_eq!(s.phase, 2); pl(&mut s, "S3"); assert_eq!(s.hands[0], parse("S9")); assert!(s.seen & 1 == 1); assert_eq!(s.turn, 1); }
    #[test] fn pass_is_out() { let mut s = st("S5 SK S3", "S6 SA", "S9 S4", "S10 S6"); pl(&mut s, "S5"); pl(&mut s, "p"); pl(&mut s, "S9"); pl(&mut s, "p"); pl(&mut s, "SK"); assert_eq!(s.turn, 2); pl(&mut s, "p"); assert_eq!((s.turn, s.field.n), (0, 0)); }
    #[test] fn foul() { for (h, bad) in [("S2", true), ("S8", true), ("Jo", true), ("S3", true), ("SA", false), ("H3", false)] { let mut s = st(h, "S4 HQ D4", "H2 S5", "C4 HK"); pl(&mut s, h); assert_eq!(s.place[0], if bad { 4 } else { 1 }, "{h}"); } let mut s = st("H3", "S4 HQ", "H2 S5", "C4 HK"); s.rev = true; pl(&mut s, "H3"); assert_eq!(s.place[0], 4); let mut s = st("H2", "S4 HQ", "D2 S5", "C4 HK"); s.rev = true; pl(&mut s, "H2"); assert_eq!(s.place[0], 1); }
    #[test] fn foul_seven_joker() { let mut s = st("S7 Jo H9", "S4 HQ", "D2 S5", "C4 HK"); pl(&mut s, "S7 Jo"); pl(&mut s, "H9"); assert_eq!(s.place[0], 4); }
    #[test] fn winner_field_passes_on() { let mut s = st("S9", "S4 HQ", "H2 S5", "C4 HK"); pl(&mut s, "S9"); assert_eq!(s.turn, 1); pl(&mut s, "p"); pl(&mut s, "p"); pl(&mut s, "p"); assert_eq!((s.turn, s.field.n), (1, 0)); }
    #[test] fn two_fouls_order() { let mut s = st("S8", "D8", "H9 S5", "C4 HK"); pl(&mut s, "S8"); assert_eq!((s.place[0], s.turn), (4, 1)); pl(&mut s, "D8"); assert_eq!(s.place[1], 3); }
    #[test] fn random_games() {
        for (seed, r) in [(1, R), (2, Rules { jokers: 1, exact: true, pass_out: false, first: 2, ..R }), (3, Rules { jokers: 0, foul: false, first: 1, ..R })] {
            let mut rng = Rng::new(seed); let mut ms = Moves::new();
            for _ in 0..200_000 {
                let mut s = State::deal(&mut rng, &r); let mut steps = 0;
                while !s.done() {
                    let u = s.hands.iter().fold(s.seen, |a, b| { assert_eq!(a & b, 0); a | b }); assert_eq!(u, r.deck());
                    let v = s.view();
                    for q in 0..4 { assert_eq!(s.known[v.me as usize][q] & !s.hands[q], 0); }
                    v.moves(&mut ms); assert!(ms.n > 0 && ms.n < 260);
                    let d = v.determinize(&mut rng); assert_eq!(d.view(), v);
                    let m = ms.a[rng.below(ms.n)]; s.apply(&m); steps += 1; assert!(steps < 400);
                }
                let mut p = s.place; p.sort(); assert_eq!(p, [1, 2, 3, 4]);
            }
        }
    }
}
