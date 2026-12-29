//! Kernel entry point and early hardware bring-up.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

pub mod hint;
pub mod e_init;
pub mod k_init;
pub mod panic;

#[cfg(feature = "rp2350")]
use rp2350_hal as _;

/// Kernel main entry point called after early architecture/boot setup.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn _kernel_main() -> ! {
    #[allow(clippy::empty_loop)]
    loop {}
}
