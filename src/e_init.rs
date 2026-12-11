//! cccc

/// aaaa
#[unsafe(no_mangle)]
pub extern "C" fn _early_init() -> ! {
    crate::k_init::_kernel_init();
}
