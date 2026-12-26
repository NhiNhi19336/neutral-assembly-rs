// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Sinh src/bang.rs từ văn bản đặc tả: 437 lệnh (WebAssembly 2.0), 46 hàm WASI preview1, bảng NFC của Unicode.
// Generates src/bang.rs from specification text: 437 instructions, 46 WASI functions, the Unicode NFC data.
// Nguồn và sha256 ở README / sources and sha256 are in the README.
//   cargo run --bin tao-bang <thư-mục-đặc-tả> > src/bang.rs
use std::{collections::HashMap, fmt::Write, fs};

// ---- Lệnh / instructions: "\hex{FD}~~84{:}\Bu32~~m{:}\Bmemarg~l{:}\Blaneidx &\Rightarrow& \V128.\LOAD\K{8\_lane}~m~l \\" ----

// ".. |VADD| mathdef:: \xref{...}{...}{\K{add}}" -> VADD: add
fn doc_macro(def: &str) -> HashMap<&str, String> {
    def.lines().filter_map(|l| {
        let (ten, sau) = l.strip_prefix(".. |")?.split_once("| mathdef::")?;
        Some((ten, sau.trim_end().rsplit_once("{\\K{")?.1.strip_suffix("}}")?.replace("\\_", "_").replace("{.}", ".")))
    }).collect()
}

// "\I32.\TRUNC\K{\_sat\_}\F32\K{\_s}" -> i32.trunc_sat_f32_s
fn ten_lenh(mut s: &str, m: &HashMap<&str, String>) -> String {
    let mut ra = String::new();
    while !s.is_empty() {
        if let Some(k) = s.strip_prefix("\\K{") {
            let (chu, sau) = k.split_once('}').unwrap();
            ra += &chu.replace("\\_", "_");
            s = sau;
        } else if let Some(k) = s.strip_prefix('\\') {
            let n = k.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(k.len());
            ra += m.get(&k[..n]).unwrap_or_else(|| panic!("không thấy macro {}", &k[..n]));
            s = &k[n..];
        } else {
            ra.push(s.chars().next().unwrap());
            s = &s[1..];
        }
    }
    ra
}

fn lenh(rst: &str, m: &HashMap<&str, String>) -> Vec<(u8, Option<u32>, String, Vec<String>)> {
    let mut bang = Vec::new();
    // Một luật có thể trải nhiều dòng: gộp tới khi gặp dấu suy ra / a rule may span lines: join until the arrow
    let (mut gom, mut trong_lenh) = (String::new(), false);
    for l in rst.lines().map(str::trim) {
        if l.starts_with("\\production{") { trong_lenh = l.starts_with("\\production{instruction}"); continue }
        if !trong_lenh || gom.is_empty() && !l.starts_with("\\hex{") { continue }
        gom += l;
        let Some((trai, phai)) = gom.split_once("&\\Rightarrow&") else { continue };
        let phai = phai.split("\\\\").next().unwrap().trim();
        // Chữ hoa bên phải là tên lệnh; byte bên trái (trừ byte 00 đi kèm) là mã, đúng thứ tự đó
        // Upper-case macros on the right are names; bytes on the left (except trailing 00) are codes, in the same order
        let ten: Vec<_> = phai.split('~').filter(|t| t.starts_with('\\') && t[1..].starts_with(|c: char| c.is_ascii_uppercase()) && !t.starts_with("\\X{")).collect();
        let ten: Vec<_> = if phai.contains("\\ELSE~\\epsilon") { vec![ten[0], ten[2]] } else { ten };
        let mut moi: Vec<(u8, Option<u32>, Vec<String>)> = Vec::new();
        for t in trai.split('~').map(str::trim).filter(|t| !t.is_empty()) {
            if let Some(h) = t.strip_prefix("\\hex{") {
                let b = u8::from_str_radix(&h[..2], 16).unwrap();
                if b == 0 && !moi.is_empty() { moi.last_mut().unwrap().2.push("Zero".into()) } else { moi.push((b, None, vec![])) }
            } else if let Some(k) = t.strip_suffix("{:}\\Bu32") {
                moi.last_mut().unwrap().1 = Some(k.parse().unwrap());
            } else if !t.contains("\\Binstr") {
                // "x{:}\Btableidx" -> Tableidx, "l^\ast{:}\Bvec(\Blabelidx)" -> VecLabelidx, "(b{:}\Bbyte)^{16}" -> Byte16
                let (_, k) = t.split_once("\\B").unwrap();
                let hoa = |s: &str| s[..1].to_uppercase() + &s[1..];
                moi.last_mut().unwrap().2.push(match (k.strip_prefix("vec(\\B"), k.strip_suffix(")^{16}")) {
                    (Some(v), _) => format!("Vec{}", hoa(v.trim_end_matches(')'))),
                    (_, Some(v)) => format!("{}16", hoa(v)),
                    _ => hoa(k),
                });
            }
        }
        assert_eq!(moi.len(), ten.len(), "{gom}");
        for ((b, k, th), t) in moi.into_iter().zip(ten) {
            let dong = (b, k, ten_lenh(t, m), th);
            if !bang.contains(&dong) { bang.push(dong) }
        }
        gom.clear();
    }
    bang.sort_by_key(|d| (d.0, d.1));
    for c in bang.windows(2) { assert!((c[0].0, c[0].1) != (c[1].0, c[1].1), "trùng mã: {c:?}") }
    bang
}

