// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Bộ sinh mã .mam -> .lenh thứ hai, để so với bản viết bằng @_x (nhánh thuan của neutral-assembly).
// A second .mam -> .lenh generator, compared with the one written in @_x (branch thuan of neutral-assembly).
//   cat x.dat chung.mam x.mam | mam > x.lenh
// Mã lệnh lấy từ bang.rs (sinh từ đặc tả), không dùng bảng trong mam.dat. / Opcodes come from bang.rs, generated from the specification.
#[path = "../bang.rs"]
#[allow(dead_code)]
mod bang;
use std::{collections::HashMap, fmt::Write, io::{Read, Write as _}, process::exit};

type Loi<T> = Result<T, String>;
type Kieu = Option<u8>; // 127 = i32, 126 = i64, None = theo chỗ dùng / from context

#[derive(Clone)]
struct Tu { a: usize, z: usize, s: String }
#[derive(Clone, Default)]
struct Ham { ts: Vec<u8>, kq: Kieu, may: Option<String> }
enum E { So(u64), Chuoi(usize, usize), Bien(String), Nap(usize, Box<E>), Khong(Box<E>), Sang(u8, Box<E>), Goi(String, Ham, Vec<E>), Hai(String, Box<E>, Box<E>) }
use E::*;

const BAC: [&[&str]; 10] = [&["||"], &["&&"], &["|"], &["^"], &["&"], &["==", "!="], &["<", ">", "<=", ">=", "<s", ">s", "<=s", ">=s"], &["<<", ">>"], &["+", "-"], &["*", "/", "%"]];
const O: [&str; 3] = ["u8", "u32", "u64"];

fn phep(op: &str) -> &'static str {
    match op { "|" => "or", "^" => "xor", "&" => "and", "==" => "eq", "!=" => "ne", "<" => "lt_u", ">" => "gt_u", "<=" => "le_u", ">=" => "ge_u", "<s" => "lt_s", ">s" => "gt_s", "<=s" => "le_s", ">=s" => "ge_s",
        "<<" => "shl", ">>" => "shr_u", "+" => "add", "-" => "sub", "*" => "mul", "/" => "div_u", _ => "rem_u" }
}
fn ma_lenh(ten: &str) -> Option<String> {
    let l = bang::LENH.iter().find(|l| l.2 == ten)?;
    Some(l.1.map_or(format!("@{}", l.0), |n| format!("@{}:{n}", l.0)))
}
fn may(ten: &str) -> Option<Ham> {
    let (t, viec) = ten.split_once('.').unwrap_or((ten, ""));
    let k = match t { "i32" => 127, "i64" => 126, _ => 0 };
    let (ts, kq) = match (k, viec) {
        (0, _) => match ten { "unreachable" | "nop" | "drop" => (vec![], None), "memory.size" => (vec![], Some(127)), "memory.grow" => (vec![127], Some(127)), "memory.copy" | "memory.fill" => (vec![127; 3], None), _ => return None },
        (_, "const") => return None,
        (_, "eqz") => (vec![k], Some(127)),
        (127, "wrap_i64") => (vec![126], Some(127)),
        (126, "extend_i32_s" | "extend_i32_u") => (vec![127], Some(126)),
        (_, "clz" | "ctz" | "popcnt" | "extend8_s" | "extend16_s" | "extend32_s") => (vec![k], Some(k)),
        _ if viec.starts_with("load") => (vec![127], Some(k)),
        _ if viec.starts_with("store") => (vec![127, k], None),
        _ if viec == "ne" || ["eq", "lt_", "gt_", "le_", "ge_"].iter().any(|s| viec.starts_with(s)) => (vec![k; 2], Some(127)),
        _ if viec.contains("trunc") || viec.contains("reinterpret") => return None,
        _ => (vec![k; 2], Some(k)),
    };
    Some(Ham { ts, kq, may: Some(ma_lenh(ten)?) })
}
fn chu(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

fn tach(s: &str) -> Loi<(Vec<Tu>, String, String)> {
    let (mut t, mut dau, mut duoi, mut i): (Vec<Tu>, _, _, _) = (vec![], String::new(), String::new(), 0);
    while let Some(c) = s[i..].chars().next() {
        let r = &s[i..];
        let thu = |k: usize| r[1..].chars().nth(k).unwrap_or(' ');
        if (c == '#' || c == '@') && (i == 0 || s.as_bytes()[i - 1] == b'\n') {
            let d = r.lines().next().unwrap();
            if t.is_empty() { dau += d; dau.push('\n') } else { if c == '#' { duoi.push('\n') } duoi += d; duoi.push('\n') }
            i += d.len(); continue;
        }
        if c.is_ascii_whitespace() { i += 1; continue }
        if r.starts_with("//") { i += r.find('\n').unwrap_or(r.len()); continue }
        let dong = |q: char| { let mut thoat = false; r.char_indices().skip(1).find(|&(_, c)| { let x = c == q && !thoat; thoat = c == '\\' && !thoat; x }).map(|(k, _)| k + 1).ok_or(format!("thiếu dấu đóng ở byte {i}")) };
        let n = if c == '"' || c == '\'' { dong(c)? }
            else if r.starts_with("0x") { let h = r[2..].find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(r.len() - 2); if h == 0 { return Err("0x thiếu số".into()) } 2 + h }
            else if c.is_ascii_digit() { r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()) }
            else if chu(c) { r.find(|c| !chu(c) && c != '.').unwrap_or(r.len()) }
            else if !c.is_ascii() { return Err(format!("kí tự lạ {c}")) }
            else {
                let e = 1 + (thu(0) == '=') as usize;
                if "<>".contains(c) && thu(e - 1) == 's' && !chu(thu(e)) { e + 1 }
                else { 1 + ["<<", ">>", "->", "<=", ">=", "==", "!=", "&&", "||", "+=", "-=", "|="].iter().any(|p| r.starts_with(p)) as usize }
            };
        t.push(Tu { a: i, z: i + n, s: r[..n].into() });
        i += n;
    }
    Ok((t, dau, duoi))
}

