# Trình ghép @_x bằng Rust / a Rust assembler for @_x

<table align="right"><tr><td align="center"><a href="anh/tranh-trai-cay-goc.jpg"><img src="anh/tranh-trai-cay.jpg" width="200" alt="Tranh trái cây"></a><br><sub>Tranh: © <a href="anh/tranh-trai-cay-goc.jpg">Tuệ Nhi</a></sub></td></tr></table>

<div align="justify">

Bản thứ hai của phần ghép trong [neutral-assembly](https://github.com/NhiNhi19336/neutral-assembly), viết độc lập để kiểm chéo: cùng một tệp `.lenh`, bản JS và bản Rust phải ra `.wasm` trùng từng byte. Lệch là biết có bên sai.

A second implementation of the assembler in neutral-assembly, written independently for cross-checking: the same `.lenh` file must give the same `.wasm`, byte for byte.

Chỉ có phần ghép và kiểm. Không thư viện ngoài. / Assembling and checking only. No external crates.

```
cargo build --release
target/release/atx bai.lenh                      # ra bai.wasm
target/release/atx --goi gon.json bai.lenh       # bài viết bằng gói tên / source written with a name pack
```

Với bảng ký hiệu gọn đã khóa (`goi-gon/gon.json` của neutral-assembly), hai cột dưới ra cùng một tệp. `@` rồi chữ số là mã, `@` rồi chữ là ký hiệu gọn; `l.g` không có `@` cũng đọc được. Mỗi dòng một lệnh.
With the locked compact pack, both columns give the same file. `@` + digit is a code, `@` + letter a symbol, and the `@` may be left out.

```
@l.g 0      @32 0
@l.g 1      @32 1
@n32.+      @106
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

## Đã tìm ra gì / what it found

Bản đầu lộ hai lỗi ở bản JS: hằng f32 thập phân bị làm tròn hai lần (`@67 1.000000059604644775390626`), và `@0:7`, `@0:8` bỏ qua từ thừa. neutral-assembly đã sửa ở `a04df07`; thử lại thì hai bên khớp, giờ không còn chỗ lệch nào đã biết.

The first version exposed two bugs on the JS side: decimal f32 constants were rounded twice, and `@0:7`, `@0:8` ignored extra words. Both were fixed in `a04df07`; no known difference remains.

## Kiểm / checks

```
cargo build --release
node kiem/so.js ../neutral-assembly                      # so hai bên / compare
node kiem/pha.js ../neutral-assembly                     # cố ý làm hỏng / deliberate breaks
```

`so.js` so tệp thật trong repo, tên Unicode, bài ngẫu nhiên, bài thật bị sửa hỏng (có hạt giống, `--hat`), rồi so lại bằng ký hiệu gọn, có và không có `@`. Hằng f32 sát điểm giữa hai số liền nhau còn được so với kết quả tính bằng số nguyên lớn. Thêm `--kho` để so những bài bộ thử JS đã dùng; ghi chúng bằng `NODE_OPTIONS="-r $PWD/kiem/moc.cjs" ATX_REPO=<repo> ATX_KHO=<thư mục có sẵn> node --test <repo>/tests/thu.test.js` (đường dẫn tuyệt đối).

Kết quả 27/12/2026, so với neutral-assembly `2542853`, Node 22, Linux x86-64, 3 hạt giống:

| Bài | Số bài | Trùng từng byte | Cùng báo lỗi | Rust báo sớm | Lệch |
|---|---|---|---|---|---|
| Tệp `.lenh` trong repo | 49 | 49 | 0 | 0 | 0 |
| Bài mà bộ thử JS dùng | 14 904 | 13 927 | 977 | 0 | 0 |
| Tên Unicode, mọi kí tự | 12 342 | 12 342 | 0 | 0 | 0 |
| Ngẫu nhiên | 150 000 | 30 905 | 91 226 | 27 869 | 0 |
| Bài thật bị sửa hỏng | 150 000 | 51 932 | 95 543 | 2 525 | 0 |
| f32 sát điểm giữa, 100 số một bài | 600 | 600 | 0 | 0 | 0 |
| Ký hiệu gọn, mẫu trong README | 2 | 2 | 0 | 0 | 0 |
| Ký hiệu gọn, tệp trong repo | 49 | 49 | 0 | 0 | 0 |
| Ký hiệu gọn, ngẫu nhiên | 75 000 | 15 328 | 45 573 | 14 099 | 0 |
| Ký hiệu gọn, bị sửa hỏng | 75 000 | 22 454 | 51 186 | 1 360 | 0 |

Cả 437 lệnh đều có mặt trong những bài hợp lệ trùng byte. `pha.js`: 24 chỗ cố ý làm hỏng (16 ở bản Rust, 8 ở bản JS), bắt được cả 24.

"Báo sớm" là bài mà bản JS vẫn ghép, để WebAssembly từ chối sau, còn bản Rust báo ngay (nhãn hay chỉ số ngoài khoảng).

Chưa kiểm: Windows, macOS; lỗi hai bên cùng hiểu sai tài liệu theo một kiểu; kiểu trên ngăn xếp (bản Rust không kiểm, bản JS giao cho WebAssembly của Node).

Not checked: Windows, macOS; mistakes both sides would share; stack typing, which this program does not check.

## Bộ sinh mã `.mam` thứ hai / a second `.mam` generator

`src/bin/mam.rs` dịch `.dat` + `.mam` ra `.lenh`, để so với bộ sinh viết bằng @_x ở nhánh `thuan` của neutral-assembly. Trong thư mục của nhánh đó:
`src/bin/mam.rs` turns `.dat` + `.mam` into `.lenh`, to check the generator written in @_x on the `thuan` branch of neutral-assembly. From a checkout of that branch:

```
cat mam/mam.dat tu-ghep/chung.mam mam/mam.mam | <chỗ này>/target/release/mam | cmp - mam/mam.lenh
```

29/12/2026: cả 5 tệp `.lenh` của nhánh đó trùng từng byte ngay lần chạy đầu; 11 200 nguồn ngẫu nhiên hoặc bị sửa hỏng, 0 lệch. Mã lệnh lấy từ `bang.rs` nên độc lập; cú pháp thì viết sau khi đã đọc `mam.js` và bản @_x, nên không phải bằng chứng độc lập.
All 5 `.lenh` files matched on the first run, and 11,200 random or corrupted sources showed no difference. Opcodes come from `bang.rs` and are independent; the syntax was written after reading `mam.js` and the @_x version, so there it is not independent evidence.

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

</div>
