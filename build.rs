use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    if let Some(rc) = env::var_os("RC_EXE") {
        let p = PathBuf::from(rc);
        if p.is_file() {
            return Some(p);
        }
    }

    let kits = [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ];
    for kits_dir in kits {
        let Ok(entries) = std::fs::read_dir(kits_dir) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for version in versions.into_iter().rev() {
            for arch in ["x64", "x86", "arm64"] {
                let candidate = version.join(arch).join("rc.exe");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-env-changed=RC_EXE");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("app.res");

    if !Path::new(&manifest_dir.join("assets").join("icon.ico")).is_file() {
        panic!(
            "assets/icon.ico is missing; run: powershell -NoProfile -ExecutionPolicy Bypass -File tools\\make-icon.ps1"
        );
    }

    let rc = find_rc().expect(
        "rc.exe (Windows SDK Resource Compiler) was not found. Install the Windows SDK or set RC_EXE.",
    );

    let status = Command::new(&rc)
        .current_dir(manifest_dir.join("assets"))
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg("app.rc")
        .status()
        .expect("failed to launch rc.exe");
    assert!(status.success(), "rc.exe failed to compile assets/app.rc");

    println!("cargo:rustc-link-arg={}", res_path.display());
}
