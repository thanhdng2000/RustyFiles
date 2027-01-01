# Bàn giao RustyFiles Desktop (bản custom Commander)

Quy tắc: sau mỗi thay đổi, tự cập nhật file này và CLAUDE.md. Mục mới nhất ở trên. Hành vi Commander mode và vị trí mã: `docs/custom-release.vi.md`.

## 2027-01-01: nút Restart không cài bản cập nhật `-commander` (`v1.3.6-commander.3`)

- Chủ repo tải xong `v1.3.6-commander.2`, bấm Restart nhiều lần mà vẫn ở `commander.1`, không có thông báo nào.
- Nguyên nhân: upstream 1.3.6-beta.1 hỏi lại kênh cập nhật cho bản đã tải (`installer.rs` `channel_takes`, dùng trong `takes`), chỗ này
  chưa có ngoại lệ `commander::fork_release` như lúc đọc danh sách bản phát hành, nên kênh Stable từ chối bản của chính fork.
  Đã thêm ngoại lệ và test `a_downloaded_release_of_the_fork_is_installed_on_every_channel`.
- `commander.1` và `commander.2` còn lỗi này: lên `commander.3` phải chạy Setup.exe, hoặc đóng app rồi
  `Update.exe apply -p <gói full.nupkg>`. Máy chủ repo đã lên `commander.2` theo cách sau.
- Đã phát hành `v1.3.6-commander.3` và cài lên máy chủ repo cùng ngày, cũng bằng `Update.exe apply`; app chạy lại bình thường.
- Đã kiểm: test rf-app (chỉ hỏng hai bài `themes_market` đã biết). Chưa thử: nút Restart thật, chỉ thử được ở lần cập nhật sau `commander.3`.

## 2027-01-01: Ferry ghi đè file giống hệt, file khác thì thêm timestamp; chữ A / 가 trên dock to hơn

- Yêu cầu của chủ repo: file nhận về trùng tên, loại và kích thước thì tự ghi đè; khác thì thêm thời điểm hiện tại trước phần mở
  rộng, `anh1_20270101_1329.jpg`. Thêm công tắc "Replace a file that is the same" dưới "Files from this device" của từng thiết bị
  tin cậy (Settings → Add-ons → Ferry), mặc định tắt, chỉ có ở Commander mode.
- Quy tắc nằm ở `rf-win/src/commander_received.rs`; Ferry hỏi qua `NearbyListener::received_name`. File organizer cũng hỏi khi tự
  chạy trên thư mục riêng của thiết bị, vì file trùng nằm ở Photo / Video / Files chứ không ở thư mục nhận. Chi tiết: CLAUDE.md.
- Chữ chế độ gõ (A / 가) trên dock quá nhỏ: nút ngôn ngữ dùng cỡ 11 px cho cả mã ba chữ (ENG) lẫn một chữ. Một chữ giờ là 19 px,
  cao bằng các biểu tượng bên cạnh (`dock/right.rs` `lang_text`).
- Đã kiểm: test rf-core, rf-nearby, rf-settings, rf-win, rf-app qua, trừ các bài hỏng đã biết (hai bài `themes_market`; bài đo giờ
  của `sta` qua khi chạy riêng). Có một bài gửi file thật giữa hai thiết bị trên 127.0.0.1. Chạy app (profile fast, cấu hình riêng)
  với organizer chia vào Photo / Video: file giống hệt bị ghi đè, khác cỡ hoặc khác loại được thêm `_20270101_1454`, file cũ còn nguyên.
- Chưa thử: nhận file từ iPhone thật; chưa nhìn công tắc mới và chữ A trên màn hình.
- Phát hành bằng tag `v1.3.6-commander.2`; không cài bản build ở máy (quy tắc semver).

## 2026-12-30: merge upstream 1.3.6-beta.1 và phát hành `v1.3.6-commander.1`

- Merge `upstream/main` (`975608b83`, 698 commit, bản 1.3.6-beta.1) vào `custom/commander-keyboard`, giữ Commander trước.
  Không có thay đổi theme nào từ upstream.
- Xung đột đã gỡ (11 chỗ):
  - `settings.rs`: `directlook_reload` giữ `preview_html_page` + `commander_mode`; giữ khối rebind/app_icon của fork, thêm
    `animations` → `cx.set_reduce_motion` của upstream; giữ `window_changed || s.commander_mode != old.commander_mode`.
  - `workspace.rs`: giữ `win_e_tab` (`own_window = launch_in_new_window && !ours && !win_e_tab`); hàng địa chỉ giữ
    `commander_address_buttons` và thêm nút Status Center mới của upstream (`window_buttons`).
  - `folder_view.rs`: `heat_now` dùng `tints_by_age` của upstream, giữ trường `focused` của fork; `preview_target` /
    `cursor_entry` trả None khi đang đứng ở hàng `[..]`; mở file theo dấu bàn phím của Commander, còn lại `open_entries_in`
    của upstream; `on_key_down` có khối Ctrl+lên/xuống khi đổi tên của upstream rồi mới tới `on_typeahead`.
- Test mới của upstream `every_setting_with_a_row_has_a_title` đòi tên cho `commander_ferry_devices`: thêm vào `LABELS`
  ("Bu cihazdan gelen dosyalar") và thêm `commander_ferry.rs` vào `page_sources` của test.
- Đã kiểm: `cargo check --locked -p rf-app --bin rustyfiles` qua; `cargo test -p rf-app -p rf-settings -p rf-core --lib`: chỉ
  còn các bài hỏng đã biết (xem CLAUDE.md). Chưa chạy trên cửa sổ thật.
- Tag là `v1.3.6-commander.1`, không phải `v1.3.6-beta.1-commander.1`: bản đã cài (1.3.5-commander.5) chỉ nhận bản fork khi
  phần sau dấu `-` bắt đầu bằng `commander` (`commander::fork_release`). Không cài bản build ở máy (quy tắc semver).
- Đã phát hành ở `66373e882`: pre-release, x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job Linux hỏng như mọi lần.

## 2026-12-30: phát hành `v1.3.5-commander.5`

- Tag ở `43569ebf0` (hộp "tên đã có" sáng sẵn Replace). Pre-release, x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job
  Linux hỏng như mọi lần.

## 2026-12-30: hộp "tên đã có" luôn sáng sẵn Replace (Commander mode)

- Chủ repo (ảnh chụp khi move bằng F6): hộp "This name already exists here" lại sáng sẵn Keep both; muốn như trước, luôn ở Replace.
- Nguyên nhân: upstream (1.3.5) thêm `conflict_in_dialog` + câu trả lời chính trong Cài đặt; `first_highlight` sáng câu đó (ở máy
  chủ repo là Keep both). Thêm `commander::conflict_first`: Commander mode luôn sáng Replace (chỉ số 0 của `BIG`), trừ khi có thư
  mục cloud (không có Replace), khi đó và khi tắt mode thì theo upstream. Hook 2 dòng trong `conflict_dialog.rs`.
