//! Windows SDK だけでネイティブ DLL とアイコンを構築します。
//! Dùng Windows SDK để tạo DLL native và biểu tượng mà không thêm phụ thuộc.

use std::env;

#[path = "../ukeyrs-platform/native/icon.rs"]
mod icon;

fn main() {
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-changed=../ukeyrs-platform/native/icon.rs");
    println!("cargo:rerun-if-changed=../ukeyrs-platform/native/profile.h");
    println!("cargo:rerun-if-changed=../ukeyrs-platform/native/input_channel.h");
    println!("cargo:rerun-if-changed=../unikey-ffi/include/unikey.h");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    assert_eq!(env::var("CARGO_CFG_TARGET_ENV").unwrap(), "msvc");
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        .flag("/EHsc")
        .flag("/utf-8")
        .define("NOMINMAX", None)
        .define("WIN32_LEAN_AND_MEAN", None)
        .define("UNICODE", None)
        .define("_UNICODE", None)
        .include("../unikey-ffi/include")
        .files([
            "native/module.cpp",
            "native/registration.cpp",
            "native/service.cpp",
        ])
        .compile("ukeyrs_tip");
    for lib in [
        "ole32", "oleaut32", "advapi32", "user32", "imm32", "uuid", "shell32", "gdi32", "comctl32",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
    println!(
        "cargo:rustc-link-arg-cdylib={}",
        icon::compile(&build).display()
    );
}
