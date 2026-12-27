// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Cố ý làm hỏng từng chỗ, ở bản Rust hoặc bản JS (trên bản chép), rồi xem so.js có bắt được không.
// Breaks one place at a time, in a copy of the Rust or the JS side, and checks that so.js notices.
//   node kiem/pha.js <repo neutral-assembly>
"use strict";
const fs = require("fs"), os = require("os"), path = require("path"), cp = require("child_process");
const RUST = path.join(__dirname, ".."), REPO = path.resolve(process.argv[2]);
const PHA = [                                                   // [bên, tệp, chữ cũ, chữ mới]
  ["rust", "src/bang.rs", '(106, None, "i32.add", &[])', '(106, None, "i32.sub", &[])'],
  ["rust", "src/bang.rs", '"memory.copy", &[Zero, Zero]', '"memory.copy", &[Zero]'],
  ["rust", "src/bang.rs", '"table.init", &[Elemidx, Tableidx]', '"table.init", &[Tableidx, Elemidx]'],
  ["rust", "src/bang.rs", '("fd_seek", &[127, 126,', '("fd_seek", &[127, 127,'],
  ["rust", "src/ghep.rs", "!(-64..64)", "!(-64..65)"],
  ["rust", "src/ghep.rs", "while n > 127", "while n > 128"],
  ["rust", "src/ghep.rs", "sau.contains('x') { 8 }", "sau.contains('x') { 16 }"],
  ["rust", "src/ghep.rs", "T::F64 if s.starts_with", "T::F64 if s.starts_with(\"0X\") && s.starts_with"],
  ["rust", "src/ghep.rs", "h.khoi.len() + 1", "h.khoi.len()"],
  ["rust", "src/ghep.rs", "f & 3 != 0 { ra.push", "f & 1 != 0 { ra.push"],
  ["rust", "src/ghep.rs", "phan(9, &self.doan, &mut ra);", ""],
  ["rust", "src/nfc.rs", "hang(ra[ra.len() - 1]) < h", "hang(ra[ra.len() - 1]) <= h"],
  ["rust", "src/ghep.rs", 'T::F32 => ra.extend(s.parse::<f32>().map_err(sai)?.to_le_bytes())', 'T::F32 => ra.extend((s.parse::<f64>().map_err(sai)? as f32).to_le_bytes())'],
  ["rust", "src/ghep.rs", '("7", [_, _, _, t, ..]) | ("8"', '("8"'],
  ["rust", "src/goi.rs", "tu.strip_prefix('@').unwrap_or(&tu);", "&tu[..];"],
  ["rust", "src/goi.rs", "tu[..n].rfind('.')", "tu[..n].find('.')"],
  ["js", "src/bang-ma.js", '[0x6A, "i32.add"], [0x6B, "i32.sub"]', '[0x6A, "i32.sub"], [0x6B, "i32.add"]'],
  ["js", "src/bang-ma.js", "e.align = 3; e.bytes = 8;", "e.align = 4; e.bytes = 8;"],
  ["js", "src/leb.js", "(v === 0n && !(b & 0x40))", "v === 0n"],
  ["js", "src/ghep.js", "case \"tt\": want(2); parts.push(...idx(args[0], \"chỉ số bảng đích\"), ...idx(args[1], \"chỉ số bảng nguồn\"))", "case \"tt\": want(2); parts.push(...idx(args[1], \"chỉ số bảng đích\"), ...idx(args[0], \"chỉ số bảng nguồn\"))"],
  ["js", "src/ghep.js", "setFloat32(0, decimalForF32(s), true)", "setFloat32(0, Number(s), true)"],
  ["js", "src/goi.js", '.normalize("NFC").replace(/^@/, "")', '.normalize("NFC")'],
  ["js", "goi-gon/gon.json", '"@106": "n32.+",\n  "@107": "n32.-"', '"@106": "n32.-",\n  "@107": "n32.+"'],
  ["js", "src/ghep.js", "if (e.flag & 3) out.push(0x00)", "if (e.flag & 1) out.push(0x00)"],
];
const chay = (a, b, env) => new Promise(xong => cp.execFile(a, b, { env: { ...process.env, ...env }, maxBuffer: 1 << 28 }, (e, ra, loi) => xong({ ma: e ? e.code : 0, ra, loi })));

async function mot([ben, tep, cu, moi], i) {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "atx-pha-")), goc = ben === "rust" ? RUST : REPO;
  fs.cpSync(goc, d, { recursive: true, filter: f => !/[/\\](target|\.git|node_modules|du-lieu|demo)$/.test(f) });
  const f = path.join(d, tep), s = fs.readFileSync(f, "utf8");
  if (s.split(cu).length !== 2) throw new Error(`phép phá ${i}: không thấy đúng một chỗ "${cu}" trong ${tep}`);
  fs.writeFileSync(f, s.replace(cu, () => moi));
  let r = { ma: 0 };
  if (ben === "rust") r = await chay("cargo", ["build", "--release", "--quiet", "--bin", "atx", "--manifest-path", path.join(d, "Cargo.toml")]);
  if (r.ma) throw new Error(`phép phá ${i} không biên dịch được: ${r.loi}`);
  r = await chay("node", [path.join(ben === "rust" ? d : RUST, "kiem/so.js"), ben === "rust" ? REPO : d, "--so", "10000"], ben === "rust" ? { ATX: path.join(d, "target/release/atx") } : {});
  fs.rmSync(d, { recursive: true });
  if (r.ma && r.ma !== 3) throw new Error(`phép phá ${i} làm so.js dừng giữa chừng: ${r.loi}`);
  console.log(`${r.ma ? "bắt được" : "LỌT"}: ${ben} ${tep}: ${cu.slice(0, 60)}`);
  return !r.ma;
}
(async () => {
  let lot = 0, k = 0;
  await Promise.all(Array.from({ length: Math.min(4, os.cpus().length) }, async () => { while (k < PHA.length) { const i = k++; if (await mot(PHA[i], i)) lot++; } }));
  console.log(`${PHA.length - lot}/${PHA.length} bắt được`);
  process.exit(lot ? 1 : 0);
})();