- Đã kiểm: `cargo test -p rf-app --lib conflict` 2/2 qua (test mới `the_conflict_dialog_lights_replace_in_the_mode`). Chưa chạy
  trên cửa sổ thật. **Không cài** bản build ở máy (bản workspace là 1.3.5, quy tắc semver); cần phát hành `v1.3.5-commander.5` để
  chủ repo nhận qua Check for updates.

## 2026-12-30: app iPhone tách ra repo riêng DFiles

- Theo yêu cầu của chủ repo: app iPhone (trước ở `ios/`, `crates/rf-ios` trên nhánh `feature/ios-receive`, build 31) giờ là repo
  **DFiles** ở `F:\GMPIT INS\Tools\DFiles` (GitHub private `thanhdng2000/DFiles`), đổi tên app thành DFiles, có thêm bản Android.
- Đã xóa khỏi RustyFiles: worktree `.claude/worktrees/ios-receive` và `ios-ferry`, nhánh local `feature/ios-receive` /
  `feature/ios-ferry`, nhánh trên GitHub `origin/feature/ios-ferry`, thư mục ảnh góp ý `photo_fb/` (chuyển sang DFiles). Lịch sử
  96 commit của hai nhánh đó lưu ở `F:\GMPIT INS\Tools\DFiles-history-from-RustyFiles.bundle`
  (`git fetch <bundle> feature/ios-receive` trong repo này để lấy lại).
- Nhánh `custom/commander-keyboard` không có code app iPhone nên không đổi gì ngoài CLAUDE.md và file này. `crates/rf-nearby`
  (phía máy tính của Ferry) giữ nguyên.
- Không build, không cài bản desktop nào.
## Phát hành ngày 2026-12-29: `v1.3.5-commander.4`

- Tag ở `480e2f5d` (Ferry: file nhận trùng tên thêm thời gian vào sau tên). Pre-release, có x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job Linux hỏng như mọi lần.
- Không cài đè bản build ở máy (lý do semver như trên); người dùng cập nhật qua Check for updates.

## Cập nhật ngày 2026-12-29 (Ferry: file nhận trùng tên thêm thời gian vào sau tên; Commander mode; chưa build bản phát hành)

- Theo yêu cầu: file (hay thư mục) nhận qua Ferry mà tên đã có trong thư mục nhận thì thêm thời gian lúc nhận vào sau tên,
  `IMG_0001_20261229_182045.JPG`, thay cho " (2)" của Ferry; tên có thời gian cũng trùng thì mới thêm " (2)". Chỉ khi bật
  Commander mode; tắt thì như cũ. Định dạng `_yyyymmdd_hhmmss` là lựa chọn của mình (giống F7 nhưng có giây để ít trùng).
- Mã: `rf-nearby` thêm phương thức mặc định của fork `NearbyListener::taken_suffix` (trả `None`: số như cũ), `transfer.rs`
  `targets_stamped` / `free_name_if` / `with_end`; `rf-app` `ferry.rs` gọi `commander_ferry::taken_suffix`. Ứng dụng iPhone và Mac
  giữ mặc định.
- Kiểm tra: `rf-nearby` 16/16 (bài mới `a_taken_name_takes_the_listeners_stamp`: file, thư mục, tên có thời gian bị trùng, không
  có thời gian), `commander_ferry` 7/7 (bài mới về định dạng), `cargo check -p rf-app`. Chưa thử gửi thật từ iPhone.
- Chưa build bản phát hành và chưa cài: phiên bản workspace là `1.3.5`, bản cài tay sẽ chặn cập nhật `-commander`; cần phát hành
  `v1.3.5-commander.4` để cài.

## Phát hành ngày 2026-12-29: `v1.3.5-commander.3`

- Tag ở `3093e1ba` (bỏ chức năng đổi HEIC → JPG của Ferry). Pre-release, có x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job Linux hỏng như mọi lần.
- Không cài đè bản build ở máy (lý do semver như trên); người dùng cập nhật qua Check for updates.

## Cập nhật ngày 2026-12-29 (bỏ chức năng đổi HEIC → JPG của Ferry; chưa build, chưa cài)

- Theo yêu cầu "bỏ luôn chức năng convert file trong setting": gỡ hai công tắc "Convert HEIC photos to JPG" và "Send the HEIC originals to the Recycle Bin" ở dưới thẻ thiết bị tin cậy, cùng toàn bộ mã đổi ảnh. Còn lại duy nhất dòng "Files from this device" (thư mục nhận riêng theo thiết bị).
- Mã: xóa `rf-win/src/commander_heic.rs`. Hàm kiểm tra ổ có cắm không (`reachable`) chuyển sang `rf-win/src/commander_drives.rs`. Trong `commander_ferry.rs`, bỏ đoạn ghi nhớ thiết bị đang gửi, hàng đợi đổi ảnh và các hàm `finished` / `after_marking` / `converts` / `convert_arrived`. Gỡ các hook tương ứng trong `ferry.rs` (giờ chỉ còn 4 chỗ khác upstream). Bỏ `heic_to_jpg`, `delete_heic` khỏi `CommanderFerryDevice`; file settings cũ còn hai khóa này vẫn đọc được, vì serde bỏ qua khóa lạ. Xóa 4 câu chữ trong `i18n_en.rs`.
- Trước đó đã thử gắn bộ giải mã `heifer` dưới dạng DLL riêng (`rustyfiles_heic.dll`, nạp khi cần, gỡ sau mỗi ảnh). Nó giải mã được ảnh thật của người dùng mà không cần HEVC, nhưng người dùng yêu cầu dừng, nên đã gỡ sạch và không commit gì.
- Test: `commander_ferry` 6/6, `commander_drives` 1/1, settings 300/300.
- Chưa build release, chưa cài, chưa chạy giao diện thật để xem.

## Phát hành ngày 2026-12-29: `v1.3.5-commander.1` và `v1.3.5-commander.2`

- `v1.3.5-commander.1` (tag ở `37457af4`, bản gộp upstream 1.3.5) và `v1.3.5-commander.2` (tag ở `c0e8115a`, thêm Ferry theo thiết bị). Cả hai là pre-release, có Setup.exe, Portable.zip, nupkg x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job Linux hỏng như mọi lần.
- Không cài đè bản build ở máy: bản build tại chỗ mang version `1.3.5`, cao hơn `1.3.5-commander.N` theo semver, nên nút Update sẽ không bao giờ thấy bản mới. Người dùng tự cập nhật qua Check for updates; lần đầu bấm báo "up to date" vì bản phát hành chưa đăng xong.

## Cập nhật ngày 2026-12-29 (Ferry: thư mục nhận theo thiết bị, HEIC → JPG; chưa build, chưa cài)

- Theo yêu cầu: trong Commander mode, mỗi thiết bị tin cậy của Ferry (Settings → Add-ons → Ferry → Trusted devices) có thêm các dòng dưới thẻ của nó:
  - "Files from this device": thư mục riêng, kèm nút Default / Change…; trống thì dùng thư mục chung.
  - "Convert HEIC photos to JPG": chất lượng 95, giữ EXIF (ngày chụp, vị trí), xoay đúng chiều.
  - Khi bật đổi: "Send the HEIC originals to the Recycle Bin". Tắt thì file gốc chuyển vào thư mục `HEIC` cạnh JPG.
