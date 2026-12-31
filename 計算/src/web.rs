//! 画面から呼ぶ所(WASM)
use crate::{engine::*, policy::*, search::*};
static mut NET: Option<Net> = None; static mut S: Option<Search> = None; static mut OUT: [f64; 200] = [0.0; 200];
/// r: ルール。0=8切り 1=しばり 2=11バック 3=スペ3返し 4=7渡し 5=10捨て 6=反則上がり 7=革命、8〜9=ジョーカーの枚数
#[no_mangle] #[allow(static_mut_refs)]
pub extern "C" fn begin(hand: u64, seen: u64, field: u64, known1: u64, sk: u32, lock: u32, rev: u32, back: u32, c1: u32, c2: u32, c3: u32, phase: u32, rem: u32, passed: u32, last: u32, r: u32, seed: u32) -> i32 {
    let b = |k: u32| r >> k & 1 == 1; let ru = Rules { eight: b(0), lock: b(1), back: b(2), sp3: b(3), seven: b(4), ten: b(5), foul: b(6), rev: b(7), jokers: (r >> 8 & 3) as u8, ..Rules::base() };
    let i = Input { hand, seen, field, suits_known: sk != 0, lock: lock as u8, rev: rev != 0, back: back != 0, cnt: [hand.count_ones() as u8, c1 as u8, c2 as u8, c3 as u8], phase: phase as u8, rem: rem as u8, passed: passed as u8, last: last as u8, known1, rules: ru };
    unsafe { let n = NET.get_or_insert_with(|| Net::from_flat(&floats(SMALL))); S = Search::new(n, &i, seed as u64); match &S { Some(s) => s.ms.len() as i32, None => -1 } }
}
#[no_mangle] #[allow(static_mut_refs)] pub extern "C" fn keep(mask: u32) { unsafe { for (i, a) in S.as_mut().unwrap().alive.iter_mut().enumerate() { *a = mask >> i & 1 == 1; } } }
#[no_mangle] #[allow(static_mut_refs)] pub extern "C" fn est3(h: u32, used: u32, out: u32) -> u32 { let c = est(h, used, out); c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16 }
/// [候補の数, 必勝か, 候補ごと: 札(下32), 札(上), 回数, 順位の和, 1位の回数]、その後ろに積の和 k×k
#[no_mangle] #[allow(static_mut_refs)]
pub extern "C" fn step(w: u32) -> *const f64 {
    unsafe { let s = S.as_mut().unwrap(); s.step(NET.as_ref().unwrap(), w as usize); let k = s.ms.len(); OUT[0] = k as f64; OUT[1] = s.sure as u8 as f64;
        for (i, m) in s.ms.iter().enumerate() { let o = 2 + i * 5; OUT[o] = (m.cards & 0xFFFF_FFFF) as f64; OUT[o + 1] = (m.cards >> 32) as f64; OUT[o + 2] = s.n[i]; OUT[o + 3] = s.sum[i]; OUT[o + 4] = s.first[i]; }
        for i in 0..k * k { OUT[2 + k * 5 + i] = s.cross[i]; } OUT.as_ptr() }
}
