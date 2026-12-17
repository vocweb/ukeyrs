# UKeyRs visual parity gate

Harness nội bộ so sánh ảnh chụp thật của component gallery GPUI với các crop
oracle Claude Design đã ghim. Golden thiết kế nằm trong `docs/design/` (bị
`.gitignore`); gate này chỉ chạy trên máy nội bộ có oracle, clone công khai và
CI công khai không chạy phần ảnh.

## Công cụ

- `capture_gpui.py`: chạy `component_gallery` với feature `driver`, đặt
  `GPUI_KIT_DRIVER=stdin`, `GPUI_KIT_DRIVER_SIZE`, `UKEYRS_GALLERY_SECTION`;
  gửi `wait`, `frame`, `screenshot`, các lệnh `find` structural rồi `quit`.
- `compare.py`: crop golden theo manifest, tính pixel lệch, RMSE, bounding box,
  cụm lệch lớn nhất, áp dụng mask antialias font có tài liệu, kiểm tra màu token
  tại điểm phẳng và kiểm tra structural probe từ capture JSON.
- `baselines.json`: ánh xạ tên section, logical size, scale, file/crop oracle,
  probe `find` và điểm kiểm tra màu.
- `capture_gpui.py` chỉ nhận tên baseline/section/probe khớp regex một dòng,
  từ chối control character trong đường dẫn screenshot, quote đường dẫn theo
  cú pháp driver và resolve `--binary` tương đối theo thư mục gọi lệnh.

## Chạy

```bash
cd src/ukeyrs

# Chạy gallery tương tác thủ công (chỉ có tác dụng khi build debug + feature driver)
cargo run -p ukeyrs-ui --example component_gallery --features driver

# Chụp toàn bộ baseline (cần oracle nội bộ trong docs/design/oracle/golden)
python3 tools/visual-diff/capture_gpui.py --out target/visual/gallery

# So sánh và tạo report JSON + ảnh diff trong target/visual/diff
python3 tools/visual-diff/compare.py \
  --actual target/visual/gallery \
  --report target/visual/report.json
```

Có thể truyền `--only <name>` cho một hoặc nhiều baseline; `--binary` trỏ tới
binary đã build để bỏ thời gian `cargo run`. `compare.py --golden <dir>` cho
phép so với ảnh golden đã crop sẵn `<name>.png` thay vì tự crop từ oracle.

Driver của GPUI Kit chỉ khởi động ở build có `debug_assertions` và feature
`driver`; release bỏ qua yêu cầu driver. `screenshot` cần renderer offscreen
(Metal trên macOS, WGPU trên Linux). Windows không có offscreen renderer nên
không có baseline ảnh Windows trong phiên hiện tại.

## Baseline

| Baseline | Oracle | Crop vật lý (`x,y,w,h`) | Ghi chú |
|---|---|---|---|
| `colors` | `Foundations/default.png` | `128,448,2624,264` | 7 swatch token hàng đầu |
| `typography` | `Foundations/default.png` | `128,1316,1280,688` | cột chữ + mẫu cỡ chữ |
| `buttons` | `Foundations/default.png` | `128,2146,856,184` | card Button (primary/secondary/ghost/danger) |
| `switches` | `Foundations/default.png` | `1898,2146,856,184` | card Switch bật/tắt |
| `inputs` | `Foundations/default.png` | `128,2578,856,184` | card Input với icon tìm kiếm |
| `settings_rows` | `SettingsGeneral/default.png` | `560,200,1120,296` | nhóm Giao diện 2 dòng |
| `dialog` | `Dialogs/default.png` | `2088,96,744,600` | Dialog sửa gõ tắt (trạng thái lỗi, Lưu disabled) |
| `stepper` | `Onboarding/step_1.png` | `110,294,364,300` | 4 bước dọc, vòng tròn viền mảnh |