- Mã: `commander_ferry.rs` (thiết lập, giao diện, chạy đổi ngầm sau khi nhận xong), `rf-win/src/commander_heic.rs` (tìm, đổi, cất HEIC), hook một dòng trong `ferry.rs`, `settings.rs`, `lib.rs`. `rf-nearby` thêm method mặc định `NearbyListener::inbox_for` cho file nhận tự động; bản macOS không phải sửa.
- Bấm Forget một thiết bị thì thiết lập riêng của nó cũng bị xóa. Thư mục trên ổ không còn (USB đã rút) thì file về thư mục chung.
- Test: `commander_ferry` 8/8, `commander_heic` 3/3, rf-nearby qua, test settings/i18n/ferry 55/55.
- **Máy này không đổi được HEIC thật**: có HEIF Image Extensions nhưng thiếu **HEVC Video Extensions**. Một ảnh HEIC thật (`heix`) báo "no decodable detail image" và được giữ nguyên, đúng thiết kế. Muốn đổi được phải cài HEVC Video Extensions (Microsoft Store; bản "from Device Manufacturer" miễn phí).
- Review độc lập: không có lỗi nghiêm trọng. Đã sửa 2 điểm quan trọng:
  - Thư mục trên ổ mạng không còn làm treo cửa sổ: chỉ xem danh sách ổ (`GetLogicalDrives`), không đụng vào đĩa.
  - Việc đổi ảnh chạy sau khi file được đánh dấu "tải từ nơi khác" (Mark of the Web), trên chính luồng đánh dấu đó; JPG cũng được đánh dấu; thông báo nhận xong mở thư mục thay vì file sắp bị chuyển; việc chuyển file gốc thử lại khoảng 2 giây nếu file đang bị giữ.
- **Chưa kiểm chứng: ảnh dọc của iPhone có ra JPG đúng chiều không.** Bộ giải mã HEIF của Windows phải tự xoay ảnh; máy này không có HEVC nên chưa thử được. Trước khi bật "Send the HEIC originals to the Recycle Bin", hãy thử với một ảnh dọc (để mặc định giữ gốc trong thư mục `HEIC`).
- Để sau (nhỏ):
  - Forget lỗi ở Ferry vẫn xóa thiết lập riêng.
  - Thiết bị bị bỏ tin cậy bằng cách khác thì thiết lập riêng vẫn còn.
  - Cảnh báo thiếu codec in một dòng cho mỗi file.
  - Lỗi khi đưa vào Thùng rác không được báo; việc xóa đó còn vào danh sách Ctrl+Z.
  - Thư mục `HEIC` có sẵn trong thư mục được gửi cũng bị đổi.
  - Thư mục không tạo được (không có quyền) làm lỗi cả lần nhận.
  - Đổi ảnh không có tiến trình, không hủy được.
- Chưa thử: chưa nhận file thật từ iPhone/laptop; chưa chụp được giao diện (các dòng chỉ hiện khi đã có thiết bị ghép đôi, cần xem trên máy thật).

## Cập nhật ngày 2026-12-29 (gộp upstream 1.3.5)

- Gộp `upstream/main` (`7aabae94`, bản 1.3.5 chính thức, khoảng 20 bản vá bảo mật) vào `custom/commander-keyboard`: commit merge `9e3d2b17`, 3.611 commit mới (2.133 không phải merge). Chưa push, chưa phát hành.
- Xung đột 15 tệp, giữ Commander trước:
  - `app_icon.rs`: `on_window_opened` mới của upstream lấy icon qua `commander::app_icon` (Commander mặc định icon Explorer).
  - `installer.rs`: `REPO` vẫn là fork; upstream giờ tự đọc danh sách release (`release_tags`), nên hook `commander::fork_release` chuyển vào đó (giữ bản `-commander` ở mọi kênh, kể cả Stable). Kênh Nightly của fork không đọc repo nightly của upstream.
  - `folder_view.rs` (12 chỗ): con trỏ Commander, Space đánh dấu, Enter/F3 theo con trỏ, viền con trỏ đặt trước vòng focus mới của upstream; `toggle_cursor_selection` nay gọi `bump_selection` (số đếm của lựa chọn được cache).
  - `workspace.rs` (8 chỗ): icon tab qua `tab_folder_icon` mới + `commander_place_icon`; `render_statusbar` vẫn nhận `&mut Window` (phím cho câu hỏi trùng tên); thanh F3–F8 giữ nguyên dưới danh sách; đường dẫn trên pane vẫn ẩn.
  - `transfer_view.rs` + `commander_transfer.rs`: nút theo phím của fork nhận `conflict_primary` mới của upstream; không còn "Replace" cho thư mục, không có "tên khác" cho bản chép lên đám mây, như upstream.
  - Các tệp còn lại: `settings.rs`, `sidebar_tree.rs`, `conflict_dialog.rs`, `command_palette.rs` (thêm Alt+F1/F2 chọn ổ), `bookmarks_bar.rs`, `icons.rs`, `lib.rs`, `look/app.rs`, `rf-win` `lib.rs` / `shell.rs`.
- Upstream bỏ gpui-component, thay bằng thư viện riêng `rf-ui`: các tệp fork (`commander.rs`, `commander_icons.rs`, `commander_workspace.rs`, `rf-settings/commander_hooks.rs`) chuyển sang `gpui` / `rf_ui`. Ba glyph (`ban`, `close`, `ellipsis-vertical`) bị bỏ vì upstream không còn các icon đó.
- `commander_mode` được đặt vào `settings_spec.rs` (trang Files, mục Ayrıntılar görünümü), nên test settings không còn lỗi vì nó.
- Theme mới của upstream (`themes/zed/argus-mono`) không lấy, theo quy tắc 17 theme.
- Kiểm tra: `cargo check` qua; số tham chiếu `commander` trong từng tệp không giảm. Test rf-app 3.096 qua / 8 lỗi, rồi 6 sau khi sửa. Các lỗi còn lại không phải của fork: 2 `themes_market`, `preview` (thumbnail .txt), 2 `archive_view` (máy dùng bảng mã Hàn 949). rf-win: `datefmt` (cũ) và 2 test đo thời gian, chạy riêng thì qua. rf-core và rf-settings đều qua.
- Chưa thử: phím trên cửa sổ thật.

## Phát hành ngày 2026-12-23: `v1.3.4-commander.1`

- Tag ở `97c9206b` (bản gộp 1.3.4-beta.1 + themes 17). Release (pre-release) https://github.com/thanhdng2000/RustyFiles/releases/tag/v1.3.4-commander.1: Setup.exe, Portable.zip, nupkg x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job Linux hỏng như mọi lần.
- Máy trên `1.3.3-commander.3` hoặc `1.3.0-commander.x` tự thấy bản này; `1.3.3-commander.1/.2` phải cài tay bằng Setup.exe. Bản cài trên máy này là `3af098ff` (cùng mã nguồn, chỉ khác tài liệu và `themes/`). Chưa thử cập nhật thật trên máy khác.

