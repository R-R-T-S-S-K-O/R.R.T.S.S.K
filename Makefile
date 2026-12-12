MIRI_TOOLCHAIN := nightly-2026-12-09
KANI_VERSION   := 0.67.0
HOST_TARGET    := x86_64-unknown-linux-gnu

SOC ?= rp2350

ifeq ($(SOC),rp2350)
	TARGET_SPEC := targets/riscv32imac-rp2350-hazard3.json
	SOC_FEATURE := rp2350
else
	$(error SoC non supportato: '$(SOC)'. Valori validi: rp2350)
endif

export RUSTC_BOOTSTRAP := 1
export CARGO_UNSTABLE_JSON_TARGET_SPEC := true

.PHONY: build test miri lint kani setup

build:
	cargo build --release --target $(TARGET_SPEC) --features $(SOC_FEATURE)

test:
	cargo test --target $(HOST_TARGET) --config 'unstable.build-std=[]'

miri:
	MIRIFLAGS="-Zmiri-strict-provenance -Zmiri-symbolic-alignment-check" \
	cargo +$(MIRI_TOOLCHAIN) miri test --target $(HOST_TARGET) --config 'unstable.build-std=[]'

lint:
	cargo fmt --all -- --check
	cargo clippy --all-targets --target $(TARGET_SPEC) --features $(SOC_FEATURE) -- -D warnings

kani:
	cargo kani --target $(HOST_TARGET)

setup:
	rustup show active-toolchain >/dev/null
	rustup toolchain install $(MIRI_TOOLCHAIN) --profile minimal --component miri rust-src
	sudo dnf install -y qemu-system-riscv clang
	cargo +1.100.1 install --locked cargo-deny cargo-binutils cargo-llvm-cov
	@if ! command -v cargo-kani >/dev/null 2>&1; then \
		cargo +1.100.1 install --locked kani-verifier --version $(KANI_VERSION); \
		cargo +1.100.1 kani setup; \
	fi