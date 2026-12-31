use std::{env, fs, path::PathBuf, process::Command};

pub fn compile(build: &cc::Build) -> PathBuf {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut ico = vec![0, 0, 1, 0, 5, 0];
    let mut data = Vec::new();
    for size in [16, 32, 64, 128, 256] {
        let path = format!("../ukeyrs-ui/assets/brand/app-icon-{size}.png");
        println!("cargo:rerun-if-changed={path}");
        let bytes = fs::read(path).unwrap();
        ico.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((bytes.len() as u32).to_le_bytes());
        ico.extend((86 + data.len() as u32).to_le_bytes());
        data.extend(bytes);
    }
    ico.extend(data);
    fs::write(out.join("tip.ico"), ico).unwrap();
    fs::write(out.join("tip.rc"), "1 ICON \"tip.ico\"\r\n").unwrap();
    let compiler = build.get_compiler();
    let mut rc = Command::new("rc.exe");
    rc.envs(compiler.get_envs());
    assert!(
        rc.current_dir(&out)
            .args(["/nologo", "/fo", "tip.res", "tip.rc"])
            .status()
            .expect("Windows SDK rc.exe")
            .success()
    );
    out.join("tip.res")
}
