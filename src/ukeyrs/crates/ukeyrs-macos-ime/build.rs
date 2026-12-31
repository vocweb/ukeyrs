//! Objective-C シムのコンパイル検証を行います。
//! Kiểm tra biên dịch shim Objective-C.

fn main() {
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-changed=native/UKeyRsInputController.h");
    println!("cargo:rerun-if-changed=native/UKeyRsInputController.m");
    println!("cargo:rerun-if-changed=native/UKeyRsServer.m");
    println!("cargo:rerun-if-changed=native/ukeyrs_bridge.h");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }

    // コンパイル済みオブジェクトだけを生成し、テストバイナリの main と衝突するリンクは行いません。
    // Chỉ tạo đối tượng trung gian, không liên kết để tránh trùng main với kiểm thử.
    let _ = cc::Build::new()
        .file("native/UKeyRsInputController.m")
        .file("native/UKeyRsServer.m")
        .include("native")
        .flag("-fobjc-arc")
        .flag("-Wall")
        .flag_if_supported("-Wno-unused-parameter")
        .warnings(true)
        .try_compile_intermediates()
        .expect("compile UKeyRs Objective-C shim");
}
