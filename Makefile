BIN_NAME       := rrtssk
SOC            ?= rp2350

MIRI_TOOLCHAIN := nightly-2026-12-09
KANI_VERSION   := 0.67.0
HOST_TARGET    := x86_64-unknown-linux-gnu

ifeq ($(SOC),rp2350)
  TARGET_SPEC := targets/rp2350/riscv32imac-rp2350-hazard3.json
  SOC_FEATURE := rp2350
else
  $(error SoC non supportato: '$(SOC)'. Valori validi: rp2350)
endif

TARGET_NAME    := $(basename $(notdir $(TARGET_SPEC)))
FIRMWARE       := target/$(TARGET_NAME)/release/$(BIN_NAME)

QEMU_RV32      := qemu-system-riscv32
GDB_BIN        ?= riscv64-elf-gdb
SERIAL_DEV     ?= /dev/ttyACM0
BAUD_RATE      ?= 115200

export RUSTC_BOOTSTRAP := 1
export CARGO_UNSTABLE_JSON_TARGET_SPEC := true

.PHONY: build test miri lint kani qemu flash openocd gdb serial setup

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

qemu: build
	$(QEMU_RV32) -machine virt -cpu rv32,zba=true,zbb=true,zbs=true,zcb=true -bios none -nographic -kernel "$(FIRMWARE)"

flash: build
	sudo picotool load -x "$(FIRMWARE)" -t elf

openocd:
	sleep 3
	sudo openocd -f interface/cmsis-dap.cfg -c "adapter speed 500" -f target/rp2350-riscv.cfg

gdb: build
	$(GDB_BIN) "$(FIRMWARE)"

serial:
	sudo picocom -b $(BAUD_RATE) $(SERIAL_DEV) --nolock

setup:
	rustup show active-toolchain >/dev/null
	rustup toolchain install $(MIRI_TOOLCHAIN) --profile minimal --component miri rust-src
	sudo dnf install -y qemu-system-riscv clang
	cargo +1.100.1 install --locked cargo-deny cargo-binutils cargo-llvm-cov
	@if ! command -v cargo-kani >/dev/null 2>&1; then \
		cargo +1.100.1 install --locked kani-verifier --version $(KANI_VERSION); \
		cargo +1.100.1 kani setup; \
	fi

clean:
	cargo clean