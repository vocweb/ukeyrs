//! ビルド時にバージョン・ビルドハッシュ・ターゲットアーキテクチャを埋め込みます。
//! Nhúng phiên bản, mã băm bản dựng và kiến trúc đích khi build.

use std::process::Command;

#[cfg(windows)]
#[path = "../ukeyrs-platform/native/icon.rs"]
mod icon;

fn git_short_hash() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let hash = String::from_utf8(output.stdout).ok()?;
    let hash = hash.trim();
    if hash.is_empty() {
        None
    } else {
        Some(hash.to_string())
    }
}

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=native/tray.cpp");
        println!("cargo:rerun-if-changed=../ukeyrs-platform/native/profile.h");
        println!("cargo:rerun-if-changed=../ukeyrs-platform/native/input_channel.h");
        println!("cargo:rerun-if-changed=../ukeyrs-platform/native/icon.rs");
        let mut build = cc::Build::new();
        build
            .cpp(true)
            .std("c++17")
            .flag("/utf-8")
            .flag("/EHsc")
            .define("UNICODE", None)
            .define("_UNICODE", None)
            .include("../ukeyrs-platform/native")
            .file("native/tray.cpp")
            .compile("ukeyrs_tray");
        println!(
            "cargo:rustc-link-arg-bin=ukeyrs={}",
            icon::compile(&build).display()
        );
        for lib in ["shell32", "user32", "gdi32", "ole32", "oleaut32", "uuid"] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    println!("cargo:rerun-if-env-changed=UKEYRS_BUILD_HASH");
    println!("cargo:rerun-if-changed=../../../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../../../.git/refs/heads");
    let build_hash = std::env::var("UKEYRS_BUILD_HASH")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("GITHUB_SHA")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|sha| sha.chars().take(12).collect::<String>())
        })
        .or_else(git_short_hash)
        .unwrap_or_else(|| "unknown".to_string());
    let target = std::env::var("TARGET").unwrap_or_default();
    let arch = match target.as_str() {
        "aarch64-apple-darwin" => "Apple Silicon (arm64)",
        "x86_64-apple-darwin" => "Intel (x86_64)",
        value if value.starts_with("aarch64") => "aarch64",
        value if value.starts_with("x86_64") => "x86_64",
        value if value.starts_with("arm") => "arm",
        value if value.starts_with("i686") || value.starts_with("i586") => "x86",
        other if !other.is_empty() => other,
        _ => std::env::consts::ARCH,
    };
    println!("cargo:rustc-env=UKEYRS_BUILD_HASH={build_hash}");
    println!("cargo:rustc-env=UKEYRS_TARGET_ARCH={arch}");
}
