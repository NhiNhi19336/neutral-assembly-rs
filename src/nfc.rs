// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Chuẩn hóa NFC, để chữ Việt gõ dựng sẵn hay tổ hợp đều ra cùng một tên (UAX #15) / NFC normalization
use crate::bang::{CAP, HANG};

fn hang(c: u32) -> u8 {
    HANG.binary_search_by(|h| if h.1 < c { std::cmp::Ordering::Less } else if h.0 > c { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal }).map_or(0, |i| HANG[i].2)
}

fn phan_ra(c: u32, ra: &mut Vec<u32>) {
    if let Some(s) = c.checked_sub(0xAC00).filter(|s| *s < 11172) {                 // Hangul tính bằng công thức / by formula
        ra.extend([0x1100 + s / 588, 0x1161 + s % 588 / 28]);
        if s % 28 > 0 { ra.push(0x11A7 + s % 28) }
    } else if let Ok(i) = CAP.binary_search_by_key(&c, |x| x.0) {
        phan_ra(CAP[i].1, ra);
        if CAP[i].2 > 0 { phan_ra(CAP[i].2, ra) }
    } else { ra.push(c) }
}

fn ghep_cap(a: u32, b: u32) -> Option<u32> {
    match (a, b) {
        (0x1100..=0x1112, 0x1161..=0x1175) => Some(0xAC00 + (a - 0x1100) * 588 + (b - 0x1161) * 28),
        (0xAC00..=0xD7A3, 0x11A8..=0x11C2) if (a - 0xAC00) % 28 == 0 => Some(a + b - 0x11A7),
        _ => CAP.iter().find(|x| x.3 && (x.1, x.2) == (a, b)).map(|x| x.0),
    }
}

pub fn nfc(t: &str) -> String {
    if t.is_ascii() { return t.into() }
    let (mut c, mut ra) = (vec![], Vec::<u32>::new());
    for k in t.chars() { phan_ra(k as u32, &mut c) }
    for d in c.chunk_by_mut(|a, b| (hang(*a) == 0) == (hang(*b) == 0)) { d.sort_by_key(|k| hang(*k)) }
    let mut goc: Option<usize> = None;                                                // chữ gốc gần nhất / last starter
    for k in c {
        let h = hang(k);
        // bị chặn nếu giữa gốc và k còn dấu cùng hạng hoặc cao hơn / blocked by an equal or higher class in between
        if let Some(g) = goc && (g + 1 == ra.len() || hang(ra[ra.len() - 1]) < h && h > 0) && let Some(m) = ghep_cap(ra[g], k) { ra[g] = m; continue }
        if h == 0 { goc = Some(ra.len()) }
        ra.push(k);
    }
    ra.into_iter().filter_map(char::from_u32).collect()
}
