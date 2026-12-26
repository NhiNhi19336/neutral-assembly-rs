// @_x · Copyright 2026 Lê Nguyễn Tuệ Nhi
// SPDX-License-Identifier: Apache-2.0
//
// Nạp trước bằng node -r: ghi lại mọi bài mà bộ thử của @_x đưa cho ghep.js, để đưa cùng bài đó cho bản Rust.
// Preloaded with node -r: records every source that @_x's own tests give to ghep.js, so the Rust side gets the same ones.
const fs = require("fs"), crypto = require("crypto"), path = require("path");
const G = require(path.join(process.env.ATX_REPO, "src/ghep.js")), goc = G.assemble;
G.assemble = (s, ...r) => {
  if (typeof s === "string") fs.writeFileSync(path.join(process.env.ATX_KHO, crypto.createHash("sha1").update(s).digest("hex") + ".lenh"), s);
  return goc(s, ...r);
};
