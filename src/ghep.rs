// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Ghép .lenh ra .wasm theo docs/CU-PHAP.md của @_x. Bảng lệnh và toán hạng ở bang.rs, sinh từ đặc tả.
// Assembles .lenh into .wasm following @_x's docs/CU-PHAP.md. The opcode table in bang.rs is generated from the specification.
use crate::bang::{LENH, Lenh, T, WASI};
use crate::nfc::nfc;
use std::collections::{HashMap, HashSet};

type Kq<X> = Result<X, String>;
macro_rules! loi { ($($x:tt)*) => { return Err(format!($($x)*)) } }

const I32: u8 = 127;
const V128: u8 = 123;
const FUNCREF: u8 = 112;
const EXTERNREF: u8 = 111;
const RONG: u8 = 64;
const END: u8 = 11;

// ---- Byte ----

fn uleb(mut n: u64, ra: &mut Vec<u8>) {
    while n > 127 { ra.push(n as u8 | 128); n >>= 7 }
    ra.push(n as u8);
}
fn sleb(mut n: i64, ra: &mut Vec<u8>) {
    while !(-64..64).contains(&n) { ra.push(n as u8 | 128); n >>= 7 }
    ra.push(n as u8 & 127);
}
fn chuoi(s: &[u8], ra: &mut Vec<u8>) { uleb(s.len() as u64, ra); ra.extend(s) }
fn phan(id: u8, muc: &[Vec<u8>], ra: &mut Vec<u8>) {
    if muc.is_empty() { return }
    let mut than = vec![];
    uleb(muc.len() as u64, &mut than);
    than.extend(muc.concat());
    ra.push(id);
    chuoi(&than, ra);
}

// ---- Chữ / text ----

pub fn trang(c: char) -> bool { c == '\u{feff}' || c.is_whitespace() && c != '\u{85}' }              // như \s của JS / same as JS \s

// Tách một dòng: cách nhau bằng dấu trắng, "..." là một từ, # ngoài chuỗi mở chú thích
// Splits a line on white space; "..." is one word, # outside a string starts a comment
fn tach_tu(d: &str) -> Kq<Vec<String>> {
    let (mut tu, mut d) = (vec![], d.trim_start_matches(trang));
    while !d.is_empty() && !d.starts_with('#') {
        let n = if d.starts_with('"') {
            let b = d.as_bytes();
            let mut i = 1;
            while i < b.len() && b[i] != b'"' { i += if b[i] == b'\\' { 2 } else { 1 } }
            if i >= b.len() { loi!("chuỗi thiếu dấu \" đóng") }
            i + 1
        } else { d.find(|c| trang(c) || c == '#').unwrap_or(d.len()) };
        tu.push(if d.starts_with('"') { d[..n].into() } else { nfc(&d[..n]) });
        d = d[n..].trim_start_matches(trang);
    }
    Ok(tu)
}

