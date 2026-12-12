//! Compiles the eBPF crate for `bpfel-unknown-none` and drops the object in OUT_DIR.
use std::{env, path::PathBuf, process::Command};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ebpf_dir = manifest.parent().unwrap().join("ebpf-hello-ebpf");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target_dir = out_dir.join("ebpf-target");

    let status = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .current_dir(&ebpf_dir)
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env("CARGO_TARGET_DIR", &target_dir)
        .args([
            "build",
            "--release",
            "--target",
            "bpfel-unknown-none",
            "-Z",
            "build-std=core",
        ])
        .status()
        .expect("failed to spawn cargo for the eBPF crate");
    assert!(status.success(), "building the eBPF crate failed");

    std::fs::copy(
        target_dir.join("bpfel-unknown-none/release/ebpf-hello"),
        out_dir.join("ebpf-hello.bpf"),
    )
    .expect("copy eBPF object");

    println!("cargo:rerun-if-changed=../ebpf-hello-ebpf/src");
    println!("cargo:rerun-if-changed=../ebpf-hello-ebpf/Cargo.toml");
}
