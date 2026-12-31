//! C ABI ハーネスをビルドし、テスト実行ファイルだけへリンクします。
//! Biên dịch bộ kiểm thử C ABI và chỉ liên kết vào tệp chạy kiểm thử.

fn main() {
    println!("cargo:rerun-if-changed=include/unikey.h");
    println!("cargo:rerun-if-changed=tests/c_abi.c");
    // ライブラリ成果物へハーネスのシンボルを漏らさないため、中間オブジェクトだけを作りテストリンク引数として渡します。
    // Chỉ tạo đối tượng trung gian rồi truyền làm đối số liên kết kiểm thử để không lộ ký hiệu harness vào thư viện phát hành.
    let objects = cc::Build::new()
        .file("tests/c_abi.c")
        .include("include")
        .flag_if_supported("-std=c11")
        .warnings(true)
        .try_compile_intermediates()
        .expect("compile C ABI harness object");
    for object in objects {
        println!("cargo:rustc-link-arg-tests={}", object.display());
    }
}
