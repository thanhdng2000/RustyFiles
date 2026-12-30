# RustyFiles Desktop — bàn giao tùy chỉnh Commander

## Checkout và lịch sử

- Mã nguồn desktop nằm tại `F:\GMPIT INS\Tools\RustyFiles`.
- Upstream là [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles). Fork là [thanhdng2000/rustyfiles](https://github.com/thanhdng2000/rustyfiles), nhánh `custom/commander-keyboard`.
- Commit `36f79791` thêm quy trình bàn phím Commander. Commit `957f4ef5` thêm dòng thư mục cha. Commit hợp nhất `656a1a6d` tích hợp upstream `7167dbb4` (workspace 1.0.8).
- Dùng checkout trên cho mọi chỉnh sửa và build. Người dùng cấm ghi vào `F:\GMPIT Workspace\vtpms2010\VTPMsLIMS_DHNP` và mọi thư mục con.

Bản hợp nhất kế tiếp dùng upstream 1.1.0 tại `f3179cfc`. Khi hành vi xung đột, ưu tiên các tùy chỉnh Commander hiện có.

## Hành vi phải giữ

Mọi hành vi dưới đây chỉ có khi bật **Settings → Files → Details view → Commander mode** (mặc định tắt; tìm "commander" trong Settings). Khi tắt, ứng dụng chạy y như upstream: F5 làm mới, F6 chuyển khung, Space mở Quick Look, không có dòng `[..]` hay thanh F3–F8.

| Thao tác | Hành vi |
| --- | --- |
| ↑ / ↓ trong hai khung | Di chuyển con trỏ dòng, giữ các mục đã đánh dấu. Hai khung quản lý lựa chọn riêng. |
| Space / Esc | Space đánh dấu hoặc bỏ dấu dòng hiện tại. Esc bỏ dấu trong khung đang thao tác. |
| `[..]` | Dòng điều hướng ở đầu mỗi khung thư mục, kể cả thư mục rỗng. Từ dòng đầu nhấn ↑, rồi Enter để lên thư mục cha. Có thể nhấp đúp. ↓ đi vào danh sách. Space không đánh dấu dòng này. Ở gốc ổ đĩa, lệnh Up của ứng dụng trở về Home. |
| F3 / F4 | F3 dùng ứng dụng Windows đã chọn qua Open with → Always cho đuôi tệp. Khi chưa đặt ứng dụng, F3 dùng Quick Look. F4 mở bằng trình soạn thảo. Trong hai khung, dùng dòng được trỏ tới. |
| F5 / F6 | Sao chép hoặc di chuyển lựa chọn sang thư mục ở khung còn lại, chạy ngay không hỏi xác nhận (chỉ hỏi khi trùng tên). Giữ phím chỉ tính một lần. F6 trong chế độ một khung đổi tên. |
| F7 / F8 / Alt+F4 | Tạo thư mục, xóa theo cài đặt xác nhận, đóng cửa sổ. |
| Tab / Shift+Tab | Xoay vòng thanh bên → khung trái → khung phải hoặc ngược lại. Khi thanh bên ẩn, chuyển giữa hai khung. |
| Ctrl+Tab | Đưa focus từ một trong hai khung sang cây/menu bên trái khi thanh bên đang hiển thị và giữ nguyên khung đích để duyệt thư mục. |
| Cây thư mục | ↑/↓ duyệt, ←/→ điều hướng nhánh, Space mở hoặc thu gọn nhánh kể cả dòng ổ đĩa. Enter mở thư mục trong khung tệp đang thao tác. |
| Ctrl+N | Mở tab mới trong cửa sổ hiện tại, giống Ctrl+T (theo cài đặt tab mới). Mục New window trong menu vẫn mở cửa sổ mới. |
| Ctrl+F6 / Ctrl+R / Ctrl+PageDown | Chuyển thẳng giữa hai khung, làm mới, chuyển tab kế tiếp. |

Thanh thao tác F3–F8 và Alt+F4 nằm ở đáy cửa sổ, hỗ trợ bấm chuột. Khi copy hoặc move gặp tên trùng, câu hỏi tự nhận focus. Dùng ←/→ chọn **Replace**, **Skip**, **Keep both** hoặc **Choose…** (mặc định chọn sẵn **Replace**), rồi Enter. Enter còn đang giữ từ lúc bắt đầu copy không trả lời câu hỏi. Sau khi xử lý, focus quay về vị trí trước đó nếu người dùng chưa chuyển sang chỗ khác.

Khi nhận liên kết mở thư mục từ bên ngoài, RustyFiles tìm thư mục đó trong các tab và cả hai khung của mọi cửa sổ. Nếu tìm thấy, ứng dụng đưa cửa sổ lên trước và focus đúng tab/khung. Khi không tìm thấy, ứng dụng dùng cài đặt mở thư mục bên ngoài như trước.

### Thanh đường dẫn của từng panel

Khi bật Commander mode, thanh đường dẫn nhỏ phía trên mỗi panel bị ẩn, dù mục "Each pane's path in dual pane" trong Settings đang bật. Panel đang chọn nhận ra qua vạch màu nhấn ở mép trên và thanh địa chỉ chính. Hook nằm ở `show_paths` trong `workspace.rs`.

### Icon và font của Windows Explorer

Khi bật Commander mode, icon tệp, thư mục, ổ đĩa, Home và Thùng rác lấy từ shell Windows. Icon nút, thanh công cụ và menu lấy từ font Segoe Fluent Icons (Windows 10: Segoe MDL2 Assets). Chữ dùng font "icon title" của Windows (thường là Segoe UI 9 pt), riêng danh sách và sidebar dùng cả cỡ chữ đó. "Text size" trong Accessibility của Windows cũng được tính (menu, thanh công cụ và trang cài đặt tối đa 125 %, danh sách tối đa 17,5 px). Font chọn tay trong Settings vẫn được ưu tiên. Gói icon và theme folder bị bỏ qua. Icon không có glyph cùng nghĩa giữ hình cũ. GPUI giữ icon đã vẽ theo tên, nên sau khi bật hoặc tắt chế độ cần mở lại ứng dụng để mọi nút đổi hết.

## Vị trí mã

Logic Commander nằm trong các tệp riêng. Tệp upstream chỉ giữ các lời gọi ngắn (đánh dấu bằng chú thích `fork`), mỗi lời gọi kiểm tra `crate::commander::enabled()`.

| Tệp riêng (không xung đột khi merge) | Nội dung |
| --- | --- |
| `crates/rf-app/src/commander.rs` | Cờ bật/tắt, các action `FocusFolderTree`/`ViewFile`/`MoveOrRename`, toàn bộ phím của chế độ (context `FolderView && commander` và `Sidebar`), nhãn phím, phím ←/→ của hộp hỏi trùng tên, test. |
| `crates/rf-app/src/commander_workspace.rs` | Module con của `workspace.rs`: Tab/Shift+Tab/Ctrl+Tab, con trỏ thanh bên, thanh F3–F8, F3/F4/F6, F5/F6 sang khung kia, tìm thư mục đã mở khi nhận liên kết ngoài. |
| `crates/rf-app/src/folder_view/commander.rs` | Module con của `folder_view.rs`: con trỏ tách khỏi đánh dấu, dòng `[..]`, `move_vertical`. |
| `crates/rf-app/src/commander_icons.rs` | Nguồn icon `Assets` (bảng tên icon → glyph), icon shell cho tab/sidebar, font và cỡ chữ Explorer, test. |
| `crates/rf-win/src/icon_font.rs` | Đọc hình glyph từ font icon của Windows thành SVG, đọc font Explorer. |
| `crates/rf-app/src/commander_transfer.rs` | Module con của `transfer_view.rs`: bàn phím cho câu hỏi copy/move. |

| Tệp upstream có lời gọi | Lời gọi |
| --- | --- |
| `settings.rs` | `commander::sync` trong `apply_side_effects` (từ 2026-12-22, trường `commander_mode` nằm ở `rf-settings`, xem dòng dưới). |
| `crates/rf-settings/src/lib.rs` | Trường `commander_mode` (mặc định tắt) và hook một dòng trong `icon_theme`, `windows_placeholder_icons`, `effective_windows_preview_icons`, `list_text_px`, `text_rem`. Chúng hỏi qua tệp riêng của fork `rf-settings/src/commander_hooks.rs`, được `commander::sync` cập nhật (rf-settings không gọi được rf-app). |
| `settings_view.rs`, `i18n_en.rs`, `locales/vi.json` | Công tắc ở Settings → Files → Details view và chữ TR/EN/VI. |
| `actions.rs` | `bind_defaults(cx, crate::commander::bindings())` ở cuối `bind`. |
| `workspace.rs` | Khai báo module, trường `commander`, các lời gọi trong `route_ipc_shown`, `cycle_focus`, chuyển tệp sang khung kia, thanh bên, thanh trạng thái, `EditFiles`, `SwitchPane`, thanh F3–F8. |
| `folder_view.rs` | Trường `commander_parent_focus`, các lời gọi `point_at`/`move_vertical`/`render_commander_parent_row`/`commander_parent_row`/Space, context phím `commander::folder_context()`. Upstream có hàng ".." riêng (setting `parent_row`) và phím Total Commander (`tc_keys`): khi Commander bật, `has_parent_row` của upstream trả false và ↑/↓, Space của Commander chạy trước. |
| `sidebar_tree.rs` | Space mở/thu nhánh, Tab rời cây khi có hai khung, `focus_tree_for_active_folder`. |
| `transfer_view.rs` | Khai báo module, tham số `keyboard` cho `strip`/`cards`/`card`. |
| `conflict_dialog.rs` | `commander::dialog_key`; `commander::conflict_first` (luôn sáng sẵn Replace khi hộp mở, trừ thư mục cloud). |
| `command_palette.rs` | `commander::key_label` cho Yenile/F5, Panel değiştir/F6, Diğer panele kopyala/F5. |
| `lib.rs`, `look/app.rs` | `with_assets(commander_icons::Assets)`. |
| `settings.rs` (icon/font) | `apply_component_theme`, xóa cache icon khi đổi chế độ (các hàm icon/cỡ chữ nay ở `rf-settings`, xem trên). |
| `workspace.rs`, `sidebar_tree.rs`, `folder_view.rs`, `bookmarks_bar.rs`, `themes.rs`, `icons.rs`, `image_cache.rs` (icon) | Các lời gọi `commander_icons::*`, `commander_place_icon`, `windows_folder_ui`, `windows_theme_glyph_named`. |
| `rf-win/src/shell.rs` | `has_user_open_choice` (F3). |

## Kiểu dock

Tạm gỡ khỏi bản phát hành hiện tại: code dock riêng được giữ ở nhánh `feature/dock-win11` (tạo tại merge 1.1.4 `6aa06f76`). Trên `custom/commander-keyboard`, các tệp dock giống hệt upstream. Muốn đưa lại thì merge hoặc cherry-pick từ nhánh đó. Cấu hình cũ còn khóa `dock_style` vẫn nạp được, khóa bị bỏ qua.

Khi có code này: trong Settings → Dock → Dock style, chọn **RustyFiles** (mặc định) hoặc **Win11**. Cả hai dùng chung ứng dụng ghim, danh sách cửa sổ, Start, tìm kiếm và khay hệ thống. Win11 dùng dải nền đặc liền tới mép màn hình, ứng dụng ở giữa, khay hệ thống ở mép phải khi dock ở dưới, và tắt hiệu ứng phóng to, nảy biểu tượng. Quay lại RustyFiles khôi phục cách hiển thị theo các tùy chọn đã lưu. Phần tùy chọn nằm ở dock_page.rs, cấu hình ở settings.rs và giao diện chạy ở dock/host.rs.

## Đồng bộ, build và xác minh

1. Trong checkout trên, xem `git status --short --branch`. Lưu thay đổi đã có trước khi hợp nhất.
2. Chạy `git fetch upstream main`, rồi dùng `git rev-list --left-right --count HEAD...upstream/main` để xác định độ lệch. Hợp nhất upstream trên nhánh Commander. Khi gặp xung đột, giữ cả xử lý con trỏ/focus tùy chỉnh và hành vi mới của upstream.
3. Chạy `cargo +stable check --locked -p rf-app --bin rustyfiles` và `cargo +stable build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher` (từ 1.3.3, `directlook.exe` do `rf-launcher` build). EXE nằm tại `target/release` trong checkout. Kiểm tra thời điểm tạo để phân biệt với bản cũ. Khi chép vào `%LOCALAPPDATA%\rustyfiles\current`, giữ "Download updates automatically" ở Off: bộ cập nhật so phiên bản trong `current\sq.version`, và bản beta tự nhận cả bản beta của upstream, nên bản custom có thể bị ghi đè.
4. Dùng hai thư mục mẫu để kiểm tra ↑/↓, Space, Esc, `[..]` + Enter ở cả hai khung và thư mục rỗng. Thử Tab khi sidebar ẩn/hiện, Ctrl+Tab từ cả hai khung, Space trên ổ đĩa, F5/F6 với tên trùng và chọn Skip bằng ←/→ rồi Enter. Đối chiếu nội dung nguồn và đích.
5. Build thành công chỉ xác nhận biên dịch. Ghi riêng kết quả chạy giao diện. Với merge `656a1a6d`, `cargo check` đã qua và chưa xác nhận các thao tác bằng giao diện.

Bản portable trước đây có `rustyfiles.exe`, `directlook.exe`, `Start-RustyFiles.cmd` và giấy phép. Trình khởi chạy portable lưu cấu hình trong `data` cạnh bộ chạy. Lệnh Cargo ở trên sinh EXE và cần bước đóng gói riêng nếu muốn có ZIP portable.
