# Trình ghép @_x bằng Rust / a Rust assembler for @_x

Bản thứ hai của phần ghép trong [neutral-assembly](https://github.com/NhiNhi19336/neutral-assembly), viết độc lập để kiểm chéo: cùng một tệp `.lenh`, bản JS và bản Rust phải ra `.wasm` trùng từng byte. Lệch là biết có bên sai.

A second implementation of the assembler in neutral-assembly, written independently for cross-checking: the same `.lenh` file must give the same `.wasm`, byte for byte.

Chỉ có phần ghép và kiểm. Không thư viện ngoài. / Assembling and checking only. No external crates.

```
cargo build --release
target/release/atx bai.lenh                      # ra bai.wasm
target/release/atx --goi gon.json bai.lenh       # bài viết bằng gói tên / source written with a name pack
```

## Độc lập tới đâu / how independent

- Bảng 437 lệnh, toán hạng từng lệnh và 46 chữ ký WASI trong `src/bang.rs` do `src/bin/tao-bang.rs` đọc thẳng văn bản đặc tả mà ra, không chép từ bản JS.
- Phần ghép viết theo `docs/CU-PHAP.md` trước. 33/46 tệp trong repo trùng ngay lần chạy đầu. 13 tệp còn lại lệch vì thứ tự xuất, sửa xong thì đủ 46/46.
- Sau đó có đọc `src/ghep.js` để hiểu những chỗ dưới đây, vì tài liệu chưa nói rõ. Ở những chỗ này bản Rust làm theo bản JS, nên không còn là bằng chứng độc lập:
  - hàm tự xuất được ghi trước, `@0:7` ghi sau;
  - tên mô-đun, trường và tên xuất viết trong ngoặc kép được;
  - `\xHH` trong chuỗi là số hiệu kí tự rồi ghi ra UTF-8, nên `\xff` thành hai byte `C3 BF`, không phải một byte `FF`;
  - phần viết dính chỉ nhận chữ ASCII: `@16.cộng` là lỗi, phải viết `@16 cộng`;
  - tên ngoài ngoặc kép được chuẩn hóa NFC; hàm và biến toàn cục chung một kho tên; số có thể có dấu `+`; dạng cũ "một số nhỏ hơn 64" chỉ dùng cho `@0:1` và `@0:2`.

The opcode table is generated from the specification text, not copied from the JS side. The assembler was written from the syntax document first; the points listed above were settled by reading the JS source, so there the two sides are not independent evidence.

## Chỗ hai bên lệch / known differences

| Bài | Bản JS | Bản Rust |
|---|---|---|
| `@67 1.000000059604644775390626` | `3F800000` (làm tròn hai lần: sang f64 rồi sang f32) | `3F800001` (làm tròn một lần, giá trị f32 gần nhất) |
| `@0:7 0 a b c`, `@0:8 a b` | bỏ qua từ thừa | báo lỗi thừa toán hạng, như `docs/CU-PHAP.md` ghi |

Không tệp nào trong repo @_x đụng tới hai chỗ này. / No file in the @_x repo is affected.

## Kiểm / checks

```
cargo build --release
node kiem/so.js ../neutral-assembly --goi gon.json       # so hai bên / compare; --goi có thể bỏ / optional
node kiem/pha.js ../neutral-assembly                     # cố ý làm hỏng / deliberate breaks
```

`so.js` so tệp thật trong repo, tên Unicode, bài ngẫu nhiên và bài thật bị sửa hỏng (có hạt giống, `--hat`). Thêm `--kho` để so những bài bộ thử JS đã dùng; ghi chúng bằng `NODE_OPTIONS="-r $PWD/kiem/moc.cjs" ATX_REPO=<repo> ATX_KHO=<thư mục có sẵn> node --test <repo>/tests/thu.test.js` (đường dẫn tuyệt đối).

Kết quả 26/12/2026, so với neutral-assembly `66b30ca`, Node 22, Linux x86-64:

| Bài | Số bài | Trùng từng byte | Cùng báo lỗi | Rust báo sớm | Lệch đã biết | Lệch khác |
|---|---|---|---|---|---|---|
| Tệp `.lenh` trong repo | 46 | 46 | 0 | 0 | 0 | 0 |
| Bài mà bộ thử JS dùng | 1 433 | 1 382 | 51 | 0 | 0 | 0 |
| Tên Unicode, mọi kí tự | 4 114 | 4 114 | 0 | 0 | 0 | 0 |
| Ngẫu nhiên, 3 hạt giống | 180 000 | 37 106 | 109 403 | 33 491 | 0 | 0 |
| Bài thật bị sửa hỏng | 180 000 | 62 419 | 114 545 | 2 941 | 95 | 0 |
| Gói ký hiệu gọn, tệp trong repo | 46 | 46 | 0 | 0 | 0 | 0 |
| Gói ký hiệu gọn, bị sửa hỏng | 45 000 | 12 884 | 30 782 | 787 | 547 | 0 |

Cả 437 lệnh đều có mặt trong những bài hợp lệ trùng byte. `pha.js`: 17 chỗ cố ý làm hỏng (12 ở bản Rust, 5 ở bản JS), bắt được cả 17.

"Báo sớm" là bài mà bản JS vẫn ghép, để WebAssembly từ chối sau, còn bản Rust báo ngay (nhãn hay chỉ số ngoài khoảng).

Chưa kiểm: Windows, macOS; lỗi hai bên cùng hiểu sai tài liệu theo một kiểu; kiểu trên ngăn xếp (bản Rust không kiểm, bản JS giao cho WebAssembly của Node).

Not checked: Windows, macOS; mistakes both sides would share; stack typing, which this program does not check.

## Sinh lại bảng / regenerating the table

```
mkdir dac-ta && cd dac-ta
S=https://raw.githubusercontent.com/WebAssembly/spec/fffc6e12fa454e475455a7b58d3b5dc343980c10/document/core
W=https://raw.githubusercontent.com/WebAssembly/WASI/fae981bae14809d91f9bc2d63852d461f331d161/preview1/witx
I=https://raw.githubusercontent.com/unicode-org/icu/049e0d6a420629ac7db77256987d083a563287b5/icu4c/source/data/unidata/norm2
curl -O $S/binary/instructions.rst -O $S/util/macros.def -O $W/typenames.witx -O $W/wasi_snapshot_preview1.witx -O $I/nfc.txt
cd .. && cargo run --bin tao-bang dac-ta > bang.moi && mv bang.moi src/bang.rs
```

```
427caa5a3eda2b1e3520bdc44bfeb98d18f241c0cc778bb726c120afead15cd0  instructions.rst
c0ca9362983e22dc08b5fab8fd7ac658fce1a744a135346c78c067bd728ef02c  macros.def
a274f51047c087e5190792ec3a3bea9dff6dfd7155f61f88b2c476205f460c92  nfc.txt
980ef8a0f8d345f65d0c7ce07f01981174712ae0c6c44b3c250cbb2b0c752dc5  typenames.witx
30e31a9b830d3fad998701fc9439a5506af4dbb8f01202854c8af46d436de679  wasi_snapshot_preview1.witx
```

Bản quyền 2026 Lê Nguyễn Tuệ Nhi. Giấy phép Apache 2.0; dữ liệu Unicode theo Unicode License v3 (xem NOTICE).
