// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Gói tên: đổi từ đầu mỗi dòng về mã @, theo docs/THEM-NGON-NGU.md của @_x / name packs: first word of a line back to its @ code
use crate::{ghep::{la_ten, tim_lenh, trang}, nfc::nfc};
use std::{collections::HashMap, iter::Peekable, str::Chars};

type Kq<X> = Result<X, String>;
pub type Goi = HashMap<String, String>;

// JSON vừa đủ cho gói: { "ten": "…", "ma": { "@N": "từ", … } } / just enough JSON for a pack
struct Doc<'a>(Peekable<Chars<'a>>);
impl Doc<'_> {
    fn dau(&mut self) -> char { while self.0.next_if(|c| c.is_ascii_whitespace()).is_some() {} self.0.next().unwrap_or(' ') }
    fn can(&mut self, c: char) -> Kq<()> { let d = self.dau(); if d == c { Ok(()) } else { Err(format!("gói: cần {c}, gặp {d}")) } }
    fn chuoi(&mut self) -> Kq<String> {
        self.can('"')?;
        let mut ra = String::new();
        loop {
            match self.0.next().ok_or("gói: chuỗi chưa đóng")? {
                '"' => return Ok(ra),
                '\\' => ra.push(match self.0.next() {
                    Some(c @ ('"' | '\\' | '/')) => c, Some('n') => '\n', Some('t') => '\t',
                    Some('u') => u32::from_str_radix(&self.0.by_ref().take(4).collect::<String>(), 16).ok().and_then(char::from_u32).ok_or("gói: \\u không hợp lệ")?,
                    c => return Err(format!("gói: không hiểu \\{c:?}")),
                }),
                c => ra.push(c),
            }
        }
    }
    // { "khóa": …, … }
    fn moi_o(&mut self, mut o: impl FnMut(&mut Self, String) -> Kq<()>) -> Kq<()> {
        self.can('{')?;
        loop {
            let k = self.chuoi()?;
            self.can(':')?;
            o(self, k)?;
            match self.dau() { ',' => {} '}' => return Ok(()), c => return Err(format!("gói: gặp {c}")) }
        }
    }
}

const KHAI_BAO: [&str; 20] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "9:1", "9:2", "9:3", "9:4", "9:5", "9:6", "9:7", "11", "11:1", "11:2", "12"];

pub fn doc(json: &str) -> Kq<Goi> {
    let mut goi = Goi::new();
    Doc(json.chars().peekable()).moi_o(|d, k| {
        if k != "ma" { return d.chuoi().map(|_| ()) }
        d.moi_o(|d, ma| {
            let tu = nfc(&d.chuoi()?);
            if tu.is_empty() { return Ok(()) }                                // ô trống: chưa đặt tên / empty: no name yet
            match ma.strip_prefix("@0:") { Some(k) if KHAI_BAO.contains(&k) => {} _ => {
                let (l, th) = tim_lenh(&ma)?;
                if !th.is_empty() && l.3.is_empty() { return Err(format!("gói: {ma} không nhận toán hạng")) }
            } }
            if tu.starts_with('-') || tu.contains(|c| trang(c) || c == '#' || c == '"') { return Err(format!("gói: từ \"{tu}\" không hợp lệ")) }
            la_ten(&tu)?;
            goi.insert(tu.clone(), ma).map_or(Ok(()), |cu| Err(format!("gói: \"{tu}\" dùng cho cả {cu} và mã khác")))
        })
    })?;
    Ok(goi)
}

// Từ dài nhất có trong gói được chọn; phần dính sau dấu chấm giữ nguyên: "nếu.127" -> "@4.127" / longest word wins
pub fn ve_ma(chu: &str, goi: &Goi) -> Kq<String> {
    let mut ra = String::new();
    for (i, d) in chu.strip_prefix('\u{feff}').unwrap_or(chu).lines().enumerate() {
        let dau = d.find(|c| !trang(c)).unwrap_or(d.len());
        let cuoi = d[dau..].find(|c| trang(c) || c == '#' || c == '"').map_or(d.len(), |n| dau + n);
        let tu = nfc(&d[dau..cuoi]);
        ra += &d[..dau];
        // "@" rồi chữ số là mã; "@" rồi chữ là từ trong gói, và @ đó bỏ được / "@" + digit is a code, "@" + letter a pack word
        let ma = tu.strip_prefix('@').is_some_and(|t| t.starts_with(|c: char| c.is_ascii_digit()));
        if tu.is_empty() || ma { ra += &tu } else {
            let tu = tu.strip_prefix('@').unwrap_or(&tu);
            let mut n = tu.len();
            while !goi.contains_key(&tu[..n]) { n = tu[..n].rfind('.').ok_or(format!("Dòng {}: gói không có từ \"{tu}\"", i + 1))? }
            ra += &goi[&tu[..n]];
            ra += &tu[n..];
        }
        ra += &d[cuoi..];
        ra.push('\n');
    }
    Ok(ra)
}