Các crop được chọn tại logical size chẵn để ảnh chụp `@2x` khớp kích thước
vật lý (driver làm tròn logical size lên pixel chẵn). Baseline font theo OS:
macOS dùng SF Pro hệ thống; Windows/Linux phải dùng golden Inter đã sinh trên
đúng OS đó, không trộn SF Pro macOS với Inter. Manifest oracle hiện có của M0
chỉ gồm baseline macOS.

## Ngưỡng và mask antialias

Mặc định trong `baselines.json`:

| Tham số | Giá trị | Ý nghĩa |
|---|---|---|
| `channel_tolerance` | `48` | Pixel chỉ được coi là lệch mạnh khi max channel delta > 48 |
| `edge_threshold` | `12` | Gradient max-channel tối thiểu để coi là cạnh |
| `max_changed_ratio` | `4.5%` | Tỷ lệ pixel lệch mạnh toàn ảnh tối đa |
| `max_rmse` | `0.11` | RMSE chuẩn hóa 0..1 của toàn ảnh |
| `max_masked_changed_ratio` | `4.5%` | Tỷ lệ pixel lệch nằm trong mask cạnh |
| `max_unmasked_changed_ratio` | `0.4%` | Tỷ lệ pixel lệch mạnh ngoài mask |
| `color_sample_tolerance` | `6` | Lệch màu tối đa tại các điểm màu token phẳng |

Mask antialias: pixel chỉ bị mask khi `max|diff| > channel_tolerance` **và**
ảnh golden hoặc ảnh actual có gradient cục bộ >= `edge_threshold`. Nói cách
khác, mask chỉ bỏ qua rasterization cạnh glyph/cạnh mảnh; mảng màu phẳng,
layout, nền control và nội dung lệch vẫn vào `unmasked_*` và `color_samples`.
Không có vùng mask hình chữ nhật nào che text: mask hoàn toàn dựa trên gradient
từng pixel. Nếu mask/xóa antialias vẫn để lộ pixel phẳng ngoài ngưỡng thì gate
fail. `color_samples` kiểm tra trực tiếp các màu token phẳng (nền nút, switch,
input, card, dialog, nút disabled) nên thay đổi token màu không thể lọt qua
mask.

Probe `find` theo id của từng section là điều kiện bắt buộc (`structural_ok`);
capture script dừng ngay nếu một probe không tìm thấy phần tử.

## Kết quả tham chiếu (macOS, pinned toolchain 1.100.1, 2026-12-17)

| Baseline | Full changed | Unmasked changed | Masked changed | Full RMSE | Kết quả |
|---|---:|---:|---:|---:|---|
| `colors` | 1.43% | 0.000% | 1.43% | 0.0468 | PASS |
| `typography` | 1.19% | 0.001% | 1.19% | 0.0433 | PASS |
| `buttons` | 1.29% | 0.000% | 1.29% | 0.0426 | PASS |
| `switches` | 0.74% | 0.000% | 0.74% | 0.0361 | PASS |
| `inputs` | 1.84% | 0.013% | 1.82% | 0.0509 | PASS |
| `settings_rows` | 3.31% | 0.068% | 3.24% | 0.0909 | PASS |
| `dialog` | 2.74% | 0.056% | 2.68% | 0.0747 | PASS |
| `stepper` | 2.46% | 0.000% | 2.46% | 0.0610 | PASS |

Sai lệch còn lại được giải thích: CoreText/GPUI và Chromium dùng hinting/antialias
glyph khác nhau trên cùng họ SF Pro hệ thống; `inputs` còn lệch màu placeholder
do GPUI Kit lấy `muted_foreground` cho placeholder thay vì màu placeholder mặc
định của Chromium (không đổi token muted vì token đó dùng cho chữ phụ khác).
Không có lệch layout, kích thước control hay màu token phẳng nào vượt ngưỡng.

## Kiểm chứng ngưỡng không nhiễu

Đổi tạm `tokens::PRIMARY` từ `0x0B6BD8FF` sang `0xB03030FF`, build lại và chỉ
chụp/so `buttons`:

```text
FAIL buttons full=6.05% unmasked=4.036% masked=2.01% rmse=0.1273 COLOR_SAMPLE_FAIL
compare_exit=1
```

