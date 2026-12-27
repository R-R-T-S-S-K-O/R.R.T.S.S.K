//! Build script for R.R.T.S.S.K. handling target-specific assembly and linker scripts.

use std::env;
use std::path::PathBuf;
use std::process::Command;

const RP2350_RISCV32_START_FILE: &str = "src/soc/rp2350/rp2350_riscv32.S";
const RP2350_LINKER_SCRIPT: &str = "targets/rp2350/rp2350-riscv32imac.ld";

fn find_rv32_compiler() -> Option<String> {
    for var in [
        "CC_riscv32imac_rp2350_hazard3",
        "CC_riscv32-unknown-none-elf",
        "CC",
    ] {
        if let Ok(val) = env::var(var) {
            if !val.is_empty() {
                return Some(val);
            }
        }
    }

    for candidate in [
        "riscv32-unknown-none-elf-gcc",
        "riscv32-unknown-elf-gcc",
        "riscv64-elf-gcc",
        "clang",
    ] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return Some(candidate.to_string());
        }
    }

    None
}

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap_or_default();

    println!("cargo::rerun-if-changed=build.rs");

    match target.as_str() {
        "riscv32imac-rp2350-hazard3" => {
            if env::var_os("CARGO_FEATURE_RP2350").is_none() {
                panic!("Build Error!: target `{target}` requires `--features rp2350`.");
            }

            let rp2350_hal_linker = PathBuf::from(
                env::var_os("DEP_RP2350_HAL_LINKER_DIR").expect(
                    "Build Error!: missing DEP_RP2350_HAL_LINKER_DIR (check `links = \"rp2350-hal\"` in rp2350-hal/rust/Cargo.toml)",
                ),
            );
            let linker_script = manifest_dir.join(RP2350_LINKER_SCRIPT);
            let start_file = manifest_dir.join(RP2350_RISCV32_START_FILE);
            let memory_x = rp2350_hal_linker.join("memory.x");

            let compiler = find_rv32_compiler().expect(
                "Build Error!: no RISC-V compiler found (set CC or install riscv32-unknown-none-elf-gcc / clang)",
            );

            let mut asm = cc::Build::new();
            asm.file(&start_file)
                .compiler(&compiler)
                .target("riscv32-unknown-none-elf")
                .flag("-march=rv32imac_zicsr_zifencei")
                .flag("-mabi=ilp32")
                .flag_if_supported("-mno-relax")
                .cargo_metadata(false);

            if compiler.contains("clang") {
                asm.flag("--target=riscv32-unknown-none-elf");
            }

            asm.compile("rp2350_start");

            println!("cargo::rustc-link-search=native={}", out_dir.display());
            println!("cargo::rustc-link-lib=static:+whole-archive=rp2350_start");
            println!("cargo::rustc-link-search={}", rp2350_hal_linker.display());

            println!("cargo::rustc-link-arg-bins=-T{}", linker_script.display());
            println!("cargo::rustc-link-arg-bins=--undefined=_picobin_block");

            println!("cargo::rerun-if-changed={}", start_file.display());
            println!("cargo::rerun-if-changed={}", linker_script.display());
            println!("cargo::rerun-if-changed={}", memory_x.display());
            println!("cargo::rerun-if-env-changed=CC");
            println!("cargo::rerun-if-env-changed=CC_riscv32imac_rp2350_hazard3");
        }

        _ => panic!("Build Error!: unrecognized target {:?}", target),
    }
}
