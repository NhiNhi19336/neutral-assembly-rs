// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// So bản Rust với bản JS của @_x: cùng một bài phải ra .wasm trùng từng byte, hoặc cùng báo lỗi.
// Compares the Rust and JS assemblers: same source, same .wasm bytes, or both report an error.
//   node kiem/so.js <repo neutral-assembly> [--hat 1] [--so 20000] [--goi gon.json] [--kho thư-mục-bài-đã-ghi]
// Rust báo lỗi mà JS nhận chỉ được tính là khớp khi chính WebAssembly cũng từ chối tệp JS ghép ra (vd. nhãn ngoài khoảng).
// A Rust error where JS accepts only counts as agreement when WebAssembly itself rejects the JS output.
"use strict";
const fs = require("fs"), os = require("os"), path = require("path"), cp = require("child_process");
const REPO = path.resolve(process.argv[2] || "."), opt = (k, d) => { const i = process.argv.indexOf(k); return i < 0 ? d : process.argv[i + 1]; };
const nap = f => require(path.join(REPO, "src", f));
const { assemble } = nap("ghep.js"), { disassemble } = nap("tach.js"), { join } = nap("noi.js"), G = nap("goi.js"), BM = nap("bang-ma.js");
const ATX = process.env.ATX || path.join(__dirname, "../target/release/atx");

// ---- Bài lấy từ repo / sources from the repo ----
const doc = f => fs.readFileSync(path.join(REPO, f), "utf8");
const liet = d => fs.readdirSync(path.join(REPO, d), { withFileTypes: true }).flatMap(e => {
  const f = path.join(d, e.name);
  return e.isDirectory() ? (/^(\.git|node_modules|chip)$/.test(f) ? [] : liet(f)) : f.endsWith(".lenh") ? [f] : [];
});
const LIB = ["mem", "math", "vec", "str", "alloc", "io", "audio", "big"].map(n => ({ name: n, text: doc(`lib/${n}.lenh`) }));
const LOI = { name: "loi", text: doc("hien-thi/life-loi.lenh") };
const tepRepo = liet("").map(f => {
  const s = doc(f);
  if (f.startsWith("lib")) return [f, join({ name: f, text: "@0:5 1\n@0:7 2 0 memory\n" + s }, LIB.filter(l => !f.includes(l.name))).text];
  return [f, /life-(khung|tty)/.test(f) ? join({ name: f, text: s }, [LOI]).text : s];
});

// ---- Bài ngẫu nhiên có hạt giống / seeded random sources ----
let hat = Number(opt("--hat", 1)) >>> 0;
const rnd = n => { hat = hat + 0x6D2B79F5 >>> 0; let t = Math.imul(hat ^ hat >>> 15, hat | 1); t ^= t + Math.imul(t ^ t >>> 7, t | 61); return ((t ^ t >>> 14) >>> 0) % n; };
const lay = a => a[rnd(a.length)], day = (n, f) => Array.from({ length: n }, f).join(" ");
const KIEU = ["127", "126", "125", "124", "123", "112", "111"], TEN = ["a", "b", "cộng", "x.y", "g1", "dem"];
const SO = ["0", "1", "2", "3", "7", "15", "16", "31", "32", "63", "64", "127", "128", "255", "256", "16383", "16384", "65536", "2147483647", "2147483648", "4294967295", "4294967296",
  "9223372036854775807", "9223372036854775808", "18446744073709551615", "18446744073709551616", "-1", "-64", "-65", "-128", "-129", "-2147483648", "-2147483649", "-9223372036854775808", "-9223372036854775809", "0x7f", "0xFFFFFFFF", "-0x80", "+5", "007"];
