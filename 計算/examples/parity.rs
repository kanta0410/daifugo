//! 同じ種と回数で、合計が画面(WASM)と同じになるかを確かめる時に使う
use saizen::{engine::*, policy::*, search::*};
fn main() { let net = Net::from_flat(&floats(SMALL)); let i = Input { hand: parse("H3 D4 C4 H7 S9 DJ C2 Jo"), seen: parse("S5 H6 S8"), field: parse("S6 D6"), suits_known: true, lock: 0, rev: false, back: false, cnt: [8, 9, 7, 6], phase: 0, rem: 0, passed: 0, last: 3, known1: 0, rules: Rules::base() };
    let mut s = Search::new(&net, &i, 101).unwrap(); s.step(&net, 300); println!("{} {} {} {} {:?}", i.hand, i.seen, i.field, s.ms.len(), s.sum); }
