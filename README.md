# yew_template

Template frontend hiện đại xây dựng bằng **Rust + Yew (Wasm CSR)** kết hợp **Tailwind CSS v4** và **Trunk**, áp dụng kiến trúc **Thin Routes + Feature-Based Hybrid**, tích hợp sẵn hệ thống kiểm soát chất lượng mã nguồn (Clippy, Rustfmt, ESLint v10 Flat Config, Prettier, Husky, Commitlint).

---

## 1. Giới thiệu & Bảng Tech Stack

| Nhóm                  | Công nghệ / Gói                                                                 | Phiên bản                                       | Vai trò                                                                    |
| :-------------------- | :------------------------------------------------------------------------------ | :---------------------------------------------- | :------------------------------------------------------------------------- |
| **Core Wasm**         | `yew` (`csr`)                                                                   | `0.23.0`                                        | Framework UI Function Components + Hooks biên dịch sang WebAssembly        |
| **Routing**           | `yew-router`                                                                    | `0.20.0`                                        | Định tuyến SPA (`BrowserRouter`, `Switch`, `Routable`)                     |
| **Web / Wasm**        | `gloo` / `wasm-bindgen` / `web-sys`                                             | `0.13.0` / `0.2.130` / `0.3.107`                | Tương tác DOM, LocalStorage, JS interop                                    |
| **Data & Validation** | `serde` / `serde_json` / `validator`                                            | `1.0.229` / `1.0.154` / `0.21.0`                | Serialize/Deserialize JSON và kiểm tra hợp lệ dữ liệu form                 |
| **Build Tool**        | `trunk`                                                                         | `0.22.2`                                        | Build, watch và dev server cho ứng dụng Rust Wasm                          |
| **Styling**           | `tailwindcss` & `@tailwindcss/cli`                                              | `^4.3.5`                                        | Tailwind CSS v4 (`@import "tailwindcss";`, không cần `tailwind.config.js`) |
| **Lint & Format**     | `eslint` / `@eslint/js` / `eslint-config-prettier` / `globals`                  | `^10.16.0` / `^10.0.1` / `^10.1.9` / `^17.14.0` | Kiểm tra chất lượng mã nguồn JS/MJS với Flat Config                        |
| **Code Formatter**    | `prettier` & `prettier-plugin-tailwindcss`                                      | `^3.10.1` / `^0.8.1`                            | Tự động định dạng mã và sắp xếp class Tailwind                             |
| **Git Hooks**         | `husky` / `lint-staged` / `@commitlint/cli` / `@commitlint/config-conventional` | `^9.1.7` / `^17.6.3` / `^21.3.0`                | Tự động format, lint khi commit và ép chuẩn Conventional Commits           |

---

## 2. Yêu cầu hệ thống

- **Rust Toolchain**: `stable` (khuyến nghị `rustc >= 1.84`, đã cấu hình tại `rust-toolchain.toml`) cùng target `wasm32-unknown-unknown`, `rustfmt`, `clippy`.
- **Trunk**: `>= 0.22` (`cargo install --locked trunk`).
- **Node.js**: `>= 22` (xem `.nvmrc`) và `npm`.

---

## 3. Quick Start

```bash
# 1. Cài đặt dependencies Node (Tailwind CLI, ESLint, Prettier, Husky)
npm install

# 2. Tạo file biến môi trường nếu chưa có
cp .env.example .env

# 3. Chạy môi trường phát triển (mặc định http://localhost:5000)
npm run dev

# 4. Ghi đè cổng chạy tạm thời không cần sửa .env
# Linux / macOS:
PORT=5004 npm run dev
# Windows PowerShell:
$env:PORT="5004"; npm.cmd run dev

# 5. Build bản production (tạo thư mục dist/) và xem trước
npm run build
npm run preview
```

---

## 4. Bảng giải thích biến `.env`

| Biến           | Mặc định                    | Mô tả                                                                                                                               |
| :------------- | :-------------------------- | :---------------------------------------------------------------------------------------------------------------------------------- |
| `PORT`         | `5000`                      | Cổng chạy cho `npm run dev` và `npm run preview`. Biến môi trường `process.env.PORT` luôn được ưu tiên ghi đè giá trị trong `.env`. |
| `APP_URL`      | `http://localhost:5000`     | Địa chỉ gốc của ứng dụng frontend, được truyền vào Rust ở bước biên dịch (`option_env!("APP_URL")`).                                |
| `API_BASE_URL` | `http://localhost:8000/api` | Địa chỉ gốc của Backend API (`option_env!("API_BASE_URL")`), sử dụng tập trung qua `src/config/env.rs`.                             |

