use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/launara.rc");
    println!("cargo:rerun-if-changed=assets/launara.manifest");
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

    // Tanam target/release/launara.exe ke OUT_DIR agar launara-setup.exe
    // menjadi installer tunggal (single-file). Bila belum ada saat cargo test,
    // buat file kosong supaya kompilasi tetap mulus.
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // Cari direktori `<target>/<profile>` (di atas folder `build/`) agar kompatibel
    // dengan layout Cargo lama (`build/pkg-hash/out`) maupun baru (`build/pkg/hash/out`)
    // serta mendukung `--target-dir` terisolasi.
    let active_release_dir = out_dir
        .ancestors()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("target").join("release"));
    let release_exe = active_release_dir.join("launara.exe");
    println!("cargo:rerun-if-changed={}", release_exe.display());
    let embedded = out_dir.join("embedded_launara.exe");
    if release_exe.exists() {
        let _ = std::fs::copy(&release_exe, &embedded);
    } else {
        let _ = std::fs::write(&embedded, b"");
    }

    // Tanam juga WebView2Loader.dll agar launara-setup.exe 100% mandiri di PC baru.
    let release_dll = {
        let p = active_release_dir.join("WebView2Loader.dll");
        if p.exists() {
            p
        } else {
            manifest_dir
                .join("target")
                .join("release")
                .join("WebView2Loader.dll")
        }
    };
    println!("cargo:rerun-if-changed={}", release_dll.display());
    let embedded_dll = out_dir.join("embedded_webview2loader.dll");
    if release_dll.exists() {
        let _ = std::fs::copy(&release_dll, &embedded_dll);
    } else {
        let _ = std::fs::write(&embedded_dll, b"");
    }
}
