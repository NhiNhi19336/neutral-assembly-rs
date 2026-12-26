// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
//   atx [--goi gói.json] tệp.lenh…     ghép mỗi tệp ra .wasm cạnh nó / assemble each file to a .wasm next to it
mod bang;
mod ghep;
mod goi;
mod nfc;

use std::{env, fs, process::exit};

fn main() {
    let mut tep: Vec<_> = env::args().skip(1).collect();
    let doc = |f: &str| fs::read_to_string(f).map_err(|e| e.to_string());
    let goi = if tep.len() > 1 && tep[0] == "--goi" {
        let g = doc(&tep[1]).and_then(|j| goi::doc(&j)).unwrap_or_else(|e| { eprintln!("{}: Lỗi: {e}", tep[1]); exit(1) });
        tep.drain(..2);
        Some(g)
    } else { None };
    if tep.is_empty() { eprintln!("atx [--goi gói.json] tệp.lenh…"); exit(2) }
    let mut ma = 0;
    for f in &tep {
        let ghi = |b| fs::write(f.strip_suffix(".lenh").unwrap_or(f).to_owned() + ".wasm", b).map_err(|e| e.to_string());
        let chu = doc(f).and_then(|s| goi.as_ref().map_or(Ok(s.clone()), |g| goi::ve_ma(&s, g)));
        if let Err(e) = chu.and_then(|s| ghep::ghep(&s)).and_then(ghi) { eprintln!("{f}: Lỗi: {e}"); ma = 1 }
    }
    exit(ma)
}
