//! Build script for R.R.T.S.S.K. handling target-specific assembly and linker scripts.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target = env::var("TARGET").unwrap_or_default();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rerun-if-changed=build.rs");

    match target.as_str() {
        "riscv32imac-rp2350-hazard3" => {
            let hal_linker_dir = PathBuf::from(
                env::var("DEP_RP2350_HAL_LINKER_DIR")
                    .expect("Missing DEP_RP2350_HAL_LINKER_DIR from rp2350-hal"),
            );
            let memory_x = hal_linker_dir.join("memory.x");

            fs::copy(&memory_x, out_dir.join("memory.x"))
                .expect("Failed to copy memory.x from rp2350-hal");

            let obj_path = out_dir.join("start.o");
            let status = Command::new("clang")
                .args([
                    "--target=riscv32-unknown-none-elf",
                    "-march=rv32imac_zicsr_zifencei_zba_zbb_zbs_zbkb",
                    "-mabi=ilp32",
                    "-I",
                    manifest_dir.join("src").to_str().unwrap(),
                    "-c",
                    manifest_dir.join("src/start.S").to_str().unwrap(),
                    "-o",
                    obj_path.to_str().unwrap(),
                ])
                .status()
                .expect("Failed to invoke assembler (clang)");

            assert!(status.success(), "Assembly of src/start.S failed");

            println!("cargo:rustc-link-arg={}", obj_path.display());

            let ld = manifest_dir.join("src/linker.ld");
            println!("cargo:rustc-link-arg=-T{}", ld.display());
            println!("cargo:rustc-link-arg=--nmagic");

            println!("cargo:rerun-if-changed={}", memory_x.display());
            println!("cargo:rerun-if-changed=src/linker.ld");
            println!("cargo:rerun-if-changed=src/start.S");
        }
        "riscv32gc-unknown-none-elf" => {
            let ld = manifest_dir.join("src/linker_gc.ld");
            println!("cargo:rustc-link-arg=-T{}", ld.display());
            println!("cargo:rerun-if-changed=src/linker_gc.ld");
        }
        _ => {}
    }
}