const THUC = () => lay([() => lay(SO), () => (rnd(2) ? "-" : "") + rnd(1e6) + "." + rnd(1e9), () => rnd(1e9) + "e" + (rnd(700) - 350), () => "0x" + rnd(2 ** 32).toString(16), () => lay(["1.", ".5", "-0.0", "1e400", "nan", "inf", "1e", ".", "+2.5E-3", "0x1p3"])])();
const nho = () => String(rnd(4)), ky = () => `${day(rnd(4), () => lay(KIEU))} : ${day(rnd(3), () => lay(KIEU))}`;
const ham = () => rnd(3) ? lay(TEN) : nho();
const TOAN_HANG = { bt: () => lay(["", "64", lay(KIEU), ky()]), lbl: nho, brt: () => day(1 + rnd(4), nho), fn: ham, ci: () => ky() + lay(["", " : " + nho()]), loc: nho, glb: ham,
  mem: () => lay(["", nho(), nho() + " " + lay(SO)]), i32: () => lay(SO), i64: () => lay(SO), f32: THUC, f64: THUC, rt: () => lay(["112", "111"]), vt: () => lay(KIEU), tbl: nho, tt: () => nho() + " " + nho(),
  dat: nho, dz: nho, elm: nho, et: () => nho() + " " + nho(), ln: nho, ml: () => lay([nho(), nho() + " " + nho(), `${nho()} ${lay(SO)} ${nho()}`]),
  v16: () => day(16, () => String(rnd(384) - 128)), shf: () => day(16, () => String(rnd(32))) };
const lenh = () => { const o = lay(BM.OPS), t = (TOAN_HANG[o.imm] || (() => ""))().trim(); return o.at + (t && !/[^\w.+ -]/.test(t) && !rnd(5) ? "." + t.replace(/ /g, () => rnd(2) ? "." : " ") : " " + t); };
const dau = k => k === "123" ? "@253:12." + day(16, () => String(rnd(256))).replace(/ /g, ".") : k === "112" ? lay(["@208.112", "@210." + ham()]) : k === "111" ? "@208.111" : k > "125" ? lay(SO) : THUC();
const chuoi = () => '"' + day(rnd(5), () => lay(["Xin", "chào", "#", "\\n", '\\"', "\\x41", "\\xff", "\\0", "e\u0301"])) + '"', bt = () => lay(["@208.112", "@210." + ham()]);
const KHAI = [() => `@0:4 ${nho()} ${lay(["", "-", "9", "- 111", "9 112"])}`, () => `@0:5 ${nho()} ${lay(["", "65536", "65537"])}`, () => { const k = lay(KIEU); return `@0:6 ${k} ${rnd(2)} ${dau(k)} ${lay(["", lay(TEN)])}`; },
  () => `@0:7 ${nho()} ${ham()} ${lay(["", "ra" + rnd(9), chuoi()])}`, () => `@0:8 ${ham()}`, () => `@0:9${lay(["", ":0"])} ${nho()} ${day(rnd(4), ham)}`, () => `@0:9:${lay([1, 3])} ${day(rnd(4), ham)}`,
  () => `@0:9:2 ${nho()} ${nho()} ${day(rnd(4), ham)}`, () => `@0:9:4 ${nho()} ${day(rnd(3), bt)}`, () => `@0:9:${lay([5, 7])} 112 ${day(rnd(3), bt)}`, () => `@0:9:6 ${nho()} ${nho()} 112 ${day(rnd(3), bt)}`,
  () => `@0:11 ${lay(SO)} ${chuoi()} ${rnd(300)}`, () => `@0:11:1 ${day(rnd(6), () => String(rnd(256)))}`, () => `@0:11:2 0 ${nho()} ${chuoi()}`, () => "@0:12"];