// chữ sau khi mở dấu \ / text with its escapes resolved
fn mo(s: &str) -> Loi<String> {
    let (mut r, mut c) = (String::new(), s[1..s.len() - 1].chars());
    while let Some(x) = c.next() { r.push(if x != '\\' { x } else { match c.next() { Some('n') => '\n', Some('t') => '\t', Some('r') => '\r', Some(y @ ('\\' | '"' | '/')) => y, _ => return Err(format!("dấu \\ lạ trong {s}")) } }) }
    Ok(r)
}

#[derive(Default)]
struct Bo {
    s: String, t: Vec<Tu>, k: usize,
    hang: HashMap<String, u64>, toan: HashMap<String, u8>, ham: HashMap<String, Ham>, bien: Vec<(String, u8)>, kq: Kieu, vong: usize,
    chuoi: HashMap<String, (usize, usize)>, vung: usize,
    nhap: String, khai: String, ma: String, chu: String, dem: String,
}
impl Bo {
    fn tu(&self) -> &str { self.t.get(self.k).map_or("", |t| &t.s) }
    fn an(&mut self, s: &str) -> bool { let r = self.tu() == s; self.k += r as usize; r }
    fn can(&mut self, s: &str) -> Loi<()> { if self.an(s) { Ok(()) } else { Err(format!("cần {s}")) } }
    fn ten(&mut self) -> Loi<String> { let s = self.tu().to_string(); if s.starts_with(|c| chu(c) && !c.is_ascii_digit()) { self.k += 1; Ok(s) } else { Err("cần tên".into()) } }
    fn kieu(&mut self) -> Loi<u8> { match self.ten()?.as_str() { "i32" => Ok(127), "i64" => Ok(126), _ => Err("kiểu lạ".into()) } }
    fn cuc_bo(&self, s: &str) -> Option<(usize, u8)> { self.bien.iter().position(|b| b.0 == s).map(|i| (i, self.bien[i].1)) }
    fn kieu_bien(&self, s: &str) -> Loi<u8> { self.cuc_bo(s).map(|b| b.1).or(self.toan.get(s).copied()).ok_or(format!("chưa khai {s}")) }

