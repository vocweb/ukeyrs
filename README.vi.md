# <img src="src/ukeyrs/crates/ukeyrs-ui/assets/brand/app-icon-128.png" width="48" alt=""> UKeyRs

[![CI](https://github.com/vocweb/ukeyrs/actions/workflows/ci.yml/badge.svg)](https://github.com/vocweb/ukeyrs/actions/workflows/ci.yml)
[![Version](https://img.shields.io/badge/version-0.1.0-blue)](src/ukeyrs/Cargo.toml)
[![MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![GitHub stars](https://img.shields.io/github/stars/vocweb/ukeyrs)](https://github.com/vocweb/ukeyrs/stargazers)

[English](README.md) · Tiếng Việt

UKeyRs giúp bạn gõ tiếng Việt bằng Telex hoặc VNI trên macOS và Windows. Khi viết xen kẽ tiếng Việt và tiếng Anh, bạn có thể bật tắt chế độ gõ dấu mà không cần đổi bàn phím. Trên máy Mac, bạn vẫn có thể giữ bộ gõ tiếng Nhật và chuyển qua lại với UKeyRs.

| Chế độ | Phím bạn gõ | Kết quả |
| --- | --- | --- |
| V · Telex | `tieengs Vieejt` | tiếng Việt |
| V · VNI | `tie61ng Vie65t` | tiếng Việt |
| E | `tieengs Vieejt` | tieengs Vieejt |

## Tính năng

- Gõ dấu ở cuối âm tiết. Với Telex, gõ `vuawf` được `vừa`, gõ `chuaw` được `chưa`.
- Đổi kiểu gõ hoặc đặt lại phím tắt V/E trong bảng điều khiển. Giao diện có tiếng Việt và tiếng Anh.
- Gõ ngoại tuyến. UKeyRs chỉ giữ phần chữ đang soạn trong bộ nhớ, không ghi nhật ký phím hay đọc bộ nhớ tạm khi bạn gõ.
- Điều khiển bộ gõ từ menu nguồn nhập trên macOS hoặc khay hệ thống trên Windows. Khi gõ vào ô văn bản thông thường trên macOS, bạn không cần cấp quyền Trợ năng hay Giám sát đầu vào.

## Cài bản dùng thử từ mã nguồn

Bản macOS đang trong giai đoạn dùng thử. Bản Windows đã qua kiểm thử beta nội bộ trên Windows 10 x64. Cả hai đều chưa phải bản phát hành công khai có chữ ký số. Mỗi lần đẩy lên nhánh `master`, quy trình phát hành sẽ tạo bản xem trước chưa ký, ghi rõ trạng thái, tại [GitHub prereleases](https://github.com/vocweb/ukeyrs/releases) để thử nghiệm; đó không phải bản phát hành chính thức. Trên Linux, bạn có thể biên dịch các thành phần dùng chung nhưng chưa có bộ gõ để cài vào hệ thống.

Cài Git và [rustup](https://rustup.rs/). Dự án dùng Rust 1.100.1. Sau khi tải mã nguồn, hãy chạy các lệnh tiếp theo trong thư mục `src/ukeyrs`:

```sh
git clone https://github.com/vocweb/ukeyrs.git
cd ukeyrs/src/ukeyrs
```

### macOS 15 trở lên

Cài Xcode Command Line Tools bằng `xcode-select --install` và kiểm tra máy đã có `python3`. Chạy lệnh sau để biên dịch và cài cho tài khoản hiện tại:

```bash
bash tools/package/macos/build_trial_app.sh
```

Lệnh này cài `~/Library/Input Methods/UKeyRs.app` và một LaunchAgent cho tài khoản của bạn. Vào **Cài đặt hệ thống > Bàn phím > Nguồn đầu vào**, thêm UKeyRs rồi chọn bộ gõ từ menu nguồn nhập.

Nếu chỉ muốn tạo gói mà chưa cài, thêm `--no-install`. Dùng `--output-dir` để chọn thư mục riêng cho bản dựng. Mặc định, tập lệnh ký cục bộ. Nếu có chứng chỉ ký mã, bạn có thể đặt biến `UKEYRS_SIGN_IDENTITY` hoặc dùng `--sign-identity`. Xem [hướng dẫn cho macOS](src/ukeyrs/crates/ukeyrs-macos-ime/README.md).

### Windows 10 hoặc 11 x64 có WOW64

Dùng PowerShell 64 bit, Rust MSVC và Visual Studio 2022 với **Desktop development with C++** cùng Windows SDK. Thêm CMake và Inno Setup từ 6.3 trở lên (`ISCC.exe`) vào `PATH`. Máy chạy thử cần cả hai bản x64 và x86 của [Visual C++ v14 Redistributable](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist).

```powershell
rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc
powershell -NoProfile -File .\tools\package\windows\build_installer.ps1 -UnsignedPreview
```

Tìm tệp `*-UNSIGNED-PREVIEW.exe` trong `target/windows-installer/`. Chỉ chạy bản chưa ký dựng cục bộ trong môi trường thử nghiệm cách ly. Không phát tán bản chưa ký dựng cục bộ hoặc tắt các cơ chế bảo vệ của Windows. Quy trình phát hành tự tạo bản xem trước chưa ký, ghi rõ trạng thái, tại GitHub prereleases chỉ để thử nghiệm. Mở UKeyRs từ menu Start, thêm bàn phím UKeyRs trong tùy chọn ngôn ngữ tiếng Việt nếu chưa có, rồi nhấn **Win+Space** để chọn. Xem cách kiểm tra và gỡ cài đặt trong [hướng dẫn cho Windows](src/ukeyrs/tools/package/windows/README.md).

## Gõ thử trong trình soạn thảo

1. Mở TextEdit hoặc Notepad. Chọn UKeyRs, đặt kiểu gõ Telex và bật chế độ **V**. Gõ `dd aa` rồi nhấn phím cách. Bạn sẽ thấy `đ â`.
2. Nhấn **Control+Option+V** trên macOS hoặc **Ctrl+Alt+V** trên Windows. Ở chế độ **E**, gõ lại chuỗi trên sẽ ra `dd aa`.
3. Chuyển về **V**, chọn VNI rồi gõ `d9 a1` bằng hàng số phía trên các phím chữ. Kết quả là `đ á`.

Hãy gõ từng phím vì UKeyRs không chuyển dấu khi bạn dán văn bản. Khi nhập mật khẩu hoặc thông tin bí mật, hãy chọn bàn phím hệ thống. Chế độ **E** chỉ tắt chuyển dấu, UKeyRs vẫn hoạt động và một số ứng dụng không báo cho bộ gõ biết bạn đang nhập vào ô nhạy cảm.

## Biên dịch và kiểm thử

Lõi Rust xử lý quy tắc gõ. Cầu nối của từng hệ điều hành theo dõi ô đang nhận phím và quản lý từ đang soạn trong ứng dụng. Bảng điều khiển dùng GPUI Kit để bạn thay đổi thiết lập mà không phụ thuộc vào giao diện của từng ứng dụng.

```text
src/ukeyrs/
├── crates/
│   ├── unikey-core/          Quy tắc gõ và kiểm thử hồi quy
│   ├── unikey-ffi/           Giao diện C của lõi Rust
│   ├── unikey-testkit/       Bộ đối chiếu và đo hiệu năng
│   ├── ukeyrs-macos-ime/     InputMethodKit
│   ├── ukeyrs-windows-tsf/   Text Services Framework
│   ├── ukeyrs-platform/      Tiện ích nền tảng dùng chung
│   ├── ukeyrs-config/        Cấu hình và đồng bộ thiết lập
│   └── ukeyrs-ui/            Bảng điều khiển
├── fuzz/                     Kiểm thử với dữ liệu đầu vào biến đổi
└── tools/                    Đóng gói và kiểm tra theo hệ điều hành
```

Để kiểm thử riêng lõi gõ, chạy `cargo test --locked -p unikey-core`. Để kiểm tra toàn bộ dự án, cài [các thư viện theo hệ điều hành](src/ukeyrs/README.md#gpui-kit-100-system-requirements) rồi chạy:

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Câu hỏi thường gặp

**Vì sao menu nguồn nhập trên Mac chưa có UKeyRs?** Chạy `bash tools/package/macos/build_trial_app.sh --skip-build` để đăng ký lại bản đã biên dịch. Nếu vẫn chưa thấy, hãy đăng xuất rồi đăng nhập lại. Để gỡ, chuyển sang bàn phím hệ thống, bỏ UKeyRs khỏi danh sách nguồn nhập rồi chạy `bash tools/package/macos/build_trial_app.sh --uninstall`.

**Vì sao đôi khi gõ `dd` trên Mac lại không ra `đ`?** Nếu gõ ngay sau khi nhấn Control+Space, máy có thể nhận phím đầu trước khi đổi xong nguồn nhập. Hãy chờ biểu tượng nguồn nhập thay đổi. Nếu chỉ cần gõ tiếng Anh, bạn có thể giữ nguyên UKeyRs và nhấn Control+Option+V. Nếu vẫn không gõ được dấu, hãy chọn U.S. hoặc ABC rồi chọn lại UKeyRs.

**Windows báo không thay được tệp DLL khi cài lại thì sao?** Chuyển sang bàn phím khác, thoát bảng điều khiển và đóng các ứng dụng đã dùng UKeyRs. Nếu tệp vẫn đang được sử dụng, hãy khởi động lại Windows rồi thử lại. Đừng xóa DLL bằng tay.

## Lộ trình

Các việc còn lại gồm xử lý những phím đầu sau khi đổi nguồn nhập trên macOS, kiểm tra thêm ứng dụng trên Windows và ký số các gói phát hành. Dự án dự kiến tích hợp Linux qua Fcitx5 hoặc IBus và kiểm thử riêng trên Wayland và X11.

## Đóng góp và trao đổi

Bạn có thể đặt câu hỏi, đề xuất tính năng hoặc báo lỗi qua [GitHub Issues](https://github.com/vocweb/ukeyrs/issues). Khi báo lỗi gõ dấu, hãy ghi hệ điều hành, phiên bản ứng dụng, kiểu gõ, chuỗi phím giả lập, kết quả mong đợi và kết quả thực tế. Với vấn đề bảo mật hoặc quyền riêng tư, hãy [báo riêng](SECURITY.md).

Trước khi thay đổi lớn, hãy mở issue để trao đổi. Làm việc trên nhánh riêng, viết tiêu đề commit bằng tiếng Anh như `fix: handle late Telex tones` và giới hạn mỗi pull request ở một thay đổi. Ghi rõ các lệnh đã chạy và kết quả. Xem [hướng dẫn đóng góp](CONTRIBUTING.md). Khi góp ý, hãy tập trung vào thay đổi và tránh đưa dữ liệu cá nhân vào ví dụ.

## Giấy phép và ghi nhận

[Giấy phép MIT](LICENSE) cho phép bạn sử dụng, sửa đổi và phân phối UKeyRs, kể cả với mục đích thương mại. Hãy giữ thông báo bản quyền và nội dung cấp phép trong các bản sao hoặc phần đáng kể của phần mềm.

Tien Chu và [những người đóng góp](https://github.com/vocweb/ukeyrs/graphs/contributors) phát triển UKeyRs. Dự án dùng [UniKey](https://www.unikey.org/) của tác giả Phạm Kim Long để đối chiếu cách gõ. Lõi Rust được viết độc lập, không sao chép mã nguồn hay bảng dữ liệu của UniKey. Bảng điều khiển dùng GPUI Kit, Inter và Lucide. Xem [NOTICE](NOTICE) để biết tác giả và giấy phép của từng thành phần.
