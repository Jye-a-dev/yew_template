# Quy chuẩn Kỹ thuật & AI Context (`yew_template`)

Tài liệu này quy định bắt buộc cho mọi lập trình viên và AI Agent khi phát triển trên repository `yew_template`.

## 1. Yew Function Components & Hooks (Bắt buộc)

- Mọi component giao diện PHẢI dùng `#[function_component(...)]` kết hợp macro `html!`.
- Sử dụng Hooks chuẩn của Yew (`use_state`, `use_effect_with`, `use_memo`, `use_context`, `#[hook]`) để quản lý trạng thái, đồng bộ side-effect và tối ưu hóa render.
- CẤM TUYỆT ĐỐI viết Struct Component (`impl Component for ...`) theo phong cách legacy, ngoại trừ trường hợp đặc biệt cho ErrorBoundary khi thực sự cần thiết.
- Luôn derive `#[derive(Properties, PartialEq)]` cho props và dùng helper `crate::utils::cn::cn` khi kết hợp class Tailwind.
- Không truyền raw HTML không kiểm soát; ưu tiên tách nhỏ component dưới 150 dòng để dễ bảo trì và tái sử dụng.

## 2. Kiến trúc Thin Routes + Feature-Based Hybrid (`crate::*`)

- `src/main.rs`, `src/app.rs` và `src/routes/` phải giữ thật mỏng, chỉ định nghĩa routing (`yew_router::Routable`) và gắn Provider/Layout.
- Mọi nghiệp vụ, trạng thái và giao diện theo domain PHẢI đặt trong `src/features/<tên_feature>/` gồm đầy đủ các phân lớp:
  - `api/`: Giao tiếp HTTP / LocalStorage và ánh xạ DTO.
  - `components/`: Giao diện đặc thù của feature.
  - `schemas/`: Định nghĩa schema và kiểm tra hợp lệ dữ liệu với crate `validator`.
  - `stores/`: Context Provider & custom hooks chia sẻ state.
  - `types/`: Struct/Enum domain types dùng chung trong feature.
- UI primitives dùng chung không phụ thuộc domain đặt trong `src/components/ui/` (bao gồm bộ icon Lucide SVG tại `src/components/ui/icons.rs`).
- Biến môi trường chỉ đọc tập trung tại `src/config/env.rs`, tuyệt đối không gọi `option_env!` rải rác trong component.

## 3. Styling & Cấu hình Môi trường

- Sử dụng Tailwind CSS v4 với `@import "tailwindcss";` trong `src/styles/global.css`. KHÔNG tạo `tailwind.config.js`.
- Không hardcode cổng trong `Trunk.toml` hoặc `package.json`; cổng chạy mặc định `5000` qua `.env` và luôn cho phép ghi đè bằng `process.env.PORT`.

## 4. Chất lượng Code & Conventional Commits

- Trước khi hoàn tất thay đổi, bắt buộc chạy pass 100%: `npm run type-check`, `npm run lint`, `npm run build` (không lỗi, không cảnh báo Clippy `-D warnings`).
- Mọi commit PHẢI tuân thủ chuẩn Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`, `test:`, `style:`), được kiểm tra tự động qua Husky + Commitlint.
- Không tạo thêm file `.md`, `.log`, `.txt` thừa ngoài 4 tài liệu chuẩn (`README.md`, `AGENTS.md`, `CLAUDE.md`, `.github/pull_request_template.md`).