fn so_nguyen(t: &str, nho: i128, lon: i128) -> Kq<i128> {
    let (am, s) = t.strip_prefix('-').map_or((1, t.strip_prefix('+').unwrap_or(t)), |s| (-1, s));
    let n = match s.strip_prefix("0x") { Some(h) => (h, 16), None => (s, 10) };
    if n.0.is_empty() || n.0.contains(|c: char| !c.is_digit(n.1)) { loi!("\"{t}\" không phải số nguyên") }
    let v = i128::from_str_radix(n.0, n.1).map_err(|_| format!("{t} quá lớn"))? * am;
    if !(nho..=lon).contains(&v) { loi!("{t} ngoài khoảng {nho}..{lon}") }
    Ok(v)
}
fn so_u32(t: &str) -> Kq<u32> { Ok(so_nguyen(t, 0, u32::MAX as i128)? as u32) }
// Từ mở đầu như một số thì luôn là số, không bao giờ là tên / a word that starts like a number is never a name
fn la_so(t: &str) -> bool { t.strip_prefix(['+', '-']).unwrap_or(t).starts_with(|c: char| c.is_ascii_digit()) }
pub fn la_ten(t: &str) -> Kq<&str> { if la_so(t) || t == ":" || t.starts_with(['@', '"']) { loi!("\"{t}\" không dùng làm tên được") } else { Ok(t) } }
fn kieu(t: &str) -> Kq<u8> {
    match so_nguyen(t, 0, 255)? as u8 { k @ (V128..=I32 | FUNCREF | EXTERNREF) => Ok(k), _ => loi!("{t} không phải kiểu") }
}
fn kieu_ref(t: &str) -> Kq<u8> {
    match kieu(t)? { k @ (FUNCREF | EXTERNREF) => Ok(k), _ => loi!("{t} không phải kiểu tham chiếu") }
}
// Chữ của một từ: "..." thì bỏ ngoặc và giải \n \t \0 \\ \" \xHH (HH là số hiệu kí tự, ghi ra UTF-8) / text of a word; \xHH is a code point
fn chu(t: &str) -> Kq<String> {
    let Some(t) = t.strip_prefix('"') else { return Ok(t.into()) };
    let (mut c, mut ra) = (t[..t.len() - 1].chars(), String::new());
    while let Some(k) = c.next() {
        if k != '\\' { ra.push(k); continue }
        ra.push(match c.next() {
            Some('n') => '\n', Some('t') => '\t', Some('0') => '\0', Some(k @ ('\\' | '"')) => k,
            Some('x') => {
                let h: String = c.by_ref().take(2).collect();
                if h.len() != 2 || !h.bytes().all(|b| b.is_ascii_hexdigit()) { loi!("\\x cần hai chữ số hex") }
                u8::from_str_radix(&h, 16).unwrap() as char
            }
            k => loi!("không hiểu \\{}", k.unwrap_or(' ')),
        });
    }
    Ok(ra)
}

// Tham số, kết quả / parameters, results
type ChuKy = (Vec<u8>, Vec<u8>);
fn chu_ky(tu: &[&str]) -> Kq<ChuKy> {
    let ds = |t: &[&str]| t.iter().map(|t| kieu(t)).collect::<Kq<Vec<_>>>();
    let i = tu.iter().position(|t| *t == ":").unwrap_or(tu.len());
    Ok((ds(&tu[..i])?, ds(tu.get(i + 1..).unwrap_or(&[]))?))
}

// Dạng cũ: đúng một số nhỏ hơn 64 = từng ấy i32 / old form: exactly one number below 64 means that many i32
fn dang_cu(tu: &[&str]) -> Option<Vec<u8>> {
    let [n] = tu else { return None };
    Some(vec![I32; so_nguyen(n, 0, RONG as i128 - 1).ok()? as usize])
}

// ---- Lệnh / instructions ----