---

## 5. Sơ đồ cây thư mục & Quy tắc đặt file

```text
yew_template/
├── .github/
│   └── pull_request_template.md
├── .husky/
│   ├── commit-msg
│   └── pre-commit
├── .vscode/
│   ├── extensions.json
│   └── settings.json
├── scripts/
│   ├── build.mjs                 # Build Tailwind CSS v4 minify + Trunk release
│   ├── dev.mjs                   # Watch Tailwind CSS v4 + Trunk serve theo PORT
│   ├── env.mjs                   # Parser .env (ưu tiên process.env.PORT)
│   └── preview.mjs               # Static HTTP server phục vụ dist/ (hỗ trợ SPA)
├── src/
│   ├── components/
│   │   └── ui/                   # UI primitives dùng chung (badge, button, card, icons)
│   ├── config/
│   │   └── env.rs                # Đọc APP_URL, API_BASE_URL tập trung
│   ├── features/
│   │   └── example/              # Feature mẫu theo kiến trúc Hybrid
│   │       ├── api/              # Lớp giao tiếp API / LocalStorage
│   │       ├── components/       # UI components riêng của feature
│   │       ├── schemas/          # Schema validate với crate validator
│   │       ├── stores/           # Context Provider & custom hooks (use_state/effect/memo/context)
│   │       └── types/            # Struct/Enum domain types
│   ├── routes/
│   │   └── mod.rs                # Thin Routes (yew_router::Routable)
│   ├── styles/
│   │   └── global.css            # Entry Tailwind CSS v4 (@import "tailwindcss";)
│   ├── utils/
│   │   └── cn.rs                 # Helper ghép class Tailwind cho yew::Classes
│   ├── app.rs                    # Root App component mỏng
│   └── main.rs                   # Entry point Wasm CSR
├── Cargo.toml
├── Trunk.toml
├── index.html
├── package.json
├── rust-toolchain.toml
├── AGENTS.md
├── CLAUDE.md
└── README.md
```

**Quy tắc đặt file:**

- Mọi component Yew bắt buộc dùng `#[function_component]` + Hooks; không dùng Struct Component (`impl Component`).
- Routes trong `src/routes/` chỉ điều phối trang; toàn bộ logic nghiệp vụ đặt trong `src/features/<feature>/`.
- Không commit file `.env` và file CSS sinh tự động `src/styles/tailwind.generated.css`.

---

## 6. Danh sách NPM Scripts & Quy ước Conventional Commits

| Script               | Lệnh thực thi                                                                        | Công dụng                                                                                      |
| :------------------- | :----------------------------------------------------------------------------------- | :--------------------------------------------------------------------------------------------- |
| `npm run dev`        | `node scripts/dev.mjs`                                                               | Biên dịch & watch Tailwind CSS v4 song song với `trunk serve` trên `0.0.0.0:<PORT>`.           |
| `npm run build`      | `node scripts/build.mjs`                                                             | Biên dịch Tailwind CSS v4 (`--minify`) và đóng gói Rust Wasm tối ưu (`trunk build --release`). |
| `npm run preview`    | `node scripts/preview.mjs`                                                           | Khởi chạy static server phục vụ `dist/` trên `0.0.0.0:<PORT>` với SPA fallback.                |
| `npm run type-check` | `cargo check --target wasm32-unknown-unknown`                                        | Kiểm tra kiểu dữ liệu và biên dịch Rust Wasm.                                                  |
| `npm run lint`       | `cargo clippy --target wasm32-unknown-unknown -- -D warnings && npx eslint scripts/` | Chạy Clippy nghiêm ngặt (mọi cảnh báo là lỗi) và ESLint cho thư mục `scripts/`.                |
| `npm run format`     | `cargo fmt && npx prettier --write .`                                                | Định dạng toàn bộ mã nguồn Rust, JS/MJS, JSON, CSS, HTML và Markdown.                          |

### Quy ước Conventional Commits

Cấu trúc commit bắt buộc: `<type>(<scope>): <mô tả ngắn>` (kiểm tra tự động bởi Commitlint):

- `feat`: Thêm tính năng mới (ví dụ: `feat(example): add task priority filter`)
- `fix`: Sửa lỗi (ví dụ: `fix(router): handle 404 fallback route`)
- `refactor`: Tái cấu trúc code không thay đổi hành vi
- `docs`: Cập nhật tài liệu (`README.md`, `AGENTS.md`)
- `style`: Định dạng code, chỉnh sửa CSS thuần túy
- `test`: Bổ sung hoặc cập nhật kiểm thử
- `chore`: Cập nhật cấu hình, dependencies, tooling