## Cập nhật ngày 2026-12-23 (themes/ của fork chỉ còn 17 theme)

- Theo yêu cầu "chỉ sử dụng các themes đang có ở local" rồi "commit nó lên repo của tôi": `themes/` của fork chỉ còn 17 theme, đặt phẳng theo id. Gồm 10 theme giống Windows nhất do tôi chọn bằng cách so màu với Windows 11 Explorer:
  - Tối: `charcoal-theme--charcoal`, `charcoal-theme--charcoal-minimal`, `dark-pop-ui--soft-dark-pop-ui`, `base16--base16-material-darker`, `dark-pop-ui--dark-pop-ui`.
  - Sáng: `vscode-2026-theme--vs-code-light-2026`, `vscode-classic-themes--light-2026-vs-code`, `vscode-light-modern--vscode-light-modern`, `vscode-classic-themes--light-modern-vs-code`, `air-theme--air-light`.
  - Cùng 7 theme người dùng đặt vào: `1984-theme--1984-light`, ba `aquarium`, ba `ariake`.
- Các theme gốc của upstream (15 theme của rustyfiles và `themes/zed/`) đã bị xóa khỏi fork, có chủ đích. `%APPDATA%\rustyfiles\themes` trên máy cũng có đúng 17 theme này.
- Hệ quả: test `themes_market` đọc tệp theme trong repo sẽ hỏng; lần gộp upstream sau, xung đột sửa/xóa trong `themes/` thì giữ xóa.
- Cách chọn theme giống Windows: chấm điểm bằng script `winlike.py` trong scratchpad (ΔE trung bình có trọng số: nền, thanh bên, vùng danh sách, thẻ, chữ, màu nhấn, viền). Các theme tên "Windows 10/95/NT" thực ra là bảng màu terminal, nền `#0C0C0C`.

## Cập nhật ngày 2026-12-23 (gộp upstream 1.3.4-beta.1; bản đang cài: `3af098ff`)

- Gộp 392 commit (147 không phải merge) của `upstream/main` (`42d03281`, 1.3.4-beta.1) vào `custom/commander-keyboard` (commit merge `3af098ff`, nhánh tạm `merge/upstream-2026-12-23`). Chưa push, chưa phát hành.
- Xung đột 9 chỗ / 4 tệp, giữ Commander trước: `folder_view.rs` (phím Thùng rác của upstream trước, rồi `[..]`/↑↓ Commander), `settings_view.rs` (form báo lỗi mới của upstream, `RELEASES_URL` vẫn trỏ fork), `transfer_view.rs` + `workspace.rs` (giữ chữ ký có `QuestionKeyboard`/`&mut Window` của fork, lấy `views_for(window.window_handle(), ...)` của upstream).
- Kiểm tra: `cargo check` rf-app + rf-dialog qua; số dòng hook Commander từng tệp y hệt trước khi gộp; sửa dấu `/`, `fork_release`, `REPO` còn nguyên. Test: chỉ 4 lỗi cũ đã biết. Chụp ngầm: `[..]`, thanh F3–F8, nút Sắp xếp/Bố cục, icon Explorer đều còn.
- Đã cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261223-151911`; đã mở lại app.
- Theo yêu cầu, đã chép 1.967 theme của repo gốc (`themes/` và `themes/zed/`, dàn phẳng theo id như kho theme cài) vào `%APPDATA%\rustyfiles\themes`. Thấy thêm thư mục `zed` ở đó và 1.953 thư mục theme chưa commit trong `themes/` của repo (tạo 15:03, không phải phiên này): chưa xóa, chờ người dùng.
- Chưa thử: phím trên cửa sổ thật.

## Cập nhật ngày 2026-12-23 (Check for updates không thấy bản của fork; bản đang cài: `d5742486`)

- Lỗi: About báo "rustyfiles is up to date" dù đã có `v1.3.3-commander.2`. Nguyên nhân: upstream thêm bộ lọc kênh cập nhật (`installer.rs` `ChannelSource`). Bản chạy có `CARGO_PKG_VERSION` = `1.3.3-beta.1` nên theo kênh Canary, mà Canary chỉ nhận bản `-beta`; `1.3.3-commander.N` bị loại.
- Sửa: `commander::fork_release` (bản `-commander`) luôn được nhận ở mọi kênh, và luôn hỏi pre-release. Test `the_forks_releases_are_updates_on_every_channel`; test `commander` + `installer` 43/43 qua.
- Máy đang chạy `1.3.3-commander.1` hoặc `.2` không tự lên được (chính bộ lọc chặn): cài tay `v1.3.3-commander.3` một lần bằng Setup.exe. Máy còn `1.3.0-commander.x` (mã cũ, không có bộ lọc) vẫn tự cập nhật.
- Phát hành `v1.3.3-commander.3` (tag ở `d5742486`, pre-release): https://github.com/thanhdng2000/RustyFiles/releases/tag/v1.3.3-commander.3 — Setup.exe, Portable.zip, nupkg x64 + ARM64, VirusTotal qua, ghi chú tiếng Việt đã gắn. Job Linux hỏng như trước.
- Lần build đầu dừng với mã 127, log không có lỗi biên dịch; build lại thì qua (16 phút). Đã cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261223-135638`; đã mở lại app.

## Phát hành ngày 2026-12-23: `v1.3.3-commander.2`

- Push `custom/commander-keyboard` (`e896809f`) và tag `v1.3.3-commander.2` lên `origin`. Release (pre-release) https://github.com/thanhdng2000/RustyFiles/releases/tag/v1.3.3-commander.2: Setup.exe, Portable.zip, nupkg x64 + ARM64, VirusTotal qua; ghi chú tiếng Việt đã gắn. Job Linux hỏng như lần trước (fork không phát hành Linux).
- Gồm: nút Sắp xếp / Bố cục trên hàng địa chỉ, F7 tên theo giờ, sửa dấu `/` ở hộp Open. Chưa thử cập nhật thật trên máy khác.

## Cập nhật ngày 2026-12-23 (F7: thư mục mới tên theo giờ)