    fn bac(&mut self, b: usize) -> Loi<E> {
        if b == 10 { return self.don() }
        let mut a = self.bac(b + 1)?;
        while BAC[b].contains(&self.tu()) {
            let op = self.tu().to_string(); self.k += 1;
            let c = self.bac(b + 1)?;
            a = match (&a, &c, op.as_str()) { (So(x), So(y), "+") => So(x.wrapping_add(*y)), (So(x), So(y), "-") => So(x.wrapping_sub(*y)), (So(x), So(y), "*") => So(x.wrapping_mul(*y)), (So(x), So(y), "|") => So(x | y), _ => Hai(op, a.into(), c.into()) };
        }
        Ok(a)
    }
    fn bt(&mut self) -> Loi<E> { self.bac(0) }
    fn don(&mut self) -> Loi<E> {
        if self.an("!") { return Ok(Khong(self.don()?.into())) }
        let s = self.tu().to_string();
        let mut e = if self.an("(") { let e = self.bt()?; self.can(")")?; e } else {
            self.k += 1;
            match s.chars().next() {
                Some(c) if c.is_ascii_digit() => { let (h, g) = s.strip_prefix("0x").map_or((&s[..], 10), |h| (h, 16)); So(h.chars().fold(0u64, |v, c| v.wrapping_mul(g).wrapping_add(c.to_digit(16).unwrap() as u64))) }
                Some('\'') => { let m = mo(&s)?; let mut c = m.chars(); match (c.next(), c.next()) { (Some(x), None) => So(x as u64), _ => return Err("kí tự hỏng".into()) } }
                Some('"') => {
                    if !self.chuoi.contains_key(&s) { let n = mo(&s)?.len(); writeln!(self.chu, "@0:11 {} {s}", self.vung).unwrap(); self.chuoi.insert(s.clone(), (self.vung, n)); self.vung += n }
                    let (p, n) = self.chuoi[&s]; Chuoi(p, n)
                }
                Some(c) if chu(c) => {
                    if let Some(i) = O.iter().position(|o| *o == s) { self.can("[")?; let a = self.bt()?; self.can("]")?; Nap(i, a.into()) }
                    else if self.an("(") {
                        let (h, mut a) = (self.ham.get(&s).cloned().or_else(|| may(&s)).ok_or(format!("chưa khai {s}"))?, vec![]);
                        while !self.an(")") { a.push(self.bt()?); if self.tu() != ")" { self.can(",")? } }
                        if a.iter().map(|x| 1 + matches!(x, Chuoi(..)) as usize).sum::<usize>() != h.ts.len() { return Err(format!("{s}: sai số đối số")) }
                        Goi(s, h, a)
                    }
                    else if let Some(v) = self.hang.get(&s) { So(*v) } else { self.kieu_bien(&s)?; Bien(s) }
                }
                _ => return Err("cần biểu thức".into()),
            }
        };
        while self.an("as") { e = Sang(self.kieu()?, e.into()) }
        Ok(e)
    }