function baiMoi() {
  const d = [];
  if (!rnd(4)) d.push(`@0:3 nhap${lay(["", " "])}m ${chuoi()} ${ky()}`);
  for (let i = rnd(5); i--;) d.push(lay(KHAI)());
  for (let i = rnd(3); i--;) {
    d.push(`@0:1 ${lay(["", "-"])}${lay(TEN)} ${lay(["", nho(), ky()])}`);
    if (rnd(2)) d.push("@0:2 " + lay([nho(), day(rnd(5), () => lay(KIEU))]));
    const than = Array.from({ length: rnd(8) }, lenh);
    let sau = 1;
    for (const l of than) { if (/^@[234]\b/.test(l)) sau++; if (/^@11\b/.test(l)) sau--; }
    d.push(than.join(lay([" ", "\n", "  # chú thích @1\n"])), "@11 ".repeat(Math.max(sau, 1)));
    if (!rnd(3)) d.push(lay(KHAI)());
  }
  return d.join(lay(["\n", "\r\n"]));
}
// Sửa hỏng một bài thật: xóa, chép, đổi chỗ, thay từ hoặc kí tự / corrupt a real source
function baiHong(s) {
  const t = s.split(/(\s+)/);
  for (let n = 1 + rnd(3); n--;) {
    const i = rnd(t.length);
    lay([() => { t[i] = ""; }, () => { t[i] += " " + lay(t); }, () => { t[i] = lay(t); }, () => { t[i] = lay(SO); }, () => { const c = t[i], j = rnd(c.length + 1); t[i] = c.slice(0, j) + lay([..."@:.#\"\\-+0x9 \n"]) + c.slice(j + rnd(2)); }, () => { t[i] = lenh(); }])();
  }
  return t.join("");
}

// Tên Unicode: mọi kí tự, dạng rời (NFD), và dãy dấu xáo trộn / every character, decomposed, plus shuffled marks
const kiTu = Array.from({ length: 0x110000 }, (_, c) => c).filter(c => (c < 0xD800 || c > 0xDFFF) && !/[\s#"]/.test(String.fromCodePoint(c)));
const dauRoi = kiTu.filter(c => /\p{M}/u.test(String.fromCodePoint(c)));
const baiTen = w => `@0:1 x${w} :\n@11`;
const tenUnicode = () => [...Array.from({ length: Math.ceil(kiTu.length / 2000) }, (_, i) => String.fromCodePoint(...kiTu.slice(i * 2000, i * 2000 + 2000))).flatMap(w => [w, w.normalize("NFD")]),
  ...Array.from({ length: 3000 }, () => Array.from({ length: 12 }, () => String.fromCodePoint(rnd(3) ? lay(dauRoi) : lay(kiTu.slice(0, 0x2000)))).join(""))].map((w, i) => ["tên " + i, baiTen(w)]);

// ---- So / compare ----
// Lỗi mà @_x để cho máy ảo báo sau khi ghép / errors that @_x leaves to the WebAssembly engine
const SOM = /vượt quá|else không nằm trong if|không có bảng|chưa khai bộ nhớ|select (thiếu|thừa) toán hạng/;
function so(ten, bai, goi) {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "atx-so-"));
  bai.forEach(([, s], i) => fs.writeFileSync(path.join(d, i + ".lenh"), s));
  const loiRust = new Map();
  for (let i = 0; i < bai.length; i += 5000) {
    const r = cp.spawnSync(ATX, [...(goi ? ["--goi", path.resolve(goi)] : []), ...bai.slice(i, i + 5000).map((_, k) => i + k + ".lenh")], { cwd: d, encoding: "utf8", maxBuffer: 1 << 28 });
    if (r.status !== 0 && r.status !== 1 || /panicked/.test(r.stderr)) throw new Error("bản Rust hỏng giữa chừng / Rust crashed: " + r.stderr.slice(-400));
    for (const m of r.stderr.matchAll(/^(\d+)\.lenh: Lỗi: (.*)$/gm)) loiRust.set(+m[1], m[2]);
  }
  const goiJs = goi && G.loadPack(fs.readFileSync(goi, "utf8")), dem = { trung: 0, byte: 0, cungLoi: 0, som: 0, biet: 0 }, lech = [];
  bai.forEach(([t, s], i) => {
    let js, loiJs;
    try { js = Buffer.from(assemble(goiJs ? G.toNeutral(s, goiJs) : s).bytes); } catch (e) { loiJs = e.message; }
    const loi = loiRust.get(i), rust = loi === undefined ? fs.readFileSync(path.join(d, i + ".wasm")) : null;
    if (js && rust && js.equals(rust)) { dem.trung++; dem.byte += js.length; }
    else if (loiJs !== undefined && !rust) dem.cungLoi++;
    else if (/@0:[78] thừa toán hạng/.test(loi)) dem.biet++;                                 // JS bỏ qua từ thừa, xem README / JS ignores the extra word
    else if (js && !rust && SOM.test(loi) && !WebAssembly.validate(js)) { dem.som++; }
    else lech.push(`  ${t}: JS ${js ? "ghép được" : loiJs} | Rust ${rust ? "ghép được" : loi}` + (opt("--in") ? "\n" + s : ""));
  });
  fs.rmSync(d, { recursive: true });
  console.log(`${ten}: ${bai.length} bài, ${dem.trung} trùng từng byte (${dem.byte} byte), ${dem.cungLoi} cùng báo lỗi, ${dem.som} Rust báo sớm hơn máy ảo, ${dem.biet} chỗ lệch đã biết, ${lech.length} lệch`);
  if (lech.length) console.log(lech.slice(0, +opt("--in", 8)).join("\n"));
  return lech.length;
}