- Commander mode: F7 (phím và nút trên thanh F3–F8) tạo thư mục tên `yyyymmdd_hhmm` (ví dụ `20261223_1138`; trùng thì `20261223_1138 (2)`), ô đổi tên mở sẵn và giữ nguyên chờ người dùng bấm Enter (Esc giữ tên giờ). Ô đổi tên luôn mở, kể cả khi tắt "đổi tên sau khi tạo". Ctrl+Shift+N và menu New vẫn là "New folder" như upstream. Trong archive, FTP, thiết bị: như upstream.
- Mã: action `commander::NewStampedFolder` (phím F7 và nút F7), xử lý ở `commander_workspace.rs` `commander_actions`, tạo ở `folder_view/commander.rs` `create_stamped_folder`, `stamp_name`. Test `f7_names_the_folder_for_the_minute`; test `commander` 22/22 qua.
- Chưa thử trên cửa sổ thật (desktop ẩn không nhận phím).
- Bản đang cài: `161f6ce8` (gồm cả sửa dấu `/` ở hộp Open). Build như CI, cargo exit 0; cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261223-120615`; đã mở lại app. DLL hộp thoại mới đã đăng ký (`dialog\1.3.3-beta.1-7f400-6b2b37b9`).

## Cập nhật ngày 2026-12-23 (hộp Open: đường dẫn dùng dấu `/`)

- Lỗi: trong Sql+ (Ctrl+O, hộp Open của rustyfiles), dán `F:/PERS/_ClaudeWork/PQR/...md` rồi bấm Open thì không mở gì. Nguyên nhân: `picker.rs` `resolve` để nguyên dấu `/`, `rf-dialog` `item_for` đưa nó cho `SHCreateItemFromParsingName` (lỗi `0x80070057`) và `SHSimpleIDListFromPath` (rỗng), nên app nhận danh sách rỗng như khi bấm Cancel. Log có `picker answer: The pipe is being closed`.
- Sửa ở cả hai đầu: `resolve` đổi `/` thành `\` (chỉ trên Windows), `item_for` cũng đổi trước khi gọi Windows. Test mới trong `picker::tests::names_round_trip`; `picker::` 16/16 qua, `rf-dialog` biên dịch được. Lỗi này là của upstream, không thuộc Commander.
- App đã nạp DLL cũ (Sql+ đang mở) phải khởi động lại mới dùng DLL mới. Chưa thử trên Sql+ thật.

## Cập nhật ngày 2026-12-22 (nút Sắp xếp / Bố cục trên hàng địa chỉ; bản đang cài: `1d433b2d`)

- Commander mode bật: nút Sắp xếp (⇅) và Bố cục (⊞) của thanh lệnh có thêm một bản ở hàng địa chỉ, giữa ô tìm kiếm và nút Status Center (người dùng khoanh vị trí). Thanh lệnh vẫn giữ nút của nó. Commander tắt: không có. Mã: `commander_workspace.rs` `commander_address_buttons`, hook một dòng trong `workspace.rs` `render_toolbar`. Menu mở ngay dưới nút.
- Chụp ngầm bằng `tools/hidden-shot.ps1`: bật thì hai nút hiện đúng chỗ, tắt thì không. Chưa thử bấm mở menu (desktop ẩn không nhận chuột).
- **Sửa sai của mục dưới:** lệnh build cũ `-p rf-app --bin rustyfiles --bin directlook` nay lỗi (upstream chuyển `directlook.exe` sang `rf-launcher`), và `| tail` che mất lỗi. Bản "cài đè" lúc 15:25 thực ra vẫn là exe cũ. Lần này build như CI (`-p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher`, cargo exit 0, 20 phút), cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261222-162504`; đã mở lại app. `rustyfiles-elevated.exe` không nằm trong script nên vẫn là bản cũ.
- Release `v1.3.3-commander.1` trên GitHub do CI build nên đúng, nhưng chưa có hai nút này. Chưa push.

## Cập nhật ngày 2026-12-22 (gộp upstream 1.3.3-beta.1; bản đang cài: `33172e72`)

- Gộp toàn bộ 920 commit của `upstream/main` (`e72bac69`) vào nhánh `merge/upstream-2026-12-22` (commit merge `33172e72`), ưu tiên giữ Commander mode. Chưa đưa sang `custom/commander-keyboard`, chưa push.
- Upstream chuyển Settings sang crate mới `crates/rf-settings`. Trường `commander_mode` và năm hook (icon, cỡ chữ danh sách, `text_rem`) đặt lại ở đó, hỏi qua tệp riêng `rf-settings/src/commander_hooks.rs`, do `commander::sync` cập nhật.
- Upstream có tính năng giống của fork (đều tắt mặc định): hàng ".." (`parent_row`), phím Total Commander (`tc_keys`), vòng Tab (`tab_focus_cycle`). Khi Commander bật: hàng `[..]`, ↑/↓ và Space của Commander chạy trước, hàng ".." của upstream tắt. Tên trùng của fork được thêm tiền tố: `commander_parent_focus`, `commander_parent_row`, `commander_focus_parent_row`, `render_commander_parent_row`, `commander_sidebar_key`.
- Kiểm tra: `cargo check` rf-app và rf-dialog qua. Test rf-app/rf-win/rf-core/rf-settings: chỉ còn 3 lỗi cũ đã biết, thêm `preview::tests::the_pane_asks_for_a_programs_and_shortcuts_own_icon_at_256_px` (máy này có trình thumbnail đăng ký cho `.txt`, phụ thuộc máy, fork không sửa `preview.rs`). Số dòng hook Commander ở mọi tệp bằng hoặc nhiều hơn trước khi gộp.
- Chụp ngầm bằng `tools/hidden-shot.ps1`: Commander bật có `[..]` + đường dẫn cắt đầu, thanh F3–F8, icon Explorer, ẩn thanh đường dẫn nhỏ; Commander tắt giống upstream.
- Chưa thử: các phím (↑/↓ lên `[..]`, Space, Esc, Tab/Ctrl+Tab, F5/F6 trùng tên) vì desktop ẩn không nhận phím; cần bạn bấm thử trên bản đã cài.
- Đã cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261222-152550`; đã mở lại app.
- Theo yêu cầu, đã push `custom/commander-keyboard` (`d20d8d27`) lên `origin` và tag `v1.3.3-commander.1`; workflow Release build và tạo pre-release trên fork. Push lần đầu bị ngắt ("remote end hung up", 920 commit): chạy lại với `git -c http.postBuffer=524288000 push` thì qua. Upstream thêm job Linux vào `release.yml`: hai job `linux` và `linux-upload` hỏng (fork không phát hành Linux), không chặn bản Windows. Release https://github.com/thanhdng2000/RustyFiles/releases/tag/v1.3.3-commander.1 (pre-release) có Setup.exe, Portable.zip, gói nupkg x64 + ARM64, `releases.win.json`; VirusTotal qua; đã gắn ghi chú tiếng Việt. Chưa thử cập nhật thật trên máy khác.

## Cập nhật ngày 2026-12-21 (chỉ sửa CLAUDE.md; bản đang cài vẫn là `7d6f8702`)

- `/init`: CLAUDE.md đã có, chỉ bổ sung: remote `upstream` (gelenmedya) và `origin` (fork thanhdng2000); năm crate còn thiếu (rf-convert, rf-glass, rf-elevate, rf-launcher, rf-linux); GPUI nay vá từ `gelenmedya/rf-gpui`, không còn là fork `gpui-pre-windows`.
- Kiểm tra bằng cách đọc `Cargo.toml` và `git remote -v`. Không đổi mã, không build, không cài.

## Cập nhật ngày 2026-12-18 (đường dẫn [..] cắt ở đầu; bản đang cài: `7d6f8702`)

- Người dùng chọn "Cắt ở đầu": vẫn canh trái ngay sau "[..]", nhưng đường dẫn dài thì phần đầu thay bằng "…" (`text_ellipsis_start` của GPUI), nên luôn thấy tên thư mục đang mở. Chỉ trong Commander mode.
- Test `commander::` + `parent_row` 11/11 qua. Kiểm tra ngầm bằng `tools/hidden-shot.ps1`: hai panel hiện "…224\scratchpad\...\Final versions", canh trái.
- Đã cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261218-104137`; đã mở lại app.

