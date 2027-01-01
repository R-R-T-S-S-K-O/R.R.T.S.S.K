//! Kernel entry point and early hardware bring-up.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

pub mod hint;
pub mod e_init;
pub mod k_init;
pub mod panic;
pub mod soc;

#[cfg(feature = "rp2350")]
use crate::soc::rp2350::uart::Rp2350Uart;

/// Kernel main entry point called after early architecture/boot setup.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn _kernel_main() -> ! {
    #[cfg(feature = "rp2350")]{
        let rpu = Rp2350Uart::new(0, 4, 12_000_000, 115_200);
        let _ = rpu.init();
        let _ = rpu.puts(b"Hello, World!");
    }

    #[allow(clippy::empty_loop)]
    loop {}
}