const N = Number(opt("--so", 20000)), goc = tepRepo.map(b => b[1]).filter(s => s.length < 6000);
// Bảng lệnh: hai bên cùng mã, cùng tên, dù lấy từ đặc tả bằng hai cách khác nhau / opcode tables agree on codes and names
const bang = [...fs.readFileSync(path.join(__dirname, "../src/bang.rs"), "utf8").matchAll(/^    \((\d+), (?:None|Some\((\d+)\)), "([^"]+)", &/gm)].map(m => `${m[1]}${m[2] ? ":" + m[2] : ""} ${m[3]}`);
const bangJs = BM.OPS.map(o => `${o.key} ${o.ref}`), khac = [...bang.filter(x => !bangJs.includes(x)), ...bangJs.filter(x => !bang.includes(x))];
console.log(`Bảng lệnh: ${bang.length} lệnh, ${khac.length} lệch ${khac.join(", ")}`);

let sai = khac.length + so("Tệp trong repo", tepRepo);
if (opt("--kho")) sai += so("Bài của bộ thử JS", fs.readdirSync(opt("--kho")).filter(f => f.endsWith(".lenh")).map(f => [f, fs.readFileSync(path.join(opt("--kho"), f), "utf8")]));
sai += so("Tên Unicode", tenUnicode());
sai += so("Bài ngẫu nhiên", Array.from({ length: N }, (_, i) => ["#" + i, baiMoi()]));
sai += so("Bài bị sửa hỏng", Array.from({ length: N }, (_, i) => ["#" + i, baiHong(lay(goc))]));
if (opt("--goi")) {
  // Dòng giá trị đầu viết dính chỉ có ở dạng số / glued initial values only exist in number form
  const P = G.loadPack(fs.readFileSync(opt("--goi"), "utf8")), GIU = /^\s*@0:(6|9:[4-7]) .*@(208|210|253:12)\./;
  const doi = s => disassemble(assemble(s).bytes).split("\n").map(l => GIU.test(l) ? l : G.fromNeutral(l, P)).join("\n");
  const gon = tepRepo.map(([t, s]) => [t, doi(s)]);
  sai += so("Gói tên, tệp trong repo", gon, opt("--goi"));
  sai += so("Gói tên, bài bị sửa hỏng", Array.from({ length: N / 4 }, (_, i) => ["#" + i, baiHong(lay(gon.filter(b => b[1].length < 6000))[1])]), opt("--goi"));
}
// Hai chỗ lệch đã biết, ghi ở README; ngày nào JS đổi thì dòng này báo / the two known differences in the README
const f32 = Buffer.from(assemble("@0:1 a : 125\n@67 1.000000059604644775390626\n@11").bytes).readUInt32LE(32);
console.log(`Chỗ lệch đã biết ở JS: f32 làm tròn hai lần ${f32 === 0x3F800000 ? "còn" : "hết"}, @0:7 bỏ qua từ thừa ${(() => { try { assemble("@0:1 a :\n@11\n@0:7 0 a b c"); return "còn"; } catch { return "hết"; } })()}`);
process.exit(sai ? 3 : 0);                                     // 3 = có lệch / a difference was found