    fn kieu_cua(&self, e: &E) -> Loi<Kieu> {
        Ok(match e {
            So(_) | Chuoi(..) => None, Bien(s) => Some(self.kieu_bien(s)?), Nap(i, _) => Some(if *i == 2 { 126 } else { 127 }), Khong(_) => Some(127), Sang(t, _) => Some(*t), Goi(_, h, _) => h.kq,
            Hai(op, a, b) => if op == "&&" || op == "||" || phep(op).starts_with(['e', 'n', 'l', 'g']) { Some(127) } else { self.kieu_cua(a)?.or(self.kieu_cua(b)?).or(Some(127)) },
        })
    }
    // mỗi kết quả là một chuỗi mã, cách nhau một dấu cách / codes separated by one space
    fn sinh(&self, e: &E, muon: Kieu) -> Loi<String> {
        let co = self.kieu_cua(e)?;
        if muon.is_some() && (co.is_some() && co != muon || co.is_none() && matches!(e, Goi(..))) { return Err("sai kiểu".into()) }
        let t = co.or(muon).unwrap_or(127);
        let l = |t: u8, viec: &str| ma_lenh(&format!("{}.{viec}", if t == 126 { "i64" } else { "i32" })).unwrap();
        Ok(match e {
            So(v) => if t == 126 { format!("@66 {}", *v as i64) } else { format!("@65 {}", *v as i32) },
            Chuoi(p, n) => format!("@65 {p} @65 {n}"),
            Bien(s) => self.cuc_bo(s).map_or(format!("@35 {s}"), |b| format!("@32 {}", b.0)),
            Nap(i, a) => { let (d, o) = self.dia_chi(a, *i)?; format!("{d} {}{o}", l(t, ["load8_u", "load", "load"][*i])) }
            Khong(a) => format!("{} {}", self.sinh(a, None)?, l(self.kieu_cua(a)?.unwrap_or(127), "eqz")),
            Sang(_, a) => { let tu = self.kieu_cua(a)?.unwrap_or(t); let m = self.sinh(a, Some(tu))?; if tu == t { m } else { format!("{m} {}", l(t, if t == 126 { "extend_i32_u" } else { "wrap_i64" })) } }
            Goi(s, h, a) => {
                let (mut r, mut i) = (String::new(), 0);
                for x in a { r += &self.sinh(x, Some(h.ts[i]))?; r.push(' '); i += 1 + matches!(x, Chuoi(..)) as usize }
                r + &h.may.clone().unwrap_or(format!("@16 {s}"))
            }
            Hai(op, a, b) if op == "&&" => format!("{} @4 127 {} @5 @65 0 @11", self.sinh(a, Some(127))?, self.sinh(b, Some(127))?),
            Hai(op, a, b) if op == "||" => format!("{} @4 127 @65 1 @5 {} @11", self.sinh(a, Some(127))?, self.sinh(b, Some(127))?),
            Hai(op, a, b) => { let v = self.kieu_cua(a)?.or(self.kieu_cua(b)?).unwrap_or(127); format!("{} {} {}", self.sinh(a, Some(v))?, self.sinh(b, Some(v))?, l(v, phep(op))) }
        })
    }
    // địa chỉ, và phần " căn lề độ lệch" nếu cộng số cố định / the address, and " align offset" for a constant offset
    fn dia_chi(&self, a: &E, i: usize) -> Loi<(String, String)> {
        if let Hai(op, x, y) = a && op == "+" && let So(n) = **y { return Ok((self.sinh(x, Some(127))?, format!(" {} {}", [0, 2, 3][i], n as i64))) }
        Ok((self.sinh(a, Some(127))?, String::new()))
    }