// ---- WASI: đọc witx (biểu thức ngoặc) rồi hạ kiểu xuống WebAssembly lõi / read witx and lower types to core wasm ----

enum S { Chu(String), Ds(Vec<S>) }
impl S {
    fn ds(&self) -> &[S] { if let S::Ds(d) = self { d } else { &[] } }
    fn chu(&self) -> &str { if let S::Chu(c) = self { c } else { "" } }
    fn dau(&self) -> &str { self.ds().first().map_or("", S::chu) }
}

fn doc_s(witx: &str) -> Vec<S> {
    let sach: String = witx.lines().map(|l| l.split(";;").next().unwrap().to_owned() + "\n").collect();
    let mut chong = vec![vec![]];
    for t in sach.replace('(', " ( ").replace(')', " ) ").split_whitespace() {
        match t {
            "(" => chong.push(vec![]),
            ")" => { let d = chong.pop().unwrap(); chong.last_mut().unwrap().push(S::Ds(d)) }
            _ => chong.last_mut().unwrap().push(S::Chu(t.trim_matches('"').into())),
        }
    }
    chong.pop().unwrap()
}

fn ha(t: &S, kieu: &HashMap<&str, &S>) -> Vec<u8> {
    match (t.chu(), t.dau()) {
        ("u64" | "s64", _) => vec![126],
        ("u8" | "u16" | "u32" | "s8" | "s16" | "s32", _) => vec![127],
        ("string", _) | (_, "list") => vec![127, 127],                      // con trỏ, độ dài / pointer, length
        ("", "flags") if t.ds()[1].ds()[2].chu() == "u64" => vec![126],
        ("", "enum" | "flags" | "handle" | "record" | "union" | "@witx") => vec![127],
        (ten, _) => ha(kieu.get(ten).unwrap_or_else(|| panic!("kiểu witx lạ: {ten}{}", t.dau())), kieu),
    }
}

fn wasi(kieu: &[S], ham: &[S]) -> Vec<(String, Vec<u8>, Vec<u8>)> {
    let kieu: HashMap<_, _> = kieu.iter().filter(|d| d.dau() == "typename").map(|d| (d.ds()[1].chu(), &d.ds()[2])).collect();
    let mo_dun = ham.iter().find(|d| d.dau() == "module").unwrap();
    mo_dun.ds().iter().filter(|d| d.dau() == "@interface").map(|d| {
        let (mut vao, mut ra) = (vec![], vec![]);
        for p in d.ds() {
            match p.dau() {
                "param" => vao.extend(ha(&p.ds()[2], &kieu)),
                "result" => {                                                // (expected T (error $errno)): T thành con trỏ ra / T becomes out-pointers
                    ra.push(127);
                    for t in p.ds()[2].ds()[1..].iter().filter(|t| t.dau() != "error") {
                        vao.resize(vao.len() + if t.dau() == "tuple" { t.ds().len() - 1 } else { 1 }, 127);
                    }
                }
                _ => {}
            }
        }
        (d.ds()[2].ds()[1].chu().into(), vao, ra)
    }).collect()
}