// "@253:12.1.2" -> (253, Some(12)), ["1", "2"]
pub fn tim_lenh(t: &str) -> Kq<(&'static Lenh, Vec<&str>)> {
    let mut m = t[1..].split('.');
    let ma = m.next().unwrap();
    let (b, k) = ma.split_once(':').map_or((ma, None), |(b, k)| (b, Some(k)));
    if ma.contains(|c: char| !c.is_ascii_digit() && c != ':') { loi!("\"{t}\" không phải lệnh") }
    let khoa = (so_u32(b)?, k.map(so_u32).transpose()?);
    let th: Vec<_> = m.collect();
    // Phần viết dính chỉ gồm chữ, số ASCII, gạch dưới và dấu ở đầu / glued parts are ASCII letters, digits, _ and a leading sign
    if let Some(t) = th.iter().find(|t| !t.strip_prefix(['+', '-']).unwrap_or(t).bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') || t.is_empty()) { loi!("\"{t}\" không viết dính được, hãy cách ra") }
    match LENH.iter().find(|l| (l.0 as u32, l.1) == khoa) { Some(l) => Ok((l, th)), None => loi!("không có lệnh @{ma}") }
}

// Số byte một lệnh nạp, ghi chạm tới, đọc từ tên: i64.load16_s 2, v128.load8x8_u 8, v128.load 16 / bytes touched, from the name
fn be_rong(ten: &str) -> u32 {
    let so = |s: &str| s.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse::<u32>().ok();
    let (kieu, phep) = ten.split_once('.').unwrap();
    let sau = phep.trim_start_matches(|c: char| c.is_ascii_lowercase());
    if sau.contains('x') { 8 } else { so(sau).or_else(|| so(&kieu[1..])).unwrap() / 8 }
}
// Số làn: i16x8.… 8, v128.load32_lane 4 / lanes
fn so_lan(ten: &str) -> i128 {
    match ten.split_once('.').unwrap().0.split_once('x') { Some((_, n)) => n.parse().unwrap(), None => 16 / be_rong(ten) as i128 }
}

#[derive(Default)]
struct Ten { so: u32, ten: HashMap<String, u32> }
impl Ten {
    // Hàm và biến toàn cục dùng chung một kho tên / functions and globals share one name space
    fn them(&mut self, t: Option<&str>, kia: &Ten) -> Kq<()> {
        if let Some(t) = t && (kia.ten.contains_key(t) || self.ten.insert(t.into(), self.so).is_some()) { loi!("tên \"{t}\" bị trùng") }
        self.so += 1;
        Ok(())
    }
    fn tim(&self, t: &str) -> Kq<u32> {
        if !la_so(t) { return self.ten.get(t).copied().ok_or(format!("không có tên \"{t}\"")) }
        Ok(duoi(so_u32(t)?, self.so as usize)? as u32)
    }
}
fn duoi(i: u32, so: usize) -> Kq<u64> { if (i as usize) < so { Ok(i as u64) } else { loi!("chỉ số {i} vượt quá, chỉ có {so}") } }

struct Ham { kieu: u32, bien: Vec<u8>, tham_so: usize, khoi: Vec<u8>, than: Vec<u8> }

#[derive(Default)]
struct Mo {
    dong: usize, dong_ham: usize, dang_mo: bool,
    ten_ham: Ten, ten_toan_cuc: Ten, ten_xuat: HashSet<String>,
    kieu_bang: Vec<u8>, so_doan: u32, so_du_lieu: u32,
    da_nhac: HashSet<u32>, can_nhac: Vec<(usize, u32)>,                      // hàm nhắc tới ngoài thân, hàm dùng với ref.func
    dem_du_lieu: bool, khai_dem: bool, wasi: Option<usize>, co_memory: bool, so_bo_nho: usize, khoi_dong: Option<u32>,
    kieu: Vec<ChuKy>, ham: Vec<Ham>,
    nhap: Vec<Vec<u8>>, bang: Vec<Vec<u8>>, bo_nho: Vec<Vec<u8>>, toan_cuc: Vec<Vec<u8>>, xuat: [Vec<Vec<u8>>; 2], doan: Vec<Vec<u8>>, du_lieu: Vec<Vec<u8>>,
}

impl Mo {
    fn so_kieu(&mut self, k: ChuKy) -> u32 {
        let i = self.kieu.iter().position(|x| *x == k).unwrap_or_else(|| { self.kieu.push(k); self.kieu.len() - 1 });
        i as u32
    }

    // Một lệnh: byte mã, rồi lần lượt từng toán hạng đặc tả ghi / one instruction: code bytes, then each immediate in spec order
    fn lenh(&mut self, l: &Lenh, tu: &[&str], ra: &mut Vec<u8>) -> Kq<()> {
        ra.push(l.0);
        if let Some(k) = l.1 { uleb(k as u64, ra) }
        let mut tu = tu.iter().copied().peekable();
        for (i, t) in l.3.iter().enumerate() {
            // số từ dành cho toán hạng này, sau khi chừa phần của các toán hạng sau / words left once later immediates have theirs
            let co = (tu.len() + i + 1).saturating_sub(l.3.len());
            let mut mot = || tu.next().ok_or(format!("{} thiếu toán hạng", l.2));
            match t {
                T::Zero => ra.push(0),
                T::Blocktype => match tu.by_ref().collect::<Vec<_>>()[..] {
                    [] => ra.push(RONG),
                    [t] if so_u32(t) == Ok(RONG as u32) => ra.push(RONG),
                    [t] if t != ":" => ra.push(kieu(t)?),
                    ref tu if tu.contains(&":") => { let k = chu_ky(tu)?; sleb(self.so_kieu(k) as i64, ra) }
                    _ => loi!("khối nhiều giá trị cần dấu :"),
                },
                T::Typeidx => {
                    let mut ck = vec![];
                    while let Some(t) = tu.next_if(|t| *t != ":" || !ck.contains(&":")) { ck.push(t) }
                    let k = chu_ky(&ck)?;
                    uleb(self.so_kieu(k) as u64, ra);
                }
                T::Tableidx => {
                    let b = if l.3[0] != T::Typeidx { mot()? } else if tu.next().is_some() { tu.next().ok_or("thiếu chỉ số bảng sau dấu :")? } else { "0" };
                    uleb(duoi(so_u32(b)?, self.kieu_bang.len())?, ra);
                }
                T::VecLabelidx => { uleb(co as u64, ra); for _ in 0..co { let n = self.nhan(mot()?)?; uleb(n, ra) } }
                T::Labelidx => { let n = self.nhan(mot()?)?; uleb(n, ra) }
                T::Funcidx => {
                    let h = self.ten_ham.tim(mot()?)?;
                    if l.2 == "ref.func" { self.can_nhac.push((self.dong, h)) }
                    uleb(h as u64, ra);
                }
                T::Globalidx => uleb(self.ten_toan_cuc.tim(mot()?)? as u64, ra),
                T::Localidx => uleb(duoi(so_u32(mot()?)?, self.ham.last().map_or(0, |h| h.bien.len()))?, ra),
                T::Elemidx => uleb(duoi(so_u32(mot()?)?, self.so_doan as usize)?, ra),
                T::Dataidx => { self.dem_du_lieu = true; uleb(duoi(so_u32(mot()?)?, self.so_du_lieu as usize)?, ra) }
                T::Reftype => ra.push(kieu_ref(mot()?)?),
                T::VecValtype => { ra.push(1); ra.push(kieu(mot()?)?) }
                T::Memarg => {
                    let tu_nhien = be_rong(l.2).ilog2();
                    let can_le = if co > 0 { so_u32(mot()?)? } else { tu_nhien };
                    if can_le > tu_nhien { loi!("căn lề {can_le} lớn hơn mức tự nhiên {tu_nhien} của {}", l.2) }
                    uleb(can_le as u64, ra);
                    uleb(if co > 1 { so_u32(mot()?)? as u64 } else { 0 }, ra);
                }
                T::Laneidx => ra.push(so_nguyen(mot()?, 0, so_lan(l.2) - 1)? as u8),
                T::Laneidx16 => for _ in 0..16 { ra.push(so_nguyen(mot()?, 0, 31)? as u8) },
                T::Byte16 => for _ in 0..16 { ra.push(so_nguyen(mot()?, -128, 255)? as u8) },
                T::I32 | T::I64 | T::F32 | T::F64 => hang(*t, mot()?, ra)?,
            }
        }
        if let Some(t) = tu.next() { loi!("{} thừa toán hạng \"{t}\"", l.2) }
        Ok(())
    }

    // Nhãn tính từ khối trong cùng; thân hàm là nhãn ngoài cùng / labels count from the innermost block, the function body is the outermost
    fn nhan(&self, t: &str) -> Kq<u64> { duoi(so_u32(t)?, self.ham.last().map_or(0, |h| h.khoi.len() + 1)) }

    fn than_ham(&mut self, tu: &[&str]) -> Kq<()> {
        let mut i = 0;
        while i < tu.len() {
            if !tu[i].starts_with('@') { loi!("\"{}\" không phải lệnh", tu[i]) }
            if !self.dang_mo { loi!("lệnh nằm ngoài hàm") }
            let n = tu[i + 1..].iter().position(|t| t.starts_with('@')).map_or(tu.len(), |n| i + 1 + n);
            let (l, mut th) = tim_lenh(tu[i])?;
            th.extend(&tu[i + 1..n]);
            let mut ma = vec![];
            self.lenh(l, &th, &mut ma)?;
            let h = self.ham.last_mut().unwrap();
            h.than.extend(ma);
            match l.2 {
                "block" | "loop" | "if" => h.khoi.push(l.0),
                "else" => if h.khoi.pop() == Some(4) { h.khoi.push(l.0) } else { loi!("else không nằm trong if") },
                "end" => self.dang_mo = h.khoi.pop().is_some(),
                _ => {}
            }
            i = n;
        }
        Ok(())
    }

    // Biểu thức hằng: số theo kiểu, hoặc lệnh viết dính @208.kiểu, @210.hàm, @253:12.… / constant expression
    fn bieu_thuc(&mut self, k: u8, t: &str, ra: &mut Vec<u8>) -> Kq<()> {
        if t.starts_with('@') {
            // tên hàm có thể chứa dấu chấm, nên @210.a.b là hàm "a.b" / a function name may hold a dot
            let (l, th) = match t.split_once('.') { Some((ma @ ("@208" | "@210"), a)) => (tim_lenh(ma)?.0, vec![a]), _ => tim_lenh(t)? };
            let dung = match l.2 { "ref.null" => kieu(th.first().unwrap_or(&"")) == Ok(k), "ref.func" => k == FUNCREF, "v128.const" => k == V128, _ => false };
            if !dung { loi!("{t} không dùng được cho kiểu {k}") }
            self.lenh(l, &th, ra)?;
            if l.2 == "ref.func" { self.da_nhac.insert(self.can_nhac.pop().unwrap().1); }
        } else {
            let Some(t_hang) = [T::I32, T::I64, T::F32, T::F64].get(I32.wrapping_sub(k) as usize) else { loi!("kiểu {k} không nhận số") };
            ra.push(LENH.iter().find(|l| l.3 == [*t_hang]).unwrap().0);
            hang(*t_hang, t, ra)?;
        }
        ra.push(END);
        Ok(())
    }

    // Thứ tự ghi: hàm có tên trước, rồi mới tới @0:7 / order in the file: named functions first, then @0:7
    fn xuat(&mut self, nhom: usize, loai: u8, i: u32, ten: String) -> Kq<()> {
        let mut ra = vec![];
        chuoi(ten.as_bytes(), &mut ra);
        self.co_memory |= loai == 2 && ten == "memory";
        if self.ten_xuat.contains(&ten) { loi!("tên xuất \"{ten}\" bị trùng") }
        self.ten_xuat.insert(ten);
        ra.push(loai);
        uleb(i as u64, &mut ra);
        self.xuat[nhom].push(ra);
        Ok(())
    }

    fn khai_bao(&mut self, k: &str, tu: &[&str]) -> Kq<()> {
        if self.dang_mo && k != "2" { loi!("hàm trước chưa đóng đủ @11") }
        let mut ra = vec![];
        match (k, tu) {
            ("1", [ten, ck @ ..]) => {
                let ck = dang_cu(ck).map_or_else(|| chu_ky(ck), |v| Ok((v, vec![I32])))?;
                let bien = ck.0.clone();
                let kieu = self.so_kieu(ck);
                let i = (self.nhap.len() + self.ham.len()) as u32;
                if !ten.starts_with('-') { self.xuat(0, 0, i, ten.to_string())?; self.da_nhac.insert(i); }
                self.ham.push(Ham { kieu, tham_so: bien.len(), bien, khoi: vec![], than: vec![] });
                (self.dang_mo, self.dong_ham) = (true, self.dong);
            }
            ("2", tu) => {
                let Some(h) = self.ham.last_mut().filter(|h| self.dang_mo && h.than.is_empty()) else { loi!("@0:2 phải đứng sau @0:1, trước lệnh đầu tiên") };
                h.bien.extend(dang_cu(tu).map_or_else(|| tu.iter().map(|t| kieu(t)).collect(), Ok)?);
            }
            ("3", [_, mo_dun, truong, ck @ ..]) => {
                if !self.ham.is_empty() { loi!("@0:3 phải đứng trước mọi @0:1") }
                let (mo_dun, truong, ck) = (chu(mo_dun)?, chu(truong)?, chu_ky(ck)?);
                if mo_dun == "wasi_snapshot_preview1" {
                    let Some(w) = WASI.iter().find(|w| w.0 == truong) else { loi!("WASI không có hàm {truong}") };
                    self.wasi.get_or_insert(self.dong);
                    if (w.1, w.2) != (&ck.0[..], &ck.1[..]) { loi!("{truong} phải có chữ ký {:?} : {:?}", w.1, w.2) }
                }
                chuoi(mo_dun.as_bytes(), &mut ra);
                chuoi(truong.as_bytes(), &mut ra);
                ra.push(0);
                uleb(self.so_kieu(ck) as u64, &mut ra);
                self.nhap.push(ra);
            }
            ("4", [nho, sau @ ..]) if sau.len() < 3 => {
                ra.push(sau.get(1).map_or(Ok(FUNCREF), |t| kieu_ref(t))?);
                gioi_han(nho, sau.first().filter(|t| **t != "-"), u32::MAX, &mut ra)?;
                self.bang.push(ra);
            }
            ("5", [nho, lon @ ..]) if lon.len() < 2 => {
                if !self.bo_nho.is_empty() { loi!("chỉ có một bộ nhớ") }
                gioi_han(nho, lon.first(), 65536, &mut ra)?;
                self.bo_nho.push(ra);
            }
            ("6", [k, doi, dau, ten @ ..]) if ten.len() < 2 => {
                let k = kieu(k)?;
                ra.extend([k, so_nguyen(doi, 0, 1)? as u8]);
                self.bieu_thuc(k, dau, &mut ra)?;
                self.toan_cuc.push(ra);
            }
            ("7", [_, _, _, t, ..]) | ("8", [_, t, ..]) => loi!("@0:{k} thừa toán hạng \"{t}\""),
            ("7", [loai, i, ten @ ..]) => {
                let loai = so_nguyen(loai, 0, 3)? as u8;
                let n = match loai {
                    0 => { let h = self.ten_ham.tim(i)?; self.da_nhac.insert(h); h }
                    1 => duoi(so_u32(i)?, self.kieu_bang.len())? as u32,
                    2 => duoi(so_u32(i)?, self.so_bo_nho)? as u32,
                    _ => self.ten_toan_cuc.tim(i)?,
                };
                let ten = match ten { [t] => chu(t)?, _ if la_so(i) => loi!("@0:7 cần tên xuất"), _ => i.to_string() };
                self.xuat(1, loai, n, ten)?;
            }
            ("8", [ham]) => {
                if self.khoi_dong.is_some() { loi!("chỉ có một hàm khởi động") }
                self.khoi_dong = Some(self.ten_ham.tim(ham)?);
            }
            ("9" | "9:0", tu) => self.doan(0, tu)?,
            ("11" | "11:0", tu) => self.du_lieu(0, tu)?,
            ("12", []) if !self.khai_dem => (self.khai_dem, self.dem_du_lieu) = (true, true),
            _ => match k.split_once(':') {
                Some(("9", f @ ("1" | "2" | "3" | "4" | "5" | "6" | "7"))) => self.doan(f.parse().unwrap(), tu)?,
                Some(("11", f @ ("1" | "2"))) => self.du_lieu(f.parse().unwrap(), tu)?,
                _ => loi!("khai báo @0:{k} không có hoặc sai số toán hạng"),
            },
        }
        Ok(())
    }

    // Cờ f đọc như trường bit của đặc tả: 1 = không tự vào bảng, 2 = ghi rõ bảng (hoặc chỉ khai báo), 4 = phần tử là biểu thức
    // Flag f is the specification's bit field: 1 = passive or declarative, 2 = explicit table (or declarative), 4 = expressions
    fn doan(&mut self, f: u8, tu: &[&str]) -> Kq<()> {
        let (mut ra, mut tu) = (vec![f], tu.iter());
        let mut mot = || tu.next().ok_or("thiếu toán hạng");
        let mut bang = 0;
        if f & 3 == 2 { bang = duoi(so_u32(mot()?)?, self.kieu_bang.len())?; uleb(bang, &mut ra) }
        if f & 1 == 0 { self.bieu_thuc(I32, mot()?, &mut ra)? }
        let kieu = if f > 4 { kieu_ref(mot()?)? } else { FUNCREF };
        if f & 1 == 0 && self.kieu_bang.get(bang as usize) != Some(&kieu) { loi!("không có bảng {bang} kiểu {kieu}") }
        if f & 3 != 0 { ra.push(if f & 4 == 0 { 0 } else { kieu }) }
        uleb(tu.len() as u64, &mut ra);
        for t in tu {
            if f & 4 == 0 { let h = self.ten_ham.tim(t)?; self.da_nhac.insert(h); uleb(h as u64, &mut ra) } else if t.starts_with('@') { self.bieu_thuc(kieu, t, &mut ra)? } else { loi!("\"{t}\" không phải biểu thức") }
        }
        self.doan.push(ra);
        Ok(())
    }

    fn du_lieu(&mut self, f: u8, tu: &[&str]) -> Kq<()> {
        let (mut ra, mut tu, mut byte) = (vec![f], tu.iter(), vec![]);
        let mut mot = || tu.next().ok_or("thiếu toán hạng");
        if f == 2 { uleb(duoi(so_u32(mot()?)?, 1)?, &mut ra) }
        if f != 1 {
            if self.so_bo_nho == 0 { loi!("chưa khai bộ nhớ @0:5") }
            self.bieu_thuc(I32, mot()?, &mut ra)?;
        }
        for t in tu { if t.starts_with('"') { byte.extend(chu(t)?.bytes()) } else { byte.push(so_nguyen(t, 0, 255)? as u8) } }
        chuoi(&byte, &mut ra);
        self.du_lieu.push(ra);
        Ok(())
    }

    // Lượt đầu: đếm và ghi tên, để thân hàm gọi được thứ khai báo ở sau / first pass: count and name, so bodies can refer forward
    fn dem(&mut self, k: &str, tu: &[&str]) -> Kq<()> {
        match k {
            "1" | "3" => {
                let t = la_ten(tu.first().ok_or("thiếu tên hàm")?)?;
                let t = if k == "1" { t.strip_prefix('-').unwrap_or(t) } else { t };
                self.ten_ham.them(Some(t).filter(|t| !t.is_empty()), &self.ten_toan_cuc)
            }
            "6" => self.ten_toan_cuc.them(tu.get(3).map(|t| la_ten(t)).transpose()?, &self.ten_ham),
            "5" => { self.so_bo_nho += 1; Ok(()) }
            "4" => { self.kieu_bang.push(tu.get(2).map_or(Ok(FUNCREF), |t| kieu_ref(t))?); Ok(()) }
            _ => { if k.starts_with('9') { self.so_doan += 1 } else if k.starts_with("11") { self.so_du_lieu += 1 } Ok(()) }
        }
    }

    fn ra_wasm(self) -> Vec<u8> {
        let mot_so = |n: u64| { let mut r = vec![]; uleb(n, &mut r); r };
        let kieu: Vec<_> = self.kieu.iter().map(|(v, r)| { let mut b = vec![0x60]; chuoi(v, &mut b); chuoi(r, &mut b); b }).collect();
        let ham: Vec<_> = self.ham.iter().map(|h| mot_so(h.kieu as u64)).collect();
        let ma: Vec<_> = self.ham.iter().map(|h| {
            let nhom: Vec<_> = h.bien[h.tham_so..].chunk_by(|a, b| a == b).collect();
            let mut b = mot_so(nhom.len() as u64);
            for n in nhom { uleb(n.len() as u64, &mut b); b.push(n[0]) }
            b.extend(&h.than);
            let mut r = vec![];
            chuoi(&b, &mut r);
            r
        }).collect();
        let mut ra = b"\0asm\x01\0\0\0".to_vec();
        for (id, muc) in [(1, &kieu), (2, &self.nhap), (3, &ham), (4, &self.bang), (5, &self.bo_nho), (6, &self.toan_cuc), (7, &self.xuat.concat())] { phan(id, muc, &mut ra) }
        if let Some(h) = self.khoi_dong { ra.push(8); chuoi(&mot_so(h as u64), &mut ra) }
        phan(9, &self.doan, &mut ra);
        if self.dem_du_lieu { ra.push(12); chuoi(&mot_so(self.du_lieu.len() as u64), &mut ra) }
        phan(10, &ma, &mut ra);
        phan(11, &self.du_lieu, &mut ra);
        ra
    }
}

// Hằng số: số nguyên viết có dấu hay không dấu đều được; số thực 0x… là mẫu bit thô / constants; 0x… reals are raw bits
fn hang(t: T, s: &str, ra: &mut Vec<u8>) -> Kq<()> {
    let sai = |_| format!("\"{s}\" không phải số thực");
    if matches!(t, T::F32 | T::F64) && !s.starts_with("0x") && s.contains(|c: char| !c.is_ascii_digit() && !"+-.eE".contains(c)) { loi!("\"{s}\" không phải số thực") }
    match t {
        T::I32 => sleb(so_nguyen(s, i32::MIN.into(), u32::MAX.into())? as i32 as i64, ra),
        T::I64 => sleb(so_nguyen(s, i64::MIN.into(), u64::MAX.into())? as i64, ra),
        T::F32 if s.starts_with("0x") => ra.extend(so_u32(s)?.to_le_bytes()),
        T::F64 if s.starts_with("0x") => ra.extend((so_nguyen(s, 0, u64::MAX.into())? as u64).to_le_bytes()),
        T::F32 => ra.extend(s.parse::<f32>().map_err(sai)?.to_le_bytes()),
        _ => ra.extend(s.parse::<f64>().map_err(sai)?.to_le_bytes()),
    }
    Ok(())
}

fn gioi_han(nho: &str, lon: Option<&&str>, tran: u32, ra: &mut Vec<u8>) -> Kq<()> {
    let nho = so_nguyen(nho, 0, tran.into())? as u64;
    ra.push(lon.is_some() as u8);
    uleb(nho, ra);
    if let Some(l) = lon { uleb(so_nguyen(l, nho.into(), tran.into())? as u64, ra) }
    Ok(())
}

// "@0:09:1" -> "9:1"; None nếu là lệnh / None for an instruction
fn khoa_khai_bao(t: &str) -> Option<String> {
    let gon = |s: &str| s.parse::<u32>().ok().filter(|_| !s.starts_with('+')).map_or(s.to_owned(), |n| n.to_string());
    Some(t.strip_prefix("@0:")?.split(':').map(gon).collect::<Vec<_>>().join(":"))
}

pub fn ghep(chu: &str) -> Kq<Vec<u8>> {
    let o = |i: usize| move |e: String| format!("Dòng {i}: {e}");
    let mut tu = vec![];
    for (i, d) in chu.strip_prefix('\u{feff}').unwrap_or(chu).lines().enumerate() { tu.push((i + 1, tach_tu(d).map_err(o(i + 1))?)) }
    let dong: Vec<(usize, Vec<&str>)> = tu.iter().filter(|(_, t)| !t.is_empty()).map(|(i, t)| (*i, t.iter().map(|t| &t[..]).collect())).collect();

    let mut m = Mo::default();
    for (i, tu) in &dong { if let Some(k) = khoa_khai_bao(tu[0]) { m.dem(&k, &tu[1..]).map_err(o(*i))? } }
    for (i, tu) in &dong {
        m.dong = *i;
        match khoa_khai_bao(tu[0]) { Some(k) => m.khai_bao(&k, &tu[1..]), None => m.than_ham(tu) }.map_err(o(*i))?;
    }
    if m.dang_mo { return Err(o(m.dong_ham)("hàm chưa đóng đủ @11".into())) }
    if let Some((i, h)) = m.can_nhac.iter().find(|(_, h)| !m.da_nhac.contains(h)) { return Err(o(*i)(format!("hàm {h} dùng với @210 mà chưa khai báo, thêm @0:9:3"))) }
    if let Some(i) = m.wasi && !m.co_memory { return Err(o(i)("chương trình WASI phải xuất bộ nhớ tên memory: @0:7 2 0 memory".into())) }
    Ok(m.ra_wasm())
}