Đã revert token và chụp lại toàn bộ; report cuối đạt 8/8. Gate không phụ thuộc
ngưỡng nới để che lỗi màu.

## Cổng so khớp nền ứng dụng (base gate)

Áp dụng cho các màn hình thật của app sau plan `261215-1159-03` và
`261215-1159-04` (Main, Onboarding, 5 trang Cài đặt, Dialogs):

- `screens.json`: danh sách state cần chụp (vi/en, active/inactive, 4 bước
  onboarding, 3 hộp thoại) cùng env fixture và lệnh driver (`click`, `key`,
  `wait`, `move`).
- `capture_gpui.py --screen <name>` chạy binary `ukeyrs` với feature `driver`
  và fixture `UKEYRS_CAPTURE_SCREEN`/`UKEYRS_CAPTURE_STATE`; ảnh chụp offscreen
  `@2x` ghi cùng JSON probe (`find id:...`).
- `baselines_base.json`: ánh xạ từng màn hình tới crop golden, mask OS/M4/
  metadata động và probe crop cho Dialogs (cắt panel thật từ cửa sổ 820x700).
- `run_base_gate.py --out target/visual/base-report.json` chụp toàn bộ
  `screens.json`, gọi `compare.py`, ghi báo cáo JSON + Markdown. Kết quả
  tham chiếu trên macOS (2026-12-17): **27/27 màn hình ĐẠT**; unmasked thấp
  nhất 0% (Main/Onboarding) đến cao nhất 0.155% (dialog record tiếng Anh),
  mọi mask được liệt kê trong báo cáo và `baselines_base.json`.

Mask trong base gate chỉ dành cho:
1. Vùng OS/driver: đèn giao thông native không được driver offscreen vẽ, bo
   góc cửa sổ 12 px, antialias font Playwright vs GPUI.
2. Phần M4 chưa triển khai theo plan: nút Chuyển mã footer Main, mục sidebar
   Bảng mã/Gõ tắt (mask sidebar che cả nhóm Hệ thống bị dời lên do bỏ hai mục
   này; vị trí nav Hệ thống vì vậy không nằm trong so ảnh, hành vi của chúng
   được kiểm bằng test tương tác), hai kiểu mở rộng Simple Telex/VIQR
   (disabled), nhóm Chính tả/Tự khôi phục, dialog sửa gõ tắt trùng.
3. Giá trị động trang Giới thiệu: version/build và giấy phép MIT thật thay
   placeholder `[PHIÊN BẢN]`/`[GIẤY PHÉP]`.

Không có mask nào che control đã triển khai ngoài các vùng nêu trên; riêng
mask sidebar ở mục 2 che kèm phần nhóm Hệ thống bị dời lên (không xác nhận vị
trí pixel của hai mục Quyền riêng tư/Giới thiệu trong ảnh, chỉ xác nhận bằng
test tương tác và nội dung trang).

## Giới hạn

- Golden thiết kế không được commit (bị ignore); harness chỉ chạy nội bộ hoặc
  trên CI tự host có checkout `docs/design/oracle/` và GPU/Metal hoặc WGPU.
- Chưa có golden Inter trên Windows/Linux trong repo này; không dùng crop SF
  Pro macOS để chấm các OS đó.
- Dialog trong app dùng `AlertDialog` của GPUI Kit với content/footer tùy biến
  để khớp artboard Dialogs; capture so panel thật qua probe id, không so toàn
  cửa sổ có backdrop.
- `UiStepper` tự vẽ vòng tròn viền mảnh thay cho trigger GPUI Kit mặc định
  (GPUI Kit tô nền đặc) để khớp Foundations/Onboarding; đây là custom element
  có lý do, không phải wrapper thuần.
- `UiSelect` dùng icon `chevrons-up-down` của bộ icon UKeyRs để khớp design.
- `UKEYRS_CAPTURE_*` và `parity`/`screens` chỉ hoạt động khi build feature
  `driver` (debug), không có trong bản release.
