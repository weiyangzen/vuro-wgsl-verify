use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let c_src = manifest_dir.join("src/vuro_ffi.c");
    let obj = out_dir.join("vuro_verifier.o");
    let lib = out_dir.join("libvuro_verifier.a");

    println!("cargo:rerun-if-changed=src/vuro_ffi.c");
    println!("cargo:rerun-if-changed=../vuro/generated/verifier_kernels.c");

    let st = Command::new("cc")
        .args(["-std=c11", "-O3", "-Wall", "-Wextra", "-c"])
        .arg(&c_src)
        .arg("-o")
        .arg(&obj)
        .status()
        .expect("cc failed");
    assert!(st.success(), "cc failed compiling Vuro v1.5 verifier_kernels");

    let st = Command::new("ar")
        .args(["rcs"])
        .arg(&lib)
        .arg(&obj)
        .status()
        .expect("ar failed");
    assert!(st.success(), "ar failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=vuro_verifier");
}