## Cập nhật ngày 2026-12-18 (đường dẫn trên dòng [..] canh trái; bản đang cài: `2524683a`)

- Theo yêu cầu "Chuyển sang canh trái": đường dẫn đầy đủ nằm ngay sau "[..]", canh trái, dài quá thì kết thúc bằng "…". Vẫn chỉ có trong Commander mode.
- Mã: `folder_view/commander.rs` `render_parent_row`. Test `commander::` + `parent_row` 11/11 qua.
- Kiểm tra ngầm bằng `tools/hidden-shot.ps1`: hai panel đều hiện đường dẫn canh trái, cắt "…" ở cuối. Đã cài đè, SHA-256 bốn tệp khớp; sao lưu `%LOCALAPPDATA%\rustyfiles\backup-custom-20261218-102132`; đã mở lại app.

## Cập nhật ngày 2026-12-18 (dòng [..] hiện đường dẫn đầy đủ; bản đang cài: `5000f98c`)

- Commander mode bật: dòng `[..]` của mỗi panel hiện đường dẫn đầy đủ của thư mục panel đó, canh phải, màu chữ phụ; đường dẫn dài thì bị cắt ở bên trái để tên thư mục cuối vẫn đọc được. Tắt Commander mode: không có dòng `[..]` nên cũng không có đường dẫn.
- Mã: `folder_view/commander.rs` (`render_parent_row`, `parent_row_path`), test `the_parent_row_shows_the_folders_full_path`; `commander::` và test mới 11/11 qua.
- Kiểm tra chạy ngầm bằng `tools/hidden-shot.ps1` (mới): bản release chạy trên một desktop ẩn với cấu hình riêng, chụp bằng PrintWindow, không hiện gì trên màn hình người dùng. Commander bật: đường dẫn hiện ở hai panel, canh phải, cắt bên trái. Commander tắt: không có dòng `[..]`.
- Đã cài đè: SHA-256 bốn tệp khớp. Sao lưu: `%LOCALAPPDATA%\rustyfiles\backup-custom-20261218-100621`. Đã mở lại app.
- Chưa thử: bấm vào phần đường dẫn (cả dòng vẫn là nút lên thư mục cha, nhấp đúp để lên); thư mục mạng và đường dẫn rất ngắn như `C:\`.

## Quy tắc ngày 2026-12-18: test chạy ngầm

- Người dùng: "Các tác vụ test cần phải chuyển qua chế độ chạy ngầm". Từ nay không mở cửa sổ, không click, không gửi phím trên màn hình người dùng khi test (`tools/ui.ps1` chỉ dùng trên desktop ẩn hoặc khi được hỏi trước). Dùng `cargo test`, `rustyfiles.exe --win-e` rồi kiểm tra cửa sổ và log.
- Lý do: khi chụp ảnh cho release `v1.3.0-commander.2` đã chạy một bản thử có cửa sổ, click và phím đè lên ứng dụng người dùng đang làm. Bản thử đã đóng, ổ `R:` (subst) đã gỡ, rustyfiles đã cài được mở lại.
- Release `v1.3.0-commander.2` (tag ở `62d152a9`): ảnh trong `docs/images/commander/`, chụp bằng cấu hình và dữ liệu mẫu riêng.

## Cập nhật ngày 2026-12-18 (Win+E mở Home ở tab mới; bản đang cài: `a350b886`)

- Commander mode bật: Win+E luôn mở Home ở một tab mới của cửa sổ đang mở (chỉ một cửa sổ), bỏ qua "Open File Explorer to" của Explorer và cài đặt "Mở thư mục từ chương trình khác ở cửa sổ mới". Tắt Commander mode: như upstream.
- Mã: `commander::win_e_home`, `commander::win_e_in_a_tab`; hook ở `workspace.rs` (`win_e_place`, `route_ipc_shown`), `shell/keylayer.rs` (`open_files_window`), `lib.rs` (tiến trình mới với `--win-e`). Test mới `win_e_opens_home_in_the_mode`; `commander::` 10/10 và các test `win_e` 5/5 qua.
- Đã build release và cài đè: SHA-256 của `rustyfiles.exe`, `directlook.exe`, `rustyfiles_dialog.dll`, `rustyfiles-shellguard.exe` khớp. Sao lưu: `%LOCALAPPDATA%\rustyfiles\backup-custom-20261218-090755`.
- Đã kiểm tra trên bản đã cài (Commander mode bật, rustyfiles là trình quản lý tệp mặc định, Dock tắt): chạy `rustyfiles.exe --win-e` hai lần thì cửa sổ đang mở có thêm hai tab Home ở cuối, không có cửa sổ hay tiến trình mới.
- Chưa thử bằng phím Win+E thật: lớp phím bỏ qua phím giả lập (injected), nên Win+E giả lập rơi sang File Explorer (đã đóng hai cửa sổ Explorer mở ra do thử). Người dùng cần bấm thử Win+E thật.

## Phát hành lên GitHub ngày 2026-12-17 (chuẩn bị)

- Bản custom tự cập nhật từ Releases của fork: `installer.rs` `REPO` và `settings_view.rs` `RELEASES_URL` trỏ tới `thanhdng2000/RustyFiles` (chú thích `fork`). Theme và add-on vẫn lấy từ upstream. Khi merge upstream, giữ hai dòng này.
- Phát hành: push nhánh `custom/commander-keyboard` và một tag `v*` lên `origin`; `.github/workflows/release.yml` build x64 + ARM64, đóng gói Velopack (Setup.exe, Portable.zip) và tạo Release. Tag có dấu gạch là pre-release. Fork đã có sẵn các tag của upstream nên tag custom dùng dạng `v1.3.0-commander.N`.
- Không ký số (không có secret SignPath), nên Windows SmartScreen sẽ cảnh báo khi chạy Setup.exe. Bước winget bỏ qua với pre-release; VirusTotal cần secret `VT_API_KEY`.
- Bản đã cài trước đó (cài đè thủ công) không do Velopack của fork cài nên không tự nhận bản này.
- Chưa build lại sau thay đổi này (máy Claude không có cargo cho Windows); CI sẽ biên dịch khi push tag.

## Cài đặt ngày 2026-12-17 lúc 16:33 (bản đang cài: `a15eced5`, 1.3.0-beta.2)

- Quy tắc mới của người dùng: "tự động thay exe khi build xong". Sau mỗi lần build release thành công thì tự cài đè, không hỏi lại: không có `jobs\*.jrn`, đóng app, chạy `target/release/Update-RustyFiles.vbs`, so SHA-256, mở lại app.
- Gồm ba thay đổi bên dưới (không chạy ngầm, DirectLook thoát cùng app, icon File Explorer). SHA-256 của `rustyfiles.exe`, `directlook.exe`, `rustyfiles_dialog.dll`, `rustyfiles-shellguard.exe` khớp bản build. `rustyfiles-elevated.exe` không nằm trong script nên vẫn là bản cũ.
- Sao lưu: `%LOCALAPPDATA%\rustyfiles\backup-custom-20261217-163327` (có cả `sq.version`). Quay lại bản cũ: đóng app, chép các tệp đó về `current`.
- Đã kiểm tra trên bản đã cài: không có icon khay nào, icon cửa sổ và shortcut Start menu là icon Explorer, đóng cửa sổ thì DirectLook và rustyfiles đều thoát trong 1 giây. Sau đó đã mở lại app.
- Các thư mục `backup-custom-*` ghi ở mục cũ không còn thấy trong `%LOCALAPPDATA%\rustyfiles` lúc cài. Nên chạy script từ PowerShell thường: thư mục tạo từ ứng dụng Claude trong `%LOCALAPPDATA%` có thể chỉ ứng dụng đó thấy.

## Cập nhật ngày 2026-12-17 (icon mặc định là icon File Explorer)

- Commander mode bật và chưa chọn icon riêng: cửa sổ, taskbar và shortcut dùng icon của `%SystemRoot%\explorer.exe`, đọc lúc chạy, không chép icon của Microsoft vào repo. Icon chọn trong Cài đặt vẫn được ưu tiên. Tắt Commander mode: icon gốc.
- Mã: `commander::app_icon`; hook ở `app_icon.rs` `set`, `settings.rs` (`apply_side_effects`, `update`), `lib.rs`, `installer.rs`. Icon nhúng trong `rustyfiles.exe` và cửa sổ DirectLook không đổi.
- Đã kiểm tra (bản `--profile fast`, cấu hình và `APPDATA` riêng): icon cửa sổ trùng từng điểm ảnh với icon `explorer.exe`, shortcut thử được đổi theo; tắt Commander mode thì cửa sổ dùng icon gốc. Test `commander::`, `last_window::`, `background::`, `settings::`, `settings_transfer::` đều qua. Chưa thử đổi Commander mode khi đang chạy.
- Chạy thử phải đổi cả `APPDATA`: lúc khởi động app ghi icon vào shortcut thật trong Start menu.

## Cập nhật ngày 2026-12-17 (DirectLook thoát cùng rustyfiles trong Commander mode)

- Commander mode bật: rustyfiles thoát (đóng cửa sổ cuối cùng hoặc "Thoát") thì DirectLook thoát theo, kể cả khi bật phím Space toàn hệ thống; DirectLook cũng không hiện icon ở khay. Tắt Commander mode: như upstream. Không đụng tới Dock.
- Mã: `commander::look_leaves` (hook ở `lib.rs` `save_and_quit` và `background.rs` `quit_all`), `commander::look_icon` (hook ở `look/app.rs` `sync_tray`); `settings.rs` `update` báo DirectLook đọc lại cài đặt khi đổi Commander mode.
- Đã kiểm tra (bản `--profile fast`, cấu hình riêng, phím Space toàn hệ thống và icon DirectLook đều bật): Commander mode bật thì cả hai không có icon và cùng thoát khi đóng cửa sổ; tắt thì DirectLook có icon và vẫn chạy. Test `commander::`, `last_window::`, `background::`, `look::` đều qua. Chưa thử: đổi Commander mode khi đang chạy, lệnh "Thoát", đóng khi đang sao chép. Chưa cài đè bản đang dùng.
- Kiểm tra DirectLook riêng: phải tự chạy `directlook.exe --background` vì `RUSTYFILES_MULTI_INSTANCE` không khởi động sẵn nó; đặt thêm `RUSTYFILES_LOOK_INSTANCE`.
- Còn lại: khởi động cùng Windows (`--background`) vẫn chạy ngầm không cửa sổ, và trong Commander mode thì không có icon nào báo hiệu.

## Cập nhật ngày 2026-12-17 (Commander mode không chạy ngầm ở khay hệ thống)

- Commander mode bật: không có icon rustyfiles ở khay hệ thống; đóng cửa sổ cuối cùng là thoát hẳn tiến trình, bất kể cài đặt "Chạy ngầm". Tắt Commander mode: theo cài đặt như upstream.
- Mã: `commander::stays_in_background` trong `commander.rs`; hook ở `settings.rs` (`sync_tray`) và `last_window.rs` (`settle`). Test mới: `the_mode_never_stays_in_the_background`.
- Chưa đổi: Dock là tiến trình riêng, vẫn theo cài đặt của nó (DirectLook: xem mục trên). Khởi động cùng Windows (`--background`) vẫn chạy không cửa sổ.
- Đã kiểm tra (bản `--profile fast`, cấu hình riêng, "Chạy ngầm" bật): Commander mode bật thì không có icon và tiến trình thoát sau 0,1 giây khi đóng cửa sổ; tắt thì có icon và tiến trình vẫn chạy. Test `commander::`, `last_window::`, `background::` đều qua. Chưa thử đóng khi đang sao chép. Chưa cài đè bản đang dùng.

## Hợp nhất ngày 2026-12-17 tại thư mục mới

- Checkout mới: `F:\GMPIT INS\Tools\RustyFiles`, nhánh `custom/commander-keyboard`; merge upstream `6e9b6b89` vào bản custom `9af9de1f`. Luôn ưu tiên giữ các tùy chỉnh Commander của người dùng.
- Giữ cả lựa chọn renderer mới và icon Commander trong DirectLook; giữ icon Commander và tùy chọn icon sidebar mới ở Home. Các nhánh cũ được lưu dưới `refs/remotes/legacy/`, kể cả `feature/dock-win11`.
- Build `cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher` thành công (có cảnh báo). Chạy thử với cấu hình riêng và không có Dock: tiến trình còn chạy, Windows báo responding sau 15 giây; chưa kiểm tra thao tác Commander bằng giao diện.
- Theo yêu cầu, đã chạy `target/release/Update-RustyFiles.vbs`, cài bản 1.3.0-beta.2 và đối chiếu SHA-256 bốn tệp thực thi/thư viện; các hash khớp. Đã sao lưu `sq.version` và cập nhật phiên bản của nó. Bản sao lưu: `%LOCALAPPDATA%\rustyfiles\backup-custom-20261217-151005`. Khởi động lại ứng dụng: tiến trình còn chạy và phản hồi sau 8 giây.
- Giữ checkout cũ: trong `target/release` có `Update-RustyFiles.vbs` ngoài Git và chưa kiểm kê đầy đủ dữ liệu bị Git bỏ qua. Không xóa trước khi xác minh và bảo toàn các dữ liệu cần giữ.

## Tình trạng hiện tại

- Nhánh `custom/commander-keyboard`, dựa trên upstream `a64eda72` (1.3.0-beta.1 và các commit sau tag). Chưa push: các commit từ lần merge 2026-12-16 đến nay chỉ có trên máy này.
- Bản đang cài: `d080137`, phiên bản 1.3.0-beta.1, cài lúc 10:20 ngày 2026-12-17. Bản trước (`9157171`): `%LOCALAPPDATA%\rustyfiles\backup-custom-20261217-101952`.
- PR lên upstream: gelenmedya/rustyfiles#1317, nhánh `pr/commander-mode`. Nhánh đó chưa có các thay đổi từ 2026-12-16.

## Việc còn dở

- `settings_reset::tests::every_field_is_on_a_page_or_kept_or_named` trượt vì `commander_mode` chưa có trong danh sách trường của `settings_reset.rs`. Chưa sửa.
- Hai test khác cũng trượt từ trước: `icon_theme::tests::special_folders_get_their_own_icon_names_without_leaking_to_subfolders` (rf-app) và `datefmt::tests::a_chosen_pattern_keeps_the_month_name` (rf-win). Chưa tìm nguyên nhân.
- Bản debug tràn stack khi mở thư mục (bật hay tắt Commander mode đều bị). Dùng `--profile fast` hoặc `--release`.

## Cập nhật ngày 2026-12-17 (F5/F6 chạy ngay), commit `d08013775`

- Bỏ hai hộp Yes/No "Copy to other pane" và "Move to other pane". Câu hỏi khi trùng tên (Replace / Skip / Keep both / Choose) giữ nguyên.
- Hộp cũ còn chặn việc giữ phím F5 tạo nhiều bản copy. Nay cùng một yêu cầu lặp lại trong vòng 1 giây chỉ tính một lần (`LastTransfer` trong `commander_workspace.rs`).
- Kiểm thử: 1 test mới (`a_held_f5_is_one_copy`) đạt; cả bộ rf-app trượt 2 test cũ, xem trên. Chạy bản release với file mẫu bằng phím giả lập: F5 copy ngay, F6 chuyển ngay, F5 lên tên đã có thì hiện thanh hỏi và chưa ghi đè. Chưa thử giữ phím F5 và chưa thử bằng bàn phím thật.

## Cập nhật ngày 2026-12-17 (Ctrl+N mở tab mới), commit `915717155`

- Ctrl+N giống Ctrl+T, theo cài đặt tab mới. "New window" trong menu vẫn mở cửa sổ. Bật/tắt chế độ thì nạp lại phím ngay (`actions::rebind`).
- Kiểm thử: gửi phím giả lập vào cửa sổ thử. Bật chế độ: 2 lần Ctrl+N ra 2 tab, không có cửa sổ mới. Tắt: ra cửa sổ mới. Lần gửi phím đầu tiên không có phản hồi, chưa rõ lý do. Chưa thử bằng bàn phím thật.

## Cập nhật ngày 2026-12-17 (ẩn thanh đường dẫn của panel), commit `0c4424299`

- Commander mode ẩn thanh đường dẫn nhỏ trên mỗi panel, kể cả khi "Each pane's path in dual pane" đang bật. Hook: `show_paths` trong `workspace.rs`.

## Cập nhật ngày 2026-12-16 (icon và font Windows Explorer), commit `84c968aee`

- Icon tệp, thư mục, ổ đĩa lấy từ shell; icon nút lấy từ Segoe Fluent Icons; font và cỡ chữ theo Windows. Mã: `commander_icons.rs`, `rf-win/src/icon_font.rs`.
- Sau khi bật hoặc tắt chế độ cần mở lại app để mọi icon nút đổi hết.

## Cập nhật ngày 2026-12-16 (merge upstream), commit `d6606c209`

- Merge upstream `a64eda72` vào `cd83f7a5`. Xung đột ở 2 tệp, đều giữ cả hai phía:
  - `folder_view.rs`: khai báo module `commander` và `file_age`; trường `focused` (fork) cạnh `a11y` (upstream) trong `GridCellCtx`. Phím Esc khi Quick Look mở: giữ điều kiện đánh dấu của fork, phát sự kiện mới `CloseDirectLook` của upstream.
  - `workspace.rs`: `route_ipc_shown` nhận cách xử lý lời gọi rỗng của upstream rồi mới tới `focus_open_folder` của fork; `show_sidebar` tính thêm `vtab_w` rồi mới gọi `commander_sidebar_shown`; thanh F3–F8 đặt lại vào bố cục mới.
- Trạng thái trước khi merge: nhánh `backup/before-upstream-2026-12-16`.

## Lấy bản mới từ upstream

1. `git fetch upstream main`, rồi `git rev-list --left-right --count HEAD...upstream/main`. Ngày 2026-12-17 máy này đọc được GitHub (`git ls-remote`), upstream đã đi tiếp tới `20efcfdf`. Nếu lúc khác không vào được GitHub, có thể chép commit sang bằng `git bundle`.
2. Tạo nhánh `backup/...` trước khi merge. Khi xung đột, giữ tùy chỉnh Commander cùng với hành vi mới của upstream.

## Build và cài

1. Commit trước, để About không hiện dấu `+`. Rồi build đủ 5 tệp:
   `cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher` (khoảng 20 phút).
2. Kiểm tra không có việc copy/move đang chạy: `%APPDATA%\rustyfiles\jobs` không có tệp `.jrn`. Nếu có thì không đóng app. Ngày 2026-12-16 app bị ép tắt mà không kiểm tra, làm đứt một lượt copy.
3. Sao lưu `%LOCALAPPDATA%\rustyfiles\current` sang `backup-custom-<ngày-giờ>` cạnh đó và so hash.
4. Đóng app (thường không tự thoát, phải ép tắt), chờ hết khóa tệp, rồi chép từ `target\release`: `rustyfiles.exe`, `directlook.exe`, `rustyfiles-shellguard.exe`, `rustyfiles-elevated.exe`, `rustyfiles_dialog.dll`. So hash rồi mở lại.
5. `<version>` trong `current\sq.version` phải khớp `version` trong `Cargo.toml` (nay là `1.3.0-beta.1`). Giữ "Download updates automatically" ở Off: bộ cập nhật so số này, và bản beta tự nhận cả bản beta khác, nên bản custom có thể bị ghi đè.
6. Xem About có đúng commit. Muốn quay lại: đóng app, chép các tệp trong thư mục sao lưu về `current`.

## Lưu ý

- Thử nghiệm bằng bản riêng: `RUSTYFILES_CONFIG_DIR` trỏ vào thư mục trống và `RUSTYFILES_MULTI_INSTANCE=1`. Không dùng cài đặt thật.
- Không chạy `cargo fmt`. Không đưa HANDOFF.md và CLAUDE.md vào PR lên upstream.
- Cấm ghi vào `F:\GMPIT Workspace\vtpms2010\VTPMsLIMS_DHNP` và mọi thư mục con.
