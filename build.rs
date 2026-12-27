use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/launara.rc");
    println!("cargo:rerun-if-changed=assets/brand/launara-logo/exports/icons/favicon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj = out_dir.join("launara_icon.o");
    let status = Command::new("windres")
        .args(["assets/launara.rc", "-O", "coff", "-o"])
        .arg(&obj)
        .status();

    if let Ok(s) = status {
        if s.success() {
            println!("cargo:rustc-link-arg={}", obj.display());
        }
    }
}