    fn dong(&mut self, d: usize, m: &str, goc: Option<(usize, usize)>) {
        let m = "  ".repeat(d) + m;
        let Some((a, z)) = goc else { self.dem += &m; self.dem.push('\n'); return };
        let (mut cu, mut r) = (self.s[a..z].to_string(), String::new());
        while let Some(i) = cu.find("//") { r += cu[..i].trim_end(); cu = cu[i..].find('\n').map_or(String::new(), |j| cu[i + j..].into()) }
        r += &cu;
        writeln!(self.dem, "{m:46}  # {}", r.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap();
    }
    fn dau(&self) -> usize { self.t.get(self.k).map_or(self.s.len(), |t| t.a) }
    fn cuoi(&mut self, d: usize, i: usize, m: &str) -> Loi<()> { self.can(";")?; let z = self.t[self.k - 1].z; self.dong(d, m, Some((i, z))); Ok(()) }
    fn gan(&self, s: &str, op: &str, e: E) -> Loi<String> {
        let e = if op.is_empty() { e } else { Hai(op.into(), Bien(s.into()).into(), e.into()) };
        Ok(format!("{} {}", self.sinh(&e, Some(self.kieu_bien(s)?))?, self.cuc_bo(s).map_or(format!("@36 {s}"), |b| format!("@33 {}", b.0))))
    }
    fn khoi(&mut self, d: usize) -> Loi<()> { self.can("{")?; while !self.an("}") { self.cau(d)? } Ok(()) }
    fn neu(&mut self, d: usize, i: usize, dau: &str) -> Loi<()> {
        let e = self.bt()?; let m = format!("{dau}{} @4 64", self.sinh(&e, Some(127))?);
        let z = self.dau(); self.dong(d, &m, Some((i, z))); self.vong += 1; self.khoi(d + 1)
    }
    fn cau(&mut self, d: usize) -> Loi<()> {
        let i = self.dau();
        if self.an("let") {
            let s = self.ten()?; let k = if self.an(":") { Some(self.kieu()?) } else { None };
            self.can("=")?; let e = self.bt()?; let t = k.or(self.kieu_cua(&e)?).unwrap_or(127);
            match self.cuc_bo(&s) { Some((_, c)) if c != t => return Err(format!("đổi kiểu {s}")), None => self.bien.push((s.clone(), t)), _ => {} }
            let m = self.gan(&s, "", e)?; return self.cuoi(d, i, &m);
        }
        if self.an("if") {
            let mut n = 1; self.neu(d, i, "")?;
            while self.an("else") {
                let j = self.t[self.k - 1].a;
                if self.an("if") { self.neu(d, j, "@5 ")?; n += 1 } else { let z = self.dau(); self.dong(d, "@5", Some((j, z))); self.khoi(d + 1)?; break }
            }
            self.vong -= n; self.dong(d, &vec!["@11"; n].join(" "), None); return Ok(());
        }
        if self.an("while") {
            let e = self.bt()?; let m = if matches!(e, So(1)) { String::new() } else { format!(" {} @69 @13 1", self.sinh(&e, Some(127))?) };
            let z = self.dau(); self.dong(d, &format!("@2 64 @3 64{m}"), Some((i, z)));
            let cu = std::mem::take(&mut self.vong); self.khoi(d + 1)?; self.vong = cu; self.dong(d, "@12 0 @11 @11", None); return Ok(());
        }
        if self.an("break") { return self.cuoi(d, i, &format!("@12 {}", self.vong + 1)) }
        if self.an("continue") { return self.cuoi(d, i, &format!("@12 {}", self.vong)) }
        if self.an("return") {
            let mut m = String::new();
            if self.tu() != ";" { let e = self.bt()?; m = self.sinh(&e, self.kq)? + " " }
            if d > 1 || self.t.get(self.k + 1).is_none_or(|t| t.s != "}") { m += "@15" }
            return self.cuoi(d, i, &m);
        }
        if let Some(w) = O.iter().position(|o| *o == self.tu()) {
            self.k += 1; self.can("[")?; let a = self.bt()?; self.can("]")?; self.can("=")?; let e = self.bt()?;
            let (c, o) = self.dia_chi(&a, w)?; let m = format!("{c} {} {}{o}", self.sinh(&e, Some(if w == 2 { 126 } else { 127 }))?, ["@58", "@54", "@55"][w]);
            return self.cuoi(d, i, &m);
        }
        let s = self.ten()?;
        if self.tu() == "(" {
            self.k -= 1; let e = self.don()?;
            if !matches!(&e, Goi(_, h, _) if h.may.is_some() || h.kq.is_none()) { return Err(format!("bỏ quên kết quả của {s}")) }
            let m = self.sinh(&e, None)?; return self.cuoi(d, i, &m);
        }
        let op = self.tu().to_string(); self.k += 1;
        if !["=", "+=", "-=", "|="].contains(&op.as_str()) { return Err("cần phép gán".into()) }
        let e = self.bt()?; let m = self.gan(&s, &op[..op.len() - 1], e)?; self.cuoi(d, i, &m)
    }

    // đầu hàm: tên, tên các đối số / a header: its name and parameter names
    fn dau_ham(&mut self) -> Loi<(String, Vec<(String, u8)>)> {
        let (s, mut h, mut tt) = (self.ten()?, Ham::default(), vec![]); self.can("(")?;
        while !self.an(")") {
            let a = self.ten()?;
            let t = match a.as_str() { "i32" => 127, "i64" => 126, _ => { let t = if self.an(":") { self.kieu()? } else { 127 }; tt.push((a, t)); t } };
            h.ts.push(t); if self.tu() != ")" { self.can(",")? }
        }
        if self.an("->") { h.kq = Some(self.kieu()?) }
        self.ham.insert(s.clone(), h); Ok((s, tt))
    }
    fn chu_ky(&self, s: &str) -> String { let h = &self.ham[s]; h.ts.iter().map(|t| format!("{t} ")).collect::<String>() + ":" + &h.kq.map_or(String::new(), |k| format!(" {k}")) }
    fn khai_bao(&mut self) -> Loi<bool> {
        if self.an("const") { let s = self.ten()?; self.can("=")?; let So(v) = self.bt()? else { return Err("cần hằng số".into()) }; self.hang.insert(s, v); }
        else if self.an("var") { loop {
            let s = self.ten()?; let t = if self.an(":") { self.kieu()? } else { 127 };
            if self.toan.insert(s.clone(), t).is_none() { writeln!(self.khai, "@0:6 {t} 1 0 {s}").unwrap() }
            if !self.an(",") { break }
        } }
        else if self.an("import") { let co = self.ham.contains_key(self.tu()); let (s, _) = self.dau_ham()?; if !co { let k = self.chu_ky(&s); writeln!(self.nhap, "@0:3 {s} wasi_snapshot_preview1 {s} {k}").unwrap() } }
        else { return Ok(false) }
        self.can(";")?; Ok(true)
    }
    fn ham(&mut self) -> Loi<()> {
        let truoc = if self.k > 0 { self.t[self.k - 1].z } else { 0 };
        self.ma.push('\n');
        for l in self.s[truoc..self.dau()].lines() { if let Some(c) = l.trim().strip_prefix("//") { writeln!(self.ma, "#{c}").unwrap() } }
        let xuat = self.an("export"); self.can("fn")?;
        self.bien.clear(); let (s, tt) = self.dau_ham()?;
        for (i, t) in tt.iter().enumerate() { if tt[..i].iter().any(|x| x.0 == t.0) { return Err(format!("trùng tên {}", t.0)) } }
        let n = tt.len(); self.bien = tt; self.kq = self.ham[&s].kq; self.vong = 0; self.dem.clear(); self.khoi(1)?;
        let ten = |b: &[(String, u8)]| if b.is_empty() { String::new() } else { "   # ".to_string() + &b.iter().map(|b| b.0.as_str()).collect::<Vec<_>>().join(", ") };
        writeln!(self.ma, "@0:1 {}{s} {}{}", if xuat { "" } else { "-" }, self.chu_ky(&s), ten(&self.bien[..n])).unwrap();
        if self.bien.len() > n { writeln!(self.ma, "@0:2{}{}", self.bien[n..].iter().map(|b| format!(" {}", b.1)).collect::<String>(), ten(&self.bien[n..])).unwrap() }
        self.ma += &self.dem; self.ma += "@11\n"; Ok(())
    }
    fn tat_ca(&mut self) -> Loi<usize> {
        while self.k < self.t.len() { if self.an("fn") { if self.ham.contains_key(self.tu()) { return Err(format!("trùng tên {}", self.tu())) } self.dau_ham()?; } else if !self.khai_bao()? { self.k += 1 } }
        let h = |t: &str| self.hang.get(t).map(|v| *v as usize).ok_or(format!("thiếu const {t}"));
        let het = h("HEAP")?; self.vung = h("STRINGS")?; self.k = 0;
        while self.k < self.t.len() { if !self.khai_bao()? { self.ham()? } }
        if self.vung + 1024 > het { return Err("vùng chuỗi tràn".into()) }
        Ok(het)
    }
}

fn main() {
    let mut s = String::new();
    let r = std::io::stdin().read_to_string(&mut s).map_err(|e| e.to_string()).and_then(|_| tach(&s)).and_then(|(t, dau, duoi)| {
        let mut b = Bo { s, t, ..Default::default() };
        let het = b.tat_ca().map_err(|e| format!("dòng {}: {e} (gặp {:?})", b.s[..b.dau()].matches('\n').count() + 1, b.tu()))?;
        Ok(format!("{dau}\n{}@0:5 {} 4096\n@0:7 2 0 memory\n{}{}\n# Chuỗi / strings\n{}{duoi}", b.nhap, het.div_ceil(65536), b.khai, b.ma, b.chu))
    });
    match r { Ok(x) => std::io::stdout().write_all(x.as_bytes()).unwrap(), Err(e) => { eprintln!("Lỗi: {e}"); exit(1) } }
}
