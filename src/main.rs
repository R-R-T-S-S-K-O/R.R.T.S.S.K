//! cccc

#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

pub mod e_init;
pub mod k_init;
pub mod panic;

#[cfg(feature = "rp2350")]
use rp2350_hal as _;

/// aaaa
#[inline(never)]
pub extern "C" fn _kernel_main() -> ! {
    #[allow(clippy::empty_loop)]
    loop {}
}