// ---- Unicode NFC: "0300..0314:230" hạng dấu, "00C0=0041 0300" ghép hai chiều, "0340>0300" chỉ phân rã / class, two-way, one-way ----

type Nfc = (Vec<(u32, u32, u8)>, Vec<(u32, u32, u32, bool)>);
fn nfc(chu: &str) -> Nfc {
    let hex = |s: &str| u32::from_str_radix(s, 16).unwrap();
    let (mut hang, mut cap) = (vec![], vec![]);
    for l in chu.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_hexdigit())) {
        let i = l.find([':', '=', '>']).unwrap();
        let (ma, sau) = (&l[..i], &l[i + 1..]);
        if l[i..].starts_with(':') {
            let (a, b) = ma.split_once("..").unwrap_or((ma, ma));
            hang.push((hex(a), hex(b), sau.parse().unwrap()));
        } else {
            let (a, b) = sau.split_once(' ').unwrap_or((sau, "0"));
            cap.push((hex(ma), hex(a), hex(b), l[i..].starts_with('=')));
        }
    }
    hang.sort();
    cap.sort();
    (hang, cap)
}

fn main() {
    let d = std::env::args().nth(1).expect("tao-bang <thư-mục-đặc-tả>");
    let doc = |f: &str| fs::read_to_string(format!("{d}/{f}")).unwrap_or_else(|e| panic!("{d}/{f}: {e}"));
    let def = doc("macros.def");
    let lenh = lenh(&doc("instructions.rst"), &doc_macro(&def));
    let wasi = wasi(&doc_s(&doc("typenames.witx")), &doc_s(&doc("wasi_snapshot_preview1.witx")));
    let mut loai: Vec<_> = lenh.iter().flat_map(|l| l.3.clone()).collect();
    loai.sort();
    loai.dedup();
    let mut ra = String::from("// Sinh bằng src/bin/tao-bang.rs từ đặc tả, đừng sửa tay / generated from the specification, do not edit\n\n");
    writeln!(ra, "// Toán hạng, gọi theo tên trong đặc tả / immediates, named as in the specification\n#[derive(Clone, Copy, PartialEq)]\npub enum T {{ {} }}\nuse T::*;\n", loai.join(", ")).unwrap();
    writeln!(ra, "// (byte, số sau tiền tố, tên, toán hạng) / (byte, number after a prefix, name, immediates)\npub type Lenh = (u8, Option<u32>, &'static str, &'static [T]);\npub const LENH: [Lenh; {}] = [", lenh.len()).unwrap();
    for (b, k, t, th) in &lenh { writeln!(ra, "    ({b}, {k:?}, {t:?}, &[{}]),", th.join(", ")).unwrap() }
    writeln!(ra, "];\n\n// (tên, tham số, kết quả) / (name, parameters, results)\npub const WASI: [(&str, &[u8], &[u8]); {}] = [", wasi.len()).unwrap();
    for (t, v, r) in &wasi { writeln!(ra, "    ({t:?}, &{v:?}, &{r:?}),").unwrap() }
    let (hang, cap) = nfc(&doc("nfc.txt"));
    writeln!(ra, "];\n\n// (đầu, cuối, hạng dấu) / (first, last, combining class)\npub const HANG: [(u32, u32, u8); {}] = [", hang.len()).unwrap();
    for h in hang.chunks(8) { writeln!(ra, "    {},", h.iter().map(|h| format!("{h:?}")).collect::<Vec<_>>().join(", ")).unwrap() }
    writeln!(ra, "];\n\n// (chữ, phần đầu, phần sau hoặc 0, có ghép lại không) / (character, first, second or 0, recomposes)\npub const CAP: [(u32, u32, u32, bool); {}] = [", cap.len()).unwrap();
    for c in cap.chunks(6) { writeln!(ra, "    {},", c.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>().join(", ")).unwrap() }
    print!("{ra}];\n");
}
