//! cccc

#[allow(unused_imports)]
use core::panic::PanicInfo;

///aaaaa
#[cfg(not(test))]
#[panic_handler]
pub fn panic_handler(#[allow(unused_variables)] info: &PanicInfo) -> ! {
    loop {}
}
