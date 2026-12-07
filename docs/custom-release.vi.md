# RustyFiles Desktop — bàn giao tùy chỉnh Commander

## Checkout và lịch sử

- Mã nguồn desktop nằm tại `F:\GMPIT INS\RustyFiles_Desktop_SRC`.
- Upstream là [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles). Fork là [thanhdng2000/rustyfiles](https://github.com/thanhdng2000/rustyfiles), nhánh `custom/commander-keyboard`.
- Commit `36f79791` thêm quy trình bàn phím Commander. Commit `957f4ef5` thêm dòng thư mục cha. Commit hợp nhất `656a1a6d` tích hợp upstream `7167dbb4` (workspace 1.0.8).
- Dùng checkout trên cho mọi chỉnh sửa và build. Người dùng cấm ghi vào `F:\GMPIT Workspace\vtpms2010\VTPMsLIMS_DHNP` và mọi thư mục con.

Bản hợp nhất kế tiếp dùng upstream 1.1.0 tại `f3179cfc`. Khi hành vi xung đột, ưu tiên các tùy chỉnh Commander hiện có.

## Hành vi phải giữ

| Thao tác | Hành vi |
| --- | --- |
| ↑ / ↓ trong hai khung | Di chuyển con trỏ dòng, giữ các mục đã đánh dấu. Hai khung quản lý lựa chọn riêng. |
| Space / Esc | Space đánh dấu hoặc bỏ dấu dòng hiện tại. Esc bỏ dấu trong khung đang thao tác. |
| `[..]` | Dòng điều hướng ở đầu mỗi khung thư mục, kể cả thư mục rỗng. Từ dòng đầu nhấn ↑, rồi Enter để lên thư mục cha. Có thể nhấp đúp. ↓ đi vào danh sách. Space không đánh dấu dòng này. Ở gốc ổ đĩa, lệnh Up của ứng dụng trở về Home. |
| F3 / F4 | F3 dùng ứng dụng Windows đã chọn qua Open with → Always cho đuôi tệp. Khi chưa đặt ứng dụng, F3 dùng Quick Look. F4 mở bằng trình soạn thảo. Trong hai khung, dùng dòng được trỏ tới. |
| F5 / F6 | Sao chép hoặc di chuyển lựa chọn sang thư mục ở khung còn lại. F6 trong chế độ một khung đổi tên. |
| F7 / F8 / Alt+F4 | Tạo thư mục, xóa theo cài đặt xác nhận, đóng cửa sổ. |
| Tab / Shift+Tab | Xoay vòng thanh bên → khung trái → khung phải hoặc ngược lại. Khi thanh bên ẩn, chuyển giữa hai khung. |
| Ctrl+Tab | Đưa focus từ một trong hai khung sang cây/menu bên trái khi thanh bên đang hiển thị và giữ nguyên khung đích để duyệt thư mục. |
| Cây thư mục | ↑/↓ duyệt, ←/→ điều hướng nhánh, Space mở hoặc thu gọn nhánh kể cả dòng ổ đĩa. Enter mở thư mục trong khung tệp đang thao tác. |
| Ctrl+F6 / Ctrl+R / Ctrl+PageDown | Chuyển thẳng giữa hai khung, làm mới, chuyển tab kế tiếp. |

Thanh thao tác F3–F8 và Alt+F4 nằm ở đáy cửa sổ, hỗ trợ bấm chuột. Khi copy hoặc move gặp tên trùng, câu hỏi tự nhận focus. Dùng ←/→ chọn **Replace**, **Skip**, **Keep both** hoặc **Choose…**, rồi Enter. Sau khi xử lý, focus quay về vị trí trước đó nếu người dùng chưa chuyển sang chỗ khác.

Khi nhận liên kết mở thư mục từ bên ngoài, RustyFiles tìm thư mục đó trong các tab và cả hai khung của mọi cửa sổ. Nếu tìm thấy, ứng dụng đưa cửa sổ lên trước và focus đúng tab/khung. Khi không tìm thấy, ứng dụng dùng cài đặt mở thư mục bên ngoài như trước.

## Vị trí mã

| Tệp | Phần cần giữ khi hợp nhất |
| --- | --- |
| `crates/rf-app/src/actions.rs` | Đăng ký phím và action cho điều hướng, copy, move, xóa. |
| `crates/rf-app/src/workspace.rs` | `cycle_focus`, `focus_sidebar`, `sidebar_key`, `render_file_actions`. |
| `crates/rf-app/src/folder_view.rs` | Con trỏ độc lập với đánh dấu, `move_vertical`, `render_parent_row`, Space/Esc/Enter và trạng thái focus của dòng cha. |
| `crates/rf-app/src/sidebar_tree.rs` | Focus cây và bật/tắt nhánh bằng Space. |
| `crates/rf-app/src/transfer_view.rs`, `conflict_dialog.rs` | Focus câu hỏi xung đột và điều khiển bằng phím. |
| `crates/rf-app/src/command_palette.rs` | Nhãn và gợi ý phím trong bảng lệnh. |

## Kiểu dock

Tạm gỡ khỏi bản phát hành hiện tại: code dock riêng được giữ ở nhánh `feature/dock-win11` (tạo tại merge 1.1.4 `6aa06f76`). Trên `custom/commander-keyboard`, các tệp dock giống hệt upstream. Muốn đưa lại thì merge hoặc cherry-pick từ nhánh đó. Cấu hình cũ còn khóa `dock_style` vẫn nạp được, khóa bị bỏ qua.

Khi có code này: trong Settings → Dock → Dock style, chọn **RustyFiles** (mặc định) hoặc **Win11**. Cả hai dùng chung ứng dụng ghim, danh sách cửa sổ, Start, tìm kiếm và khay hệ thống. Win11 dùng dải nền đặc liền tới mép màn hình, ứng dụng ở giữa, khay hệ thống ở mép phải khi dock ở dưới, và tắt hiệu ứng phóng to, nảy biểu tượng. Quay lại RustyFiles khôi phục cách hiển thị theo các tùy chọn đã lưu. Phần tùy chọn nằm ở dock_page.rs, cấu hình ở settings.rs và giao diện chạy ở dock/host.rs.

## Đồng bộ, build và xác minh

1. Trong checkout trên, xem `git status --short --branch`. Lưu thay đổi đã có trước khi hợp nhất.
2. Chạy `git fetch upstream main`, rồi dùng `git rev-list --left-right --count HEAD...upstream/main` để xác định độ lệch. Hợp nhất upstream trên nhánh Commander. Khi gặp xung đột, giữ cả xử lý con trỏ/focus tùy chỉnh và hành vi mới của upstream.
3. Chạy `cargo +stable check --locked -p rf-app --bin rustyfiles` và `cargo +stable build --release --locked -p rf-app --bin rustyfiles --bin directlook`. EXE nằm tại `target/release` trong checkout. Kiểm tra thời điểm tạo để phân biệt với bản cũ.
4. Dùng hai thư mục mẫu để kiểm tra ↑/↓, Space, Esc, `[..]` + Enter ở cả hai khung và thư mục rỗng. Thử Tab khi sidebar ẩn/hiện, Ctrl+Tab từ cả hai khung, Space trên ổ đĩa, F5/F6 với tên trùng và chọn Skip bằng ←/→ rồi Enter. Đối chiếu nội dung nguồn và đích.
5. Build thành công chỉ xác nhận biên dịch. Ghi riêng kết quả chạy giao diện. Với merge `656a1a6d`, `cargo check` đã qua và chưa xác nhận các thao tác bằng giao diện.

Bản portable trước đây có `rustyfiles.exe`, `directlook.exe`, `Start-RustyFiles.cmd` và giấy phép. Trình khởi chạy portable lưu cấu hình trong `data` cạnh bộ chạy. Lệnh Cargo ở trên sinh EXE và cần bước đóng gói riêng nếu muốn có ZIP portable.
