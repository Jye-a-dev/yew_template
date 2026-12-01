## Mô tả thay đổi

- Tóm tắt ngắn gọn mục đích của Pull Request này.

## Loại thay đổi

- [ ] `feat`: Tính năng mới
- [ ] `fix`: Sửa lỗi
- [ ] `refactor`: Tái cấu trúc mã nguồn (không đổi hành vi)
- [ ] `docs`: Cập nhật tài liệu
- [ ] `chore`: Cấu hình, build, tooling

## Checklist trước khi merge

- [ ] Chỉ sử dụng Function Components (`#[function_component]`) + Hooks (`use_state`, `use_effect_with`, `use_memo`, `use_context`), không dùng Struct Component (`impl Component`).
- [ ] Đúng kiến trúc Thin Routes + Feature-Based Hybrid (`src/features/<feature>/...`).
- [ ] Đã chạy `npm run type-check`, `npm run lint`, và `npm run build` thành công không có cảnh báo.
- [ ] Đã kiểm tra giao diện & responsive với Tailwind CSS v4.
