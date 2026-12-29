//! rp2350 UART module

use rp2350_hal::{
    uart_init, xosc_init, uart_puts,
    XoscStatus, UartStatus,
    UartId,
};

use core::ffi::c_char;

/// Configuration builder for an RP2350 UART peripheral.
///
/// Provides a high-level interface to configure clock routing and baud rate
/// parameters before initializing the hardware UART instance.
#[derive(Debug, Clone, Copy)]
pub struct Rp2350Uart {
    /// Uart id (must be 0 or 1).
    uid: u32,
    /// Auxiliary clock source selector (e.g. 0x0 = clk_sys, 0x4 = xosc).
    uauxsrc: u32,
    /// Frequency in Hz of the selected peripheral clock source (used to compute baud rate).
    uperi_clk: u32,
    /// Target baud rate in bits per second (e.g. 115_200).
    ubaud: u32,
}

/// RP2350 uart errors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rp2350UartErrors {
    /// `uart_init()` failed.
    UartInitFailed,
    /// `xosc_init()` failed.
    XoscInitFailed,
    /// Invalid Argument.
    InvalidArg,
    /// `uart_puts` failed.
    PutsFailed,
}

impl Rp2350Uart {
    /// Initialize Rp2350Uart.
    /// 
    /// RETURN: Self
    pub const fn new(
        id: u32, auxsrc: u32,
        peri_clk: u32, baud: u32,
    ) -> Self {
        Self {
            uid: id, uauxsrc: auxsrc,
            uperi_clk: peri_clk, ubaud: baud,
        }
    }

    // TODO #1: Remove once `unlikely` function is implemented. (issue #7)
    #[cold]
    #[inline(always)]
    #[allow(missing_docs)]
    #[must_use = "`RP2350::check_xosc_init()` return must be checked"]
    fn check_xosc_init(xosc: XoscStatus) -> bool {
        if xosc != XoscStatus::Ok {
            return false
        }

        true
    }

    // TODO #2: Remove once `unlikely` function is implemented. (issue #7)
    #[cold]
    #[inline(always)]
    #[allow(missing_docs)]
    #[must_use = "`RP2350::check_uart_init()` return must be checked"]
    fn check_uart_init(uart: UartStatus) -> bool {
        if uart != UartStatus::Ok {
            return false
        }

        true
    }

    // TODO #3: Remove once `unlikely` function is implemented. (issue #7)
    #[cold]
    #[inline(always)]
    #[allow(missing_docs)]
    #[must_use = "`RP2350::check_uart_puts()` return must be checked"]
    fn check_uart_puts(puts: UartStatus) -> bool {
        if puts != UartStatus::Ok {
            return false
        }

        true
    }

    /// Match the `uid` (u32) param to `UartId`required by `uart_init()`.
    fn match_to_uartid(uid: u32) -> Result<UartId, ()> {
        match uid {
            0 => Ok(UartId::Uart0),
            1 => Ok(UartId::Uart1),
            _ => Err(()),
        }
    }

    /// Wrapper function,
    /// Calls `xosc_init()` to initialize the Crystal Oscillator (XOSC),
    /// and `uart_init()` initialize the UART peripheral.
    /// 
    /// RETURN: 
    ///   Ok(()): everything went well.
    ///   Err(Rp2350UartErrors::XoscInitFailed): XOSC initialization failed.
    ///   Err(Rp2350UartErrors::UartInitFailed): UART initialization failed.
    #[inline]
    #[must_use = "Rp2350::init() return must to be used"]
    pub fn init(&self) -> Result<(), Rp2350UartErrors> {
        // SAFTY: Calling extern function `xosc_init()`.
        let xosc_st: XoscStatus = unsafe { xosc_init() };
        if Self::check_xosc_init(xosc_st) == false {
            return Err(Rp2350UartErrors::XoscInitFailed);
        }

        let id: UartId = Self::match_to_uartid(self.uid).unwrap();
        // SAFTY: Calling extern function `uart_init()`.
        let uart_st = unsafe {
            uart_init(
                id, self.uauxsrc,
                self.uperi_clk, self.ubaud
            )
        };
        if Self::check_uart_init(uart_st) == false {
            return Err(Rp2350UartErrors::UartInitFailed);
        }

        Ok(())
    }

    /// Wrapper funtion,
    /// Cals `uart_puts()` to write string on the UART,
    /// 
    /// RETURN:
    ///   Ok(()): everything went well.
    ///   Err(Rp2350UartErrors::InvalidArg): `msg` is empty.
    ///   Err(Rp2350UartErrors::PutsFailed): `uart_puts` returned and error.
    #[inline]
    #[must_use = "`Rp2350::puts()` return must be used"]
    pub fn puts(&self, msg: &[u8]) -> Result<(), Rp2350UartErrors> {
        if msg.is_empty() {
            return Err(Rp2350UartErrors::InvalidArg);
        }

        let id: UartId = Self::match_to_uartid(self.uid).unwrap();
        // SAFTY: Calling extern function `uart_puts`.
        let puts_st: UartStatus = unsafe {
            // Uses `c_char` to match the C `const char*` signature expected by `uart_puts`
            uart_puts(id, msg.as_ptr() as *const c_char)
        };
        if Self::check_uart_puts(puts_st) == false {
            return Err(Rp2350UartErrors::PutsFailed);
        }

        Ok(())
    }
}
